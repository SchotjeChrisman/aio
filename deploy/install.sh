#!/usr/bin/env bash
# Installs or updates AIO on the server, run as root: the unlock service from the `dev`
# release, the AIO and Bridge images from ghcr.io and their units. With --address, while AIO
# is unlocked, it also writes the mail configs on the volume. Safe to run again; it touches
# only AIO's own paths. See deploy/README.md for the order of the first start.
set -euo pipefail

usage="usage: install.sh [--repo <owner>/<name>] [--netbird-ip <ip>] [--address <proton address>]"
here=$(cd "$(dirname "$0")" && pwd)

unlock_dir=/opt/aio-unlock
unlock_binary=$unlock_dir/aio-unlock
systemd_dir=/etc/systemd/system
quadlet_dir=/etc/containers/systemd
shared_dir=/var/lib/aio-unlock/shared
data=/srv/aio/data
# The AIO container's root on the host (SPEC 1).
aio_host_id=200000
netbird_interface=wt0
quadlet_units=(aio-outside.network aio-bridge.container aio.container)
container_services=(aio-bridge.service aio.service)
# Bridge's IMAP and SMTP ports and its socket folder, as the AIO container sees them.
bridge_host=aio-bridge
bridge_imap_port=143
bridge_smtp_port=25
bridge_socket=/run/bridge-socket

repo=""
netbird_ip=""
address=""
# The release's deploy archive names the repository it was built from.
if [ -s "$here/repository" ]; then
  repo=$(cat "$here/repository")
fi

fail() {
  echo "install.sh: $*" >&2
  exit 1
}

read_arguments() {
  while [ $# -gt 0 ]; do
    [ $# -ge 2 ] || fail "$1 needs a value. $usage"
    case $1 in
      --repo) repo=$2 ;;
      --netbird-ip) netbird_ip=$2 ;;
      --address) address=$2 ;;
      *) fail "unknown argument $1. $usage" ;;
    esac
    shift 2
  done
}

# Every value below ends up in a unit file or a JSON file, so each is checked for shape.
check_arguments() {
  [[ $repo =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]] || fail "--repo <owner>/<name> is required. $usage"
  if [ -z "$netbird_ip" ]; then
    netbird_ip=$(ip -4 -o address show dev "$netbird_interface" 2> /dev/null | awk '{ split($4, a, "/"); print a[1]; exit }')
    [ -n "$netbird_ip" ] || fail "no address on $netbird_interface; is NetBird up? Or pass --netbird-ip"
  fi
  [[ $netbird_ip =~ ^[0-9]{1,3}(\.[0-9]{1,3}){3}$ ]] || fail "--netbird-ip $netbird_ip is not an IPv4 address"
  if [ -n "$address" ]; then
    [[ $address =~ ^[^@[:space:]\"\\]+@[^@[:space:]\"\\]+$ ]] || fail "--address $address is not a mail address"
  fi
}

check_host() {
  [ "$(id -u)" -eq 0 ] || fail "run as root"
  for program in curl sha256sum podman systemctl ip cryptsetup mkfs.ext4 mountpoint; do
    command -v "$program" > /dev/null || fail "$program is missing; install it first"
  done
  # SPEC 1: memory and tmpfs must never reach the disk.
  if [ -n "$(swapon --noheadings 2> /dev/null)" ]; then
    echo "install.sh: warning: this host has swap; AIO expects none, so memory can reach the disk" >&2
  fi
}

install_unlock_binary() {
  local release=https://github.com/$repo/releases/download/dev
  download=$(mktemp -d)
  trap 'rm -rf "$download"' EXIT
  curl --fail --silent --show-error --location --proto '=https' \
    -o "$download/aio-unlock" "$release/aio-unlock" \
    -o "$download/aio-unlock.sha256" "$release/aio-unlock.sha256"
  (cd "$download" && sha256sum --check --strict --quiet aio-unlock.sha256) \
    || fail "aio-unlock does not match its SHA-256 in the dev release"
  install -d -m 0755 "$unlock_dir"
  # Renamed into place, so a running service keeps its old file until it restarts.
  install -m 0755 "$download/aio-unlock" "$unlock_binary.new"
  mv -f "$unlock_binary.new" "$unlock_binary"
}

image_prefix() {
  echo "ghcr.io/${repo%%/*}" | tr '[:upper:]' '[:lower:]'
}

pull_images() {
  local image
  for image in aio aio-bridge; do
    podman pull --quiet "$(image_prefix)/$image:dev" > /dev/null \
      || fail "cannot pull $(image_prefix)/$image:dev; a private package needs podman login ghcr.io first"
  done
}

# Fills in the unit templates next to this script and writes them only when they changed.
write_unit() {
  local template=$1 target=$2
  local filled
  filled=$(sed -e "s|@IMAGE_PREFIX@|$(image_prefix)|g" -e "s|@NETBIRD_IP@|$netbird_ip|g" "$here/units/$template")
  if [ -f "$target" ] && [ "$(cat "$target")" = "$filled" ]; then
    return
  fi
  printf '%s\n' "$filled" > "$target.new"
  chmod 0644 "$target.new"
  mv -f "$target.new" "$target"
}

write_units() {
  local unit
  install -d -m 0755 "$quadlet_dir"
  for unit in "${quadlet_units[@]}"; do
    write_unit "$unit" "$quadlet_dir/$unit"
  done
  write_unit aio-unlock.service "$systemd_dir/aio-unlock.service"
  systemctl daemon-reload
  for unit in "${container_services[@]}"; do
    systemctl cat "$unit" > /dev/null 2>&1 \
      || fail "podman's Quadlet generator made no $unit; see: /usr/libexec/podman/quadlet -dryrun"
  done
}

# The service needs setup's certificate to start; before setup it is only enabled. Running
# containers restart onto the new images.
restart_services() {
  systemctl enable --quiet aio-unlock.service
  if [ -s "$shared_dir/server.crt" ]; then
    systemctl restart aio-unlock.service
  fi
  systemctl try-restart "${container_services[@]}"
}

# A folder the runner may already have given to its process is left as it is.
make_runner_folder() {
  [ -d "$1" ] || install -d -o "$aio_host_id" -g "$aio_host_id" -m 0700 "$1"
}

write_config() {
  local folder=$1 json=$2
  make_runner_folder "$(dirname "$folder")"
  make_runner_folder "$folder"
  printf '%s\n' "$json" > "$folder/.config.json.new"
  chown "$aio_host_id:$aio_host_id" "$folder/.config.json.new"
  chmod 0644 "$folder/.config.json.new"
  mv -f "$folder/.config.json.new" "$folder/config.json"
}

# On the volume, never on the host disk (Rule 1), so only while unlocked.
write_mail_configs() {
  mountpoint -q "$data" || fail "AIO is locked; unlock it from a paired device, then run again with --address"
  write_config "$data/aio/apps/app-mail" \
    "{\"connector\": \"conn-proton\", \"account\": \"$address\", \"address\": \"$address\"}"
  write_config "$data/aio/connectors/conn-proton" \
    "{\"account\": \"$address\", \"user\": \"$address\", \"address\": \"$address\", \"host\": \"$bridge_host\", \"port\": $bridge_imap_port, \"smtp_port\": $bridge_smtp_port, \"bridge\": \"$bridge_socket\"}"
  echo "Mail configs written; the runner restarts app-mail and conn-proton within a minute."
}

print_next_steps() {
  if [ ! -s "$shared_dir/server.crt" ]; then
    cat << EOF
Installed. First start:
  1. $unlock_binary setup
     Makes the encrypted volume; prints the recovery key once and a pairing code.
  2. systemctl start aio-unlock
  3. In the AIO client, type the server $netbird_ip and the code, and compare the fingerprint.
  4. Unlock from the client.
  5. Run this script again with --address <your Proton address> to write the mail configs.
  6. Open Mail in the client and sign in to Proton.
EOF
  elif [ -z "$address" ]; then
    echo "Updated. If the mail configs are not written yet: unlock, then run again with --address."
  fi
}

main() {
  read_arguments "$@"
  check_host
  check_arguments
  install_unlock_binary
  pull_images
  write_units
  restart_services
  if [ -n "$address" ]; then
    write_mail_configs
  fi
  print_next_steps
}

main "$@"
