#!/usr/bin/env bash
# Lets one device into the dev runner: adds its certificate fingerprint to dev/state/shared/devices.json
# as active. The runner reads the list again within a second.
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "usage: dev/add-device.sh <name> <fingerprint>" >&2
  exit 2
fi
devices=$(cd "$(dirname "$0")" && pwd)/state/shared/devices.json

python3 - "$devices" "$1" "$2" <<'EOF'
import datetime, json, os, re, sys

path, name, fingerprint = sys.argv[1:]
fingerprint = fingerprint.lower()
if not re.fullmatch(r"[0-9a-f]{64}", fingerprint):
    sys.exit("the fingerprint is 64 hex characters")
devices = json.load(open(path)) if os.path.exists(path) else []
devices = [device for device in devices if device["fingerprint"] != fingerprint]
added = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
devices.append({"name": name, "fingerprint": fingerprint, "state": "active", "added": added})
temporary = path + ".new"
with open(temporary, "w") as file:
    json.dump(devices, file, indent=2)
os.replace(temporary, path)
print(f"{name} added")
EOF
