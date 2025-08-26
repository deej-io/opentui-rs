use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let cargo_toml =
        fs::read_to_string(manifest_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    let val: toml::Value = toml::from_str(&cargo_toml).expect("Cargo.toml parse error");

    let upstream = &val["package"]["metadata"]["upstream"];
    let name = upstream["name"].as_str().unwrap();
    let repo = upstream["repo"].as_str().unwrap();
    let path = upstream["path"].as_str().unwrap();
    let commit = upstream["commit"]
        .as_str()
        .expect("[package.metadata.upstream.commit] required");

    println!("cargo:rustc-env=OPENTUI_UPSTREAM_NAME={}", name);
    println!("cargo:rustc-env=OPENTUI_UPSTREAM_REPO={}", repo);
    println!("cargo:rustc-env=OPENTUI_UPSTREAM_COMMIT={}", commit);

    println!("cargo:rerun-if-changed=Cargo.toml");

    build_zig(&manifest_dir.join(path), name)
}

fn build_zig(vendored_dir: &Path, _name: &str) {
    let zig_root = vendored_dir
        .join("packages")
        .join("core")
        .join("src")
        .join("zig");

    if !zig_root.exists() {
        println!(
            "cargo:warning=Zig source directory not found: {:?}",
            zig_root
        );
        return;
    }

    if Command::new("zig").arg("version").output().is_err() {
        println!("cargo:error=Zig compiler not found in PATH, unable to build dependency");
        return;
    }

    let target = env::var("TARGET").expect("TARGET env var not set");
    let zig_target = rust_target_to_zig_target(&target);

    let profile = env::var("PROFILE").expect("PROFILE env var not set");
    let optimize_mode = if profile == "release" {
        "ReleaseFast"
    } else {
        "Debug"
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR env var not set"));
    let install_prefix = out_dir.clone();

    fs::create_dir_all(&install_prefix).expect("Failed to create install prefix directory");

    let zig_cache_dir = out_dir.join("zig-cache");
    fs::create_dir_all(&zig_cache_dir).expect("Failed to create zig cache directory");

    println!(
        "cargo:error=Building Zig library for target: {} ({})",
        target, zig_target
    );

    let mut cmd = Command::new("zig");
    cmd.arg("build")
        .arg(format!("-Doptimize={}", optimize_mode))
        .arg(format!("-Dtarget={}", zig_target))
        .arg("--cache-dir")
        .arg(zig_cache_dir.display().to_string())
        .arg("-p")
        .arg(install_prefix.display().to_string())
        .current_dir(&zig_root);

    let output = cmd.output().expect("Failed to execute zig build command");

    if !output.status.success() {
        println!("cargo:error=Zig build failed");
        println!(
            "cargo:error=stdout: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        println!(
            "cargo:error=stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }

    // The Zig build system installs to the parent directory when using -p prefix
    // Since we set install_prefix to out_dir, libraries actually go to parent/lib/{target}
    let lib_dir = install_prefix.parent().unwrap().join("lib").join(&zig_target);

    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR env var not set"));
    let header_src = manifest_dir.join("opentui.h");

    // Generate Rust bindings using bindgen
    let bindings = bindgen::Builder::default()
        .header(header_src.to_str().unwrap())
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");

    // Tell Cargo where to find the libraries and link them
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=dylib=opentui");

    println!("cargo:rerun-if-changed={}", zig_root.to_str().unwrap());
    println!("cargo:rerun-if-changed={}", header_src.to_str().unwrap());
}

fn rust_target_to_zig_target(rust_target: &str) -> String {
    match rust_target {
        "x86_64-unknown-linux-gnu" | "x86_64-unknown-linux-musl" => "x86_64-linux".to_string(),
        "aarch64-unknown-linux-gnu" | "aarch64-unknown-linux-musl" => "aarch64-linux".to_string(),
        "x86_64-apple-darwin" => "x86_64-macos".to_string(),
        "aarch64-apple-darwin" => "aarch64-macos".to_string(),
        "x86_64-pc-windows-msvc" | "x86_64-pc-windows-gnu" => "x86_64-windows".to_string(),
        "aarch64-pc-windows-msvc" => "aarch64-windows".to_string(),
        _ => {
            let parts: Vec<&str> = rust_target.split('-').collect();
            if parts.len() >= 2 {
                let arch = match parts[0] {
                    "x86_64" => "x86_64",
                    "aarch64" => "aarch64",
                    "arm64" => "aarch64",
                    _ => parts[0],
                };
                let os = if parts.iter().any(|&p| p.contains("linux")) {
                    "linux"
                } else if parts
                    .iter()
                    .any(|&p| p.contains("darwin") || p.contains("apple"))
                {
                    "macos"
                } else if parts.iter().any(|&p| p.contains("windows")) {
                    "windows"
                } else {
                    "linux"
                };
                format!("{}-{}", arch, os)
            } else {
                "x86_64-linux".to_string()
            }
        }
    }
}
