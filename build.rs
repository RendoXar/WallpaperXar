fn main() {
    slint_build::compile_with_config(
        "ui/main.slint",
        slint_build::CompilerConfiguration::new()
            .with_style("fluent-dark".into())
            .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles),
    )
    .expect("Failed to compile WallpaperXar UI");
    println!("cargo:rerun-if-changed=assets/xar.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/xar.ico");
        resource.set("ProductName", "WallpaperXar");
        resource.set(
            "FileDescription",
            "WallpaperXar - Local wallpaper slideshows",
        );
        resource.set("CompanyName", "RendoXar");
        resource
            .compile()
            .expect("Failed to embed WallpaperXar Windows resources");
    }
}
