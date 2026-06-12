use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=swift/");

    let out_dir = env::var("OUT_DIR").unwrap();
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let swift_dir = Path::new(&manifest_dir).join("swift");

    let header = swift_dir.join("ironwood-bridge.h");
    let source = swift_dir.join("Backend.swift");

    let obj_path = format!("{out_dir}/ironwood_swift.o");
    let lib_path = format!("{out_dir}/libironwood_swift.a");

    let status = Command::new("swiftc")
        .args([
            "-c",
            "-parse-as-library",
            "-import-objc-header",
            header.to_str().unwrap(),
            "-whole-module-optimization",
            "-o",
            &obj_path,
            source.to_str().unwrap(),
        ])
        .status()
        .expect("swiftc not found — install Xcode command line tools");
    assert!(status.success(), "Swift compilation failed");

    let status = Command::new("ar")
        .args(["rcs", &lib_path, &obj_path])
        .status()
        .expect("ar failed");
    assert!(status.success(), "ar failed to create static library");

    println!("cargo:rustc-link-search=native={out_dir}");
    println!("cargo:rustc-link-lib=static=ironwood_swift");
    println!("cargo:rustc-link-lib=framework=AppKit");
    println!("cargo:rustc-link-lib=framework=Foundation");

    let xcode_dev = Command::new("xcode-select")
        .args(["-p"])
        .output()
        .map(|o| String::from_utf8(o.stdout).unwrap_or_default().trim().to_string())
        .unwrap_or_else(|_| "/Applications/Xcode.app/Contents/Developer".to_string());

    let swift_lib = format!(
        "{xcode_dev}/Toolchains/XcodeDefault.xctoolchain/usr/lib/swift/macosx"
    );
    println!("cargo:rustc-link-search=native={swift_lib}");
    println!("cargo:rustc-link-search=native=/usr/lib/swift");
}
