use std::path::Path;
use std::{env, path};

const BINDINGS: &str = "bindings.rs";

fn main() {
    let manifest_path = env::var("CARGO_MANIFEST_DIR")
        .map(path::PathBuf::from)
        .expect("Env variable `CARGO_MANIFEST_DIR` should be set by Cargo");

    println!("cargo:rerun-if-changed=NULL");
    link_libraries(&manifest_path);
    generate_bindings(&manifest_path).expect("Failed to generate bindings");
}

fn generate_bindings(manifest_path: &Path) -> std::io::Result<()> {
    let sdk_path = manifest_path.join("SDK").join("CHeaders");
    let mut headers = Vec::new();
    let widgets_sdk_path = sdk_path.join("Widgets");
    headers.extend(collect_headers_in(&widgets_sdk_path)?);
    let xplm_sdk_path = sdk_path.join("XPLM");
    headers.extend(collect_headers_in(&xplm_sdk_path)?);
    let out_dir = env::var("OUT_DIR").expect("Env variable `OUT_DIR` should be set by Cargo");
    let bindings = Path::new(&out_dir).join(BINDINGS);

    // https://developer.x-plane.com/sdk/plugin-sdk-downloads
    let mut builder = bindgen::Builder::default();

    for header in headers {
        builder = builder.header(header);
    }

    builder
        .layout_tests(false)
        .allowlist_function("XP.*")
        .allowlist_type("XP.*")
        .allowlist_var("XPLM_.*|xplm.*")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .clang_args([
            "-fparse-all-comments",
            "-DLIN=1",
            "-DXPLM200", // X-Plane 9.00 & newer
            "-DXPLM210", // X-Plane 10.00 & newer (10.20 required for 64-bit plugins)
            "-DXPLM300", // X-Plane 11.10 & newer (64-bit only)
            "-DXPLM301", // X-Plane 11.20 & newer (64-bit only)
            "-DXPLM303", // X-Plane 11.50 & newer (64-bit only)
            "-DXPLM400", // X-Plane 12.04 & newer (64-bit only)
            "-DXPLM411", // X-Plane 12.1.0 & newer (64-bit only)
            "-DXPLM420", // X-Plane 12.3.0 & newer (64-bit only)
            "-DXPLM430", // X-Plane 12.4.0 & newer (64-bit only)
            &format!("-I{}", xplm_sdk_path.display()),
            &format!("-I{}", widgets_sdk_path.display()),
        ])
        .generate()
        .expect("Failed to generate bindings")
        .write_to_file(bindings)
}

fn collect_headers_in(path: &Path) -> std::io::Result<Vec<String>> {
    let mut headers = Vec::new();
    for entry in path.read_dir()? {
        let path = entry?.path();
        if path.is_file() && path.extension().map(|ext| ext == "h").unwrap_or_default() {
            headers.push(path.to_str().expect("Invalid UTF-8 string").to_string());
        }
    }
    Ok(headers)
}

fn link_libraries(manifest_path: &Path) {
    let library_path = manifest_path.join("SDK").join("Libraries");

    if cfg!(target_os = "windows") {
        let path = library_path.join("Win");
        println!("cargo:rustc-link-search={}", path.display());
        println!("cargo:rustc-link-lib=XPLM_64");
        println!("cargo:rustc-link-lib=XPWidgets_64");
    } else if cfg!(target_os = "macos") {
        let path = library_path.join("Mac");
        println!("cargo:rustc-link-search=framework={}", path.display());
        println!("cargo:rustc-link-lib=framework=XPLM");
        println!("cargo:rustc-link-lib=framework=XPWidgets");
    } else if cfg!(target_os = "linux") {
        let path = library_path.join("Lin");
        println!("cargo:rustc-link-search={}", path.display());
        println!("cargo:rustc-link-lib=XPLM_64");
        println!("cargo:rustc-link-lib=XPWidgets_64");
    } else {
        panic!("Unsupported target OS for X-Plane SDK");
    }
}
