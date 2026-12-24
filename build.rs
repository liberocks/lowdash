fn main() {
    // Verus uses this custom cfg to select verifier-specific code.
    println!("cargo:rustc-check-cfg=cfg(verus_only)");
}
