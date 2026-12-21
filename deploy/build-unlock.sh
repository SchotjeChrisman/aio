#!/usr/bin/env bash
# Builds aio-unlock as one static (musl) binary, so the same file runs on AlmaLinux and
# Ubuntu whatever their glibc, and writes it with its SHA-256 into <output folder>.
# Needs podman; CI and a local build run the same steps.
set -euo pipefail

[ $# -eq 1 ] || {
  echo "usage: build-unlock.sh <output folder>" >&2
  exit 2
}
repo=$(cd "$(dirname "$0")/.." && pwd)
output=$(mkdir -p "$1" && cd "$1" && pwd)
target=x86_64-unknown-linux-musl
# Relative to the repository; a parallel build may pass its own.
target_dir=${CARGO_TARGET_DIR:-target}

podman run --rm -v "$repo":/work:Z -v "$output":/output:Z -w /work \
  -e CARGO_TARGET_DIR="$target_dir" docker.io/library/rust:1.99 sh -euc "
    apt-get update -qq
    apt-get install -y -qq --no-install-recommends musl-tools > /dev/null
    rustup target add $target
    cargo build --release --locked -p aio-unlock --target $target
    cp $target_dir/$target/release/aio-unlock /output/
  "
(cd "$output" && sha256sum aio-unlock > aio-unlock.sha256)
