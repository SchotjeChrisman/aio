//! Generates the client (and, for the tests' fake Bridge, the server) of Bridge's gRPC
//! service from Bridge's bridge.proto. That file is GPLv3, so it is not in AIO's repository:
//! AIO's Rust build image (dev/rust-build) fetches it from Bridge's pinned tag and names it
//! in `AIO_BRIDGE_PROTO`. Needs `protoc` on the PATH or in `PROTOC`.

use std::path::{Path, PathBuf};

const BRIDGE_PROTO_VARIABLE: &str = "AIO_BRIDGE_PROTO";

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-env-changed={BRIDGE_PROTO_VARIABLE}");
    let bridge_proto = bridge_proto_path();
    println!("cargo:rerun-if-changed={}", bridge_proto.display());
    let bridge_folder = bridge_proto.parent().unwrap_or(Path::new("."));
    tonic_prost_build::configure()
        // A codec of the crate's own, so the generated code needs no tonic-prost crate.
        .codec_path("crate::bridge::codec::ProstCodec")
        // The two Google types bridge.proto imports are generated too, so no prost-types.
        .compile_well_known_types(true)
        // The fake Bridge in the tests implements only the calls sign-in makes.
        .generate_default_stubs(true)
        .compile_protos(&[bridge_proto.as_path()], &[bridge_folder, Path::new("proto")])
}

/// Stops the build with a message saying where the file comes from when it is missing.
fn bridge_proto_path() -> PathBuf {
    let Some(path) = std::env::var_os(BRIDGE_PROTO_VARIABLE).map(PathBuf::from) else {
        panic!(
            "{BRIDGE_PROTO_VARIABLE} is not set. conn-proton needs Proton Bridge's bridge.proto; \
             build in AIO's Rust build image (podman build -t localhost/aio-rust-build dev/rust-build), \
             which fetches it and sets {BRIDGE_PROTO_VARIABLE}"
        );
    };
    if !path.is_file() {
        panic!("{BRIDGE_PROTO_VARIABLE} names {}, which is not a file", path.display());
    }
    path
}
