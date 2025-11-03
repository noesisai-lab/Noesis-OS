fn main() {
    // Ensure the linker script is re-read on change
    println!("cargo:rerun-if-changed=linker.ld");
    // Ensure the startup assembly is recompiled on change
    println!("cargo:rerun-if-changed=src/start.S");
    // Point the linker at our script explicitly
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let script = format!("{manifest_dir}/linker.ld");
    println!("cargo:rustc-link-arg-bin=noesis-kernel=-T{script}");
}
