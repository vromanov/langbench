//! Stops a build that missed the settings of `.cargo/config.toml`. Cargo looks for them from the current folder, and
//! without AVX2, which Rattle always uses, the comparison would be unfair.

fn main() {
    let features = std::env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    if !features.split(',').any(|feature| feature == "avx2") {
        panic!("this build has no AVX2: run cargo from the project's folder");
    }
}
