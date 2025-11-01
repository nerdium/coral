fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure().compile_protos(
        &[
            "file.proto",
            "greeter.proto",
            "layered.proto",
            "control.proto",
        ],
        &["proto"],
    )?;
    Ok(())
}
