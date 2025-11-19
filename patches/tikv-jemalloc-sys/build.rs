fn main() {
    // This build.rs runs on the host, but we need to check the target platform
    // The TARGET environment variable tells us what we're building for
    let target = std::env::var("TARGET").unwrap_or_default();

    if target.contains("wasm") {
        println!("cargo:warning=Using jemalloc stubs for WASM target");
        // For WASM, we don't need to compile anything
        // The Rust stubs in lib.rs provide the necessary FFI
    } else {
        panic!("This is a WASM stub - use the real tikv-jemalloc-sys for native targets");
    }
}
