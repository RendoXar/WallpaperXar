#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod updater;
mod chrome;
mod settings;
mod slideshow;
mod theme;
mod wallpaper;
#[cfg(windows)]
mod memory_probe;
#[cfg(windows)]
mod desktop;

fn main() -> eframe::Result<()> {
    if updater::helper_mode(){return Ok(());}
    #[cfg(windows)]
    if std::env::args_os().nth(1).as_deref()==Some(std::ffi::OsStr::new("--xar-memory-probe")){
        if let Err(e)=memory_probe::run(){desktop::show_error(&format!("Memory probe: {e}"));}
        return Ok(());
    }
    #[cfg(windows)]
    let _instance=match desktop::Instance::acquire(){
        Ok(Some(guard))=>guard,
        Ok(None)=>return Ok(()),
        Err(e)=>{desktop::show_error(&e);return Ok(());}
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_icon(theme::window_icon())
            .with_inner_size(theme::WINDOW_SIZE)
            .with_min_inner_size(theme::MIN_WINDOW_SIZE),
        ..Default::default()
    };
    eframe::run_native("WallpaperXar", options, Box::new(|cc| {
        theme::apply(&cc.egui_ctx);
        Ok(Box::new(app::WallpaperXar::new(cc)))
    }))
}
