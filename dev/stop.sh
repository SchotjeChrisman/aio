#!/usr/bin/env bash
# Stops what dev/run.sh started. dev/state/ stays, so the next run keeps its data and devices.
set -euo pipefail

podman rm --force --ignore aio-dev-runner > /dev/null
"$(dirname "$0")/dovecot/stop.sh"
