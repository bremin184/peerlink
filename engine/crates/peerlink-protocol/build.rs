use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let schema = manifest_dir.join("../../../docs/connectivity/peerlink-v1.proto");
    let include_dir = schema.parent().ok_or("schema has no parent directory")?;
    let protoc = protoc_bin_vendored::protoc_bin_path()?;

    println!("cargo:rerun-if-changed={}", schema.display());

    let mut config = prost_build::Config::new();
    config.protoc_executable(protoc);
    config.compile_protos(std::slice::from_ref(&schema), &[include_dir])?;
    Ok(())
}
