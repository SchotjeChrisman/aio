#!/bin/sh
# Puts the processes this image ships into processes/ on the volume, then runs the runner with
# the container's arguments. A shipped process that is missing or differs from the image's is
# copied into processes/.staging/ and renamed into place (SPEC 5.2), so a new image updates
# them. The runner is not running yet, so the swap is never seen half done.
set -eu

shipped=/opt/aio/processes
installed=/aio/processes
staging=$installed/.staging

mkdir -p "$staging"
for folder in "$shipped"/*; do
  name=$(basename "$folder")
  if diff -r "$folder" "$installed/$name" > /dev/null 2>&1; then
    continue
  fi
  echo "aio: installing $name from the image" >&2
  rm -rf "$staging/${name:?}" "$staging/$name.old"
  cp -R "$folder" "$staging/$name"
  sync
  if [ -d "$installed/$name" ]; then
    mv "$installed/$name" "$staging/$name.old"
  fi
  mv "$staging/$name" "$installed/$name"
  rm -rf "$staging/$name.old"
done

exec /usr/local/bin/aio-runner "$@"
