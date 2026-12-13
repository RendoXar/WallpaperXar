#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod chrome;
mod settings;
mod theme;
mod wallpaper;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_icon(theme::window_icon())
            .with_inner_size([1120.0,720.0])
            .with_min_inner_size([900.0,520.0]),
        ..Default::default()
    };
    eframe::run_native("WallpaperXar", options, Box::new(|cc| {
        theme::apply(&cc.egui_ctx);
        Ok(Box::new(app::WallpaperXar::new()))
    }))
}
