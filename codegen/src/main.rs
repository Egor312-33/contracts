use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = root.join("src/gen");
    std::fs::create_dir_all(&out)?;

    tonic_prost_build::configure().out_dir(out).compile_protos(
        &[root.join("proto/engagement.proto")],
        &[root.join("proto")],
    )?;
    Ok(())
}
