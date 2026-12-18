#!/usr/bin/env bash
# Starts the fixture IMAP server as container aio-dev-dovecot on 127.0.0.1:1143, serving the
# Maildir that dev/fixture/make_maildir.py wrote into dev/state/maildir.
set -euo pipefail

container=aio-dev-dovecot
image=docker.io/dovecot/dovecot:2.4.5
address=127.0.0.1:1143
here=$(cd "$(dirname "$0")" && pwd)
state=$(cd "$here/../.." && pwd)/dev/state
password_file=$state/imap_password
users_file=$state/dovecot-users

if [ ! -d "$state/maildir" ]; then
  echo "No Maildir at $state/maildir: run dev/fixture/make_maildir.py first." >&2
  exit 1
fi

if [ ! -s "$password_file" ]; then
  (umask 077 && head -c 24 /dev/urandom | base64 | tr -d '/+=\n' > "$password_file")
fi
# Dovecot's passwd-file: user:password:uid:gid:gecos:home. The fixture lives only in dev/state.
(umask 077 && printf 'fixture:{PLAIN}%s:1000:1000::/srv/vmail/fixture\n' "$(cat "$password_file")" > "$users_file")

podman rm --force --ignore "$container" > /dev/null

# keep-id maps the host user to the image's vmail (uid 1000), so Dovecot and the tests both
# write the Maildir as the host user; the sysctl lets vmail bind port 143.
podman run --detach --name "$container" \
  --userns=keep-id \
  --sysctl net.ipv4.ip_unprivileged_port_start=0 \
  --publish "$address:143" \
  --volume "$here/dovecot.conf:/etc/dovecot/dovecot.conf:ro,z" \
  --volume "$users_file:/etc/dovecot/users:ro,z" \
  --volume "$state/maildir:/srv/mail:z" \
  "$image" > /dev/null

for _ in $(seq 1 30); do
  if greeting=$(timeout 1 bash -c "exec 3<>/dev/tcp/${address%:*}/${address#*:}; head -c 4 <&3" 2> /dev/null) \
    && [ "$greeting" = "* OK" ]; then
    echo "Dovecot answers on $address (user fixture, password in $password_file)."
    exit 0
  fi
  sleep 0.5
done
echo "Dovecot did not answer on $address; see: podman logs $container" >&2
exit 1
