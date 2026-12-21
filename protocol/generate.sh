#!/bin/sh
# Writes protocol.schema.json from the Rust types and the client's Dart props from it.
# Rust runs in AIO's Rust build image (dev/rust-build); quicktype runs through npx.
set -eu
repo=$(cd "$(dirname "$0")/.." && pwd)
schema="$repo/protocol/protocol.schema.json"
dart="$repo/client/lib/protocol/catalog.g.dart"
link_dart="$repo/client/lib/protocol/link.g.dart"

rust_image=localhost/aio-rust-build
podman build -q -t "$rust_image" "$repo/dev/rust-build" > /dev/null
podman run --rm -v "$repo":/work:Z -v "$HOME/.cache/aio-cargo":/usr/local/cargo/registry:Z \
    -w /work "$rust_image" \
    cargo run -q -p aio-protocol --bin write_schema > "$schema.new"
mv "$schema.new" "$schema"

# One quicktype source per definition, so each component and message keeps its own Dart class.
sources() {
    python3 -c '
import json, sys
schema, suffix = sys.argv[1:]
definitions = json.load(open(schema))["$defs"]
print(" ".join(f"{schema}#/$defs/{name}" for name in sorted(definitions) if name.endswith(suffix)))
' "$schema" "$1"
}
mkdir -p "$(dirname "$dart")"
# shellcheck disable=SC2046
npx -y quicktype@26.0.0 --src-lang schema --lang dart -o "$dart" $(sources Props)
# shellcheck disable=SC2046
npx -y quicktype@26.0.0 --src-lang schema --lang dart -o "$link_dart" $(sources Message)
