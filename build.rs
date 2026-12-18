// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

const WINDOWS: [&str; 2] = ["shell32", "shlwapi"];

const MACOS_FRAMEWORKS: [&str; 11] = [
    "AppKit",
    "AudioToolbox",
    "AVFoundation",
    "CoreAudio",
    "CoreGraphics",
    "CoreImage",
    "CoreMedia",
    "CoreVideo",
    "IOSurface",
    "ScreenCaptureKit",
    "VideoToolbox",
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // ntgcalls-sys 4.0.0-rc02 leaves out system libraries its static library needs
    match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("windows") => {
            for lib in WINDOWS {
                println!("cargo:rustc-link-lib=dylib={lib}");
            }
        }
        Ok("macos") => {
            for framework in MACOS_FRAMEWORKS {
                println!("cargo:rustc-link-lib=framework={framework}");
            }
            println!("cargo:rustc-link-lib=dylib=bz2");
        }
        _ => {}
    }
}
