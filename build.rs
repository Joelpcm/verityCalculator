//! Build script for "verity_calculator"

use std::env;
use std::path::PathBuf;

fn main() {
    // Re-run when source application icon changes
    println!("cargo:rerun-if-changed=assets/verity_icon.png");

    // Windows resource embedding only applies when targeting Windows
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let ico_path = out_dir.join("verity_icon.ico");

    // Generate ICO file from the PNG icon
    let img = image::open("assets/verity_icon.png")
        .expect("Failed to open assets/verity_icon.png")
        .resize_exact(256, 256, image::imageops::FilterType::Lanczos3);
    img.save_with_format(&ico_path, image::ImageFormat::Ico)
        .expect("Failed to write verity_icon.ico");

    // Attach icon and executable metadata to the Windows resource section
    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico_path.to_str().expect("Invalid ICO path"));
    res.set("ProductName", "Verity Calculator");
    res.set(
        "FileDescription",
        "Destiny 2 - Salvation's Edge Verity Calculator",
    );
    res.compile().expect("Failed to compile Windows resources");
}
