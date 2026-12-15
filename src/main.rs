#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod updater;
mod settings;
mod slideshow;
mod wallpaper;
#[cfg(windows)]
mod desktop;

// Test-branch only. Without the feature the original system allocator is used.
#[cfg(all(windows, feature = "memory-mimalloc"))]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

use slint::ComponentHandle;
slint::include_modules!();

fn main() -> Result<(),Box<dyn std::error::Error>> {
    if updater::helper_mode(){return Ok(());}
    #[cfg(windows)]
    let mut instance=match desktop::Instance::acquire(){
        Ok(Some(guard))=>guard,
        Ok(None)=>return Ok(()),
        Err(e)=>{desktop::show_error(&e);return Ok(());}
    };
    slint::BackendSelector::new().backend_name("winit".into())
        .renderer_name("software".into())
        .with_winit_window_attributes_hook(|attrs|{
            #[cfg(windows)]
            {
                use slint::winit_030::winit::window::Icon;
                let icon=Icon::from_rgba(desktop::icon_rgba(),64,64).ok();
                // The Xar window is opaque; do not request a transparent native surface.
                attrs.with_window_icon(icon).with_transparent(false)
            }
            #[cfg(not(windows))]
            {attrs}
        }).select()?;
    let ui=MainWindow::new()?;
    let controller=app::WallpaperXar::attach(&ui);
    #[cfg(windows)]
    instance.listen()?;
    ui.show()?;
    let result=slint::run_event_loop_until_quit();
    controller.borrow_mut().shutdown();
    result?;
    Ok(())
}
