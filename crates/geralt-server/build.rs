// compiles proto/geralt.proto into rust at build time (needs `protoc` on PATH).
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::compile_protos("proto/geralt.proto")?;
    Ok(())
}
