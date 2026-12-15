#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod folder_dialog;
mod settings;
mod slideshow;
mod updater;
mod wallpaper;

use slint::ComponentHandle;
slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    folder_dialog::helper_mode();
    if updater::helper_mode() {
        return Ok(());
    }
    #[cfg(windows)]
    let mut instance = match desktop::Instance::acquire() {
        Ok(Some(guard)) => guard,
        Ok(None) => return Ok(()),
        Err(e) => {
            desktop::show_error(&e);
            return Ok(());
        }
    };
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .with_winit_window_attributes_hook(|attrs| {
            #[cfg(windows)]
            {
                use slint::winit_030::winit::window::Icon;
                let icon = Icon::from_rgba(desktop::icon_rgba(), 64, 64).ok();
                // The Xar window is opaque; do not request a transparent native surface.
                attrs.with_window_icon(icon).with_transparent(false)
            }
            #[cfg(not(windows))]
            {
                attrs
            }
        })
        .select()?;
    let ui = MainWindow::new()?;
    let controller = app::WallpaperXar::attach(&ui);
    #[cfg(windows)]
    instance.listen()?;
    ui.show()?;
    let result = slint::run_event_loop_until_quit();
    controller.borrow_mut().shutdown();
    result?;
    Ok(())
}
