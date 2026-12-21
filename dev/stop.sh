#!/usr/bin/env bash
# Stops what dev/run.sh started. dev/state/ stays, so the next run keeps its data and devices.
set -euo pipefail

podman rm --force --ignore aio-dev-runner > /dev/null
"$(dirname "$0")/dovecot/stop.sh"
pid_file=$(dirname "$0")/state/fake-smtp.pid
if [ -s "$pid_file" ]; then kill "$(cat "$pid_file")" 2> /dev/null || true; rm -f "$pid_file"; fi
