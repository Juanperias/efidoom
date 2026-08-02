use std::path::PathBuf;
use std::fs;

fn main() {
    println!("cargo::rerun-if-changed=wrapper.h");
    println!("cargo::rerun-if-changed=wrapper.c");
    println!("cargo::rerun-if-changed=PureDOOM/PureDOOM.h");
    
    cc::Build::new()
        .file("wrapper.c")
        .opt_level(3)
        .compiler("clang")
        .flag("-std=c11")
        .flag("-fno-stack-protector")
        .flag("-ffreestanding")
        .flag("-nostdlib")
        .flag("-nostdinc")
        .flag("-fshort-wchar")
        .flag("-w")
        .flag("-mno-red-zone")
        .target("x86_64-unknown-uefi")
        .compile("puredoom");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .use_core()
        .layout_tests(false)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = manifest_dir.join("src");

    fs::create_dir_all(&out_dir).expect("Failed to create src directory");

    let out_path = out_dir.join("bindings.rs");

    bindings
        .write_to_file(out_path)
        .expect("Couldn't write bindings!");
}
