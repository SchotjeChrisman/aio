#!/usr/bin/env bash
# Runs the milestone 1 slice on this machine: Dovecot with the fixture mailbox, and the runner
# with app-mail and conn-proton, serving clients on 0.0.0.0:8443 (aio.dev.internal:8443).
# Everything it makes lives in dev/state/; dev/stop.sh stops it.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
state=$repo/dev/state
aio=$state/aio
# Like /var/lib/aio-unlock/shared (SPEC 1): mounted as a folder, so atomic replaces stay visible.
shared=$state/shared
rust_image=localhost/aio-rust-build
runner_container=aio-dev-runner
listen=0.0.0.0:8443

in_rust() {
  podman run --rm -v "$repo":/work:Z -v "$HOME/.cache/aio-cargo":/usr/local/cargo/registry:Z \
    -w /work "$rust_image" "$@"
}

# AIO's Rust build image (protoc, Bridge's bridge.proto); a rebuild with nothing changed is cached.
podman build -q -t "$rust_image" "$repo/dev/rust-build" > /dev/null

if [ ! -d "$state/maildir" ]; then
  python3 "$repo/dev/fixture/make_maildir.py"
fi
"$repo/dev/dovecot/run.sh"

# Bridge's SMTP stand-in: sent mail lands in the fixture's Sent folder.
fake_smtp_pid=$state/fake-smtp.pid
if [ -s "$fake_smtp_pid" ]; then kill "$(cat "$fake_smtp_pid")" 2> /dev/null || true; fi
nohup python3 "$repo/dev/fake-smtp/fake_smtp.py" "$state/maildir" 1025 > "$state/fake-smtp.log" 2>&1 &
echo $! > "$fake_smtp_pid"

in_rust cargo build --release -q -p aio-runner -p app-mail -p conn-proton

mkdir -p "$shared" "$aio/processes/.staging" "$aio/runner" "$aio/apps/app-mail" "$aio/connectors/conn-proton"

# A process folder is renamed into place, never copied into place (SPEC 5.2), so the runner
# never starts a half-copied binary.
install_process() {
  local name=$1 manifest=$2 staged=$aio/processes/.staging/$1
  rm -rf "$staged"
  mkdir "$staged"
  cp "$repo/target/release/$name" "$staged/"
  printf '%s\n' "$manifest" > "$staged/manifest.json"
  if [ -d "$aio/processes/$name" ]; then
    mv "$aio/processes/$name" "$aio/processes/.staging/$name.old"
    mv "$staged" "$aio/processes/$name"
    rm -rf "$aio/processes/.staging/$name.old"
  else
    mv "$staged" "$aio/processes/$name"
  fi
}
install_process app-mail \
  '{"name": "app-mail", "kind": "app", "app_kind": "mail", "command": ["./app-mail"], "protocol": 1}'
install_process conn-proton \
  '{"name": "conn-proton", "kind": "connector", "serves": "mail", "command": ["./conn-proton"], "protocol": 1}'

echo '{"connector": "conn-proton", "account": "fixture@example.org", "address": "fixture@example.org"}' \
  > "$aio/apps/app-mail/config.json"
echo '{"account": "fixture@example.org", "host": "127.0.0.1", "port": 1143, "user": "fixture",
  "smtp_port": 1025, "address": "fixture@example.org"}' > "$aio/connectors/conn-proton/config.json"
(umask 077 && python3 -c '
import json, sys
print(json.dumps({"conn-proton": {"imap_password": open(sys.argv[1]).read().strip()}}))
' "$state/imap_password" > "$aio/keychain.json")

# The server certificate is ECDSA P-256: Dart's TLS client offers no Ed25519 signature scheme.
if [ ! -s "$aio/runner/server.key" ]; then
  in_rust sh -c 'umask 077 && openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes \
    -keyout dev/state/aio/runner/server.key -out dev/state/shared/server.crt -days 7300 \
    -subj "/CN=aio.dev.internal" -addext "subjectAltName=DNS:aio.dev.internal" 2>/dev/null'
fi
[ -s "$shared/devices.json" ] || echo '[]' > "$shared/devices.json"

podman rm --force --ignore "$runner_container" > /dev/null
podman run --detach --name "$runner_container" --network host -e TZ=Europe/Amsterdam \
  -v "$aio":/aio:Z -v "$shared":/etc/aio:ro,Z \
  -v "$repo/target/release/aio-runner":/usr/local/bin/aio-runner:ro,z \
  "$rust_image" aio-runner --data /aio --run /run/aio --listen "$listen" \
  --certificate /etc/aio/server.crt --devices /etc/aio/devices.json > /dev/null

fingerprint=$(in_rust openssl x509 -in dev/state/shared/server.crt -outform DER | sha256sum | cut -d' ' -f1)
echo "Runner on $listen; server fingerprint $fingerprint"
echo "Logs: podman logs -f $runner_container. Add a device: dev/add-device.sh <name> <fingerprint>."
