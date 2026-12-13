use std::{env, path::PathBuf, process::Command};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let files = [
        "renderer", "horizon", "rose", "bloom_adapter", "bridge",
        "rose_rotating", "art_creation_of_adam", "art_starry_night",
    ];
    let mut objects = Vec::new();
    for name in files {
        let source = format!("legacy/{name}.c");
        let object = out.join(format!("{name}.o"));
        assert!(
            Command::new("gcc")
                .args([
                    "-O3",
                    "-std=c99",
                    "-Wall",
                    "-Wextra",
                    "-Werror",
                    "-DUNICODE",
                    "-D_UNICODE",
                    "-fno-math-errno",
                    "-ffinite-math-only",
                    "-c",
                    &source,
                    "-o"
                ])
                .arg(&object)
                .status()
                .expect("MinGW GCC must be on PATH")
                .success(),
            "C preservation build failed"
        );
        objects.push(object);
        println!("cargo:rerun-if-changed={source}");
    }
    assert!(Command::new("ar")
        .arg("crs")
        .arg(out.join("libpreserved.a"))
        .args(&objects)
        .status()
        .expect("MinGW ar must be on PATH")
        .success());
    println!("cargo:rerun-if-changed=legacy/Bloom.c");
    println!("cargo:rerun-if-changed=legacy/wallpaper.h");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=preserved");
    println!("cargo:rustc-link-lib=gdi32");
    println!("cargo:rustc-link-lib=m");
    let icon = out.join("app-icon.o");
    assert!(
        Command::new("windres")
            .args(["-i", "assets/app.rc", "-O", "coff", "-o"])
            .arg(&icon)
            .status()
            .expect("MinGW windres must be on PATH")
            .success(),
        "Icon resource build failed"
    );
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/logo.ico");
    println!(
        "cargo:rustc-link-arg-bin=AsciiWallpaperRust={}",
        icon.display()
    );
}
