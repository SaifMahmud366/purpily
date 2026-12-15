fn main() {
    println!("cargo:rerun-if-changed=assets/brand/purpily-icon.ico");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_os == "windows" && target_env == "msvc" {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/brand/purpily-icon.ico");
        resource.set_language(0x0409);

        if let Err(error) = resource.compile() {
            panic!("failed to embed the Windows application icon: {error}");
        }
    }
}
