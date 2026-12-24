fn main() {
    // Cargo looks for .cargo/config.toml from the current folder. Rattle always uses AVX2, so Rust has to have it too.
    let features = std::env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    if !features.split(',').any(|feature| feature == "avx2") {
        panic!("this build has no AVX2: run cargo from the project's folder");
    }
    // A program with a window, which gets no console. Rattle's port decides the same.
    println!("cargo:rustc-link-arg-bins=/SUBSYSTEM:WINDOWS");
    println!("cargo:rustc-link-arg-bins=/ENTRY:mainCRTStartup");
}
