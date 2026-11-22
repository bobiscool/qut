use std::{env, process::Command};
fn main() {
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "macos" {
        return;
    }
    let obj = format!("{}/media.o", env::var("OUT_DIR").unwrap());
    let status = Command::new("xcrun")
        .args([
            "clang",
            "-fobjc-arc",
            "-fblocks",
            "-mmacosx-version-min=11.0",
            "-Oz",
            "-Wno-deprecated-declarations",
            "-c",
            "src/media.m",
            "-o",
            &obj,
        ])
        .status()
        .unwrap();
    assert!(status.success());
    println!("cargo:rerun-if-changed=src/media.m");
    println!("cargo:rustc-link-arg={obj}");
    println!("cargo:rustc-link-lib=objc");
    for f in [
        "Foundation",
        "AVFoundation",
        "CoreMedia",
        "CoreGraphics",
        "QuartzCore",
        "CoreText",
        "ImageIO",
    ] {
        println!("cargo:rustc-link-lib=framework={f}");
    }
}
