#!/bin/sh
# Starts Proton Mail Bridge headless with its gRPC service and shares with conn-proton, in the
# socket folder, what it needs to reach Bridge: the gRPC socket, grpcServerConfig.json (its
# certificate and token) and the certificate Bridge's IMAP and SMTP serve.
set -eu

bridge=/usr/lib/protonmail/bridge/bridge
socket_dir=/run/bridge-socket
settings_dir=$HOME/.config/protonmail/bridge-v3
server_config=$settings_dir/grpcServerConfig.json
tls_dir=$HOME/tls
# Bridge listens on 127.0.0.1 only (constants.Host); these forward the other containers to it.
imap_port=143
smtp_port=25
bridge_imap_port=1143
bridge_smtp_port=1025
config_wait_seconds=60

log() {
  echo "aio-bridge: $*" >&2
}

# Bridge keeps its vault key in pass, which needs a GPG key. Neither has a passphrase: both
# live on the encrypted volume, which is their protection.
make_keychain() {
  [ -d "$HOME/.password-store" ] && return
  log "first start: making the GPG key and the pass store"
  mkdir -p -m 0700 "$HOME/.gnupg"
  gpg --batch --pinentry-mode loopback --passphrase '' \
    --quick-generate-key 'AIO Bridge keychain <bridge@aio.invalid>' rsa3072 encrypt never 2>/dev/null
  fingerprint=$(gpg --with-colons --list-keys 'bridge@aio.invalid' | awk -F: '/^fpr/ { print $10; exit }')
  pass init "$fingerprint" > /dev/null
}

# Bridge makes its own IMAP certificate inside its encrypted vault, where nothing else can
# read it. AIO makes one instead and hands it to Bridge, so conn-proton can pin it.
make_tls_certificate() {
  [ -s "$tls_dir/cert.pem" ] && return
  log "first start: making the IMAP and SMTP certificate"
  mkdir -p -m 0700 "$tls_dir"
  openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 7300 \
    -subj '/CN=bridge' -addext 'subjectAltName=DNS:bridge,IP:127.0.0.1' \
    -keyout "$tls_dir/key.pem" -out "$tls_dir/cert.pem" 2>/dev/null
  printf 'cert import\n%s\n%s\nexit\n' "$tls_dir/cert.pem" "$tls_dir/key.pem" | "$bridge" --cli > /dev/null
}

# Written to a temporary name and renamed, so a reader never sees half a file.
share() {
  source_file=$1
  name=$2
  cp "$source_file" "$socket_dir/.$name"
  chmod 0640 "$socket_dir/.$name"
  mv "$socket_dir/.$name" "$socket_dir/$name"
}

wait_for_server_config() {
  waited=0
  while [ ! -s "$server_config" ]; do
    if [ "$waited" -ge "$config_wait_seconds" ]; then
      log "Bridge wrote no $server_config within $config_wait_seconds s"
      return 1
    fi
    sleep 1
    waited=$((waited + 1))
  done
}

make_keychain
make_tls_certificate

mkdir -p "$socket_dir"
# A Bridge that was killed leaves its socket (bridgeNNNN) behind.
rm -f "$server_config" "$socket_dir/grpcServerConfig.json" "$socket_dir"/bridge[0-9][0-9][0-9][0-9]
share "$tls_dir/cert.pem" imap-cert.pem

# Bridge puts its gRPC socket in the temporary folder (computeFileSocketPath). conn-proton
# reaches it by group, as conn-signal reaches signal-cli's (SPEC 1), so the socket must be
# group-writable; Bridge's other files lose only the permissions of others.
umask 0007
TMPDIR=$socket_dir "$bridge" --grpc --no-window &
bridge_pid=$!
trap 'kill "$bridge_pid" 2>/dev/null' TERM INT

wait_for_server_config
share "$server_config" grpcServerConfig.json
log "gRPC ready: $(sed -n 's/.*"fileSocketPath":"\([^"]*\)".*/\1/p' "$server_config")"

socat "TCP-LISTEN:$imap_port,fork,reuseaddr" "TCP:127.0.0.1:$bridge_imap_port" &
socat "TCP-LISTEN:$smtp_port,fork,reuseaddr" "TCP:127.0.0.1:$bridge_smtp_port" &

wait "$bridge_pid"
