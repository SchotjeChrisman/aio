#!/usr/bin/env bash
# Runs the unlock service on this machine for trying pairing and unlocking from a client:
# HTTPS on 0.0.0.0:7443 (paired devices) and 0.0.0.0:7444 (while a pairing code is valid).
#
# The volume is SIMULATED: cryptsetup, mount, systemctl and chown are stand-ins
# (dev/unlock-host/stand-in), nothing is encrypted, and dev/state/aio stays readable. The
# stand-in passphrase is printed below. Each run starts locked, like a host restart.
#
# It shares dev/state/shared (devices.json, failed.json, server.crt) and the server key with
# the dev runner, so run dev/run.sh first. While it runs, pair devices through it rather than
# dev/add-device.sh: the service reads devices.json only at start and is its only writer.
# Stop it with: dev/unlock.sh stop. Logs: podman logs -f aio-dev-unlock.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
state=$repo/dev/state
unlock=$state/unlock
shared=$state/shared
container=aio-dev-unlock
rust_image=localhost/aio-rust-build
passphrase="aio dev passphrase"

if [ "${1:-}" = stop ]; then
  podman rm --force --ignore "$container" > /dev/null
  exit 0
fi

if [ ! -s "$shared/server.crt" ] || [ ! -s "$state/aio/runner/server.key" ]; then
  echo "dev/state has no server certificate yet; run dev/run.sh first" >&2
  exit 1
fi

# AIO's Rust build image (protoc, Bridge's bridge.proto); a rebuild with nothing changed is cached.
podman build -q -t "$rust_image" "$repo/dev/rust-build" > /dev/null
podman run --rm -v "$repo":/work:Z -v "$HOME/.cache/aio-cargo":/usr/local/cargo/registry:Z \
  -w /work "$rust_image" cargo build --release -q -p aio-unlock

mkdir -p "$unlock/bin" "$unlock/host"
# The runner's key, so both serve the one server certificate clients have pinned.
(umask 077 && cp "$state/aio/runner/server.key" "$unlock/server.key")
[ -s "$shared/devices.json" ] || echo '[]' > "$shared/devices.json"
rm -f "$unlock/host/open" "$unlock/host/mounted"
for command in cryptsetup mount umount mountpoint systemctl chown; do
  ln -sf /stand-in/stand-in "$unlock/bin/$command"
done

# Lower-case z: the dev runner's container reads the same folders.
podman rm --force --ignore "$container" > /dev/null
podman run --detach --name "$container" --network host -e TZ=Europe/Amsterdam \
  -e PATH=/unlock/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
  -e STAND_IN_STATE=/unlock/host -e STAND_IN_PASSPHRASE="$passphrase" -e STAND_IN_READY=/data/aio/run/ready \
  -v "$unlock":/unlock:z -v "$shared":/shared:z -v "$state/aio":/data/aio:z \
  -v "$repo/dev/unlock-host":/stand-in:ro,z \
  -v "$repo/target/release/aio-unlock":/usr/local/bin/aio-unlock:ro,z \
  "$rust_image" aio-unlock serve --listen 0.0.0.0 \
  --state-dir /unlock --run-dir /unlock/run --shared-dir /shared --image /unlock/volume.img --data /data > /dev/null

echo "Unlock service on 0.0.0.0:7443 (simulated volume); stand-in passphrase: $passphrase"
podman exec "$container" aio-unlock pair-code --state-dir /unlock --run-dir /unlock/run --shared-dir /shared
