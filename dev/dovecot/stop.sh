#!/usr/bin/env bash
# Removes the fixture IMAP server started by run.sh. The Maildir in dev/state stays.
set -euo pipefail

podman rm --force --ignore aio-dev-dovecot > /dev/null
