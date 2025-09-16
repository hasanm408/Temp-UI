fn main() {
    // Compile your .slint file(s). Adjust the path if your .slint file is elsewhere (e.g., "ui/main.slint").
    slint_build::compile("main.slint").unwrap();

    // This sets the SLINT_INCLUDE_GENERATED env var for the main crate.
    // OUT_DIR is the standard Cargo output directory for generated files.
    println!("cargo:rustc-env=SLINT_INCLUDE_GENERATED={}", std::env::var("OUT_DIR").unwrap());
}