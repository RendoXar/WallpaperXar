//! Event-driven Slint controller. The playback worker owns scheduling and image changes.
#[cfg(windows)]
use crate::desktop::{self, Command, Tray};
use crate::{
    settings::{Assignment, Settings, TimeUnit},
    slideshow::{Command as SlideCommand, Slideshow},
    MainWindow, MonitorView,
};
use slint::{
    winit_030::{winit, EventResult, WinitWindowAccessor},
    ComponentHandle, Model, ModelRc, VecModel,
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::{Rc, Weak},
};

thread_local! {
    static CONTROLLER: RefCell<Weak<RefCell<WallpaperXar>>> = const { RefCell::new(Weak::new()) };
}
fn dispatch(f: impl FnOnce(&mut WallpaperXar)) {
    let app = CONTROLLER.with(|slot| slot.borrow().upgrade());
    if let Some(app) = app {
        f(&mut app.borrow_mut());
    }
}
/// Cross-thread notifications never capture or touch GUI state.
pub fn wake() {
    let _ = slint::invoke_from_event_loop(|| dispatch(|app| app.poll()));
}
#[cfg(windows)]
pub fn wake_open() {
    let _ = slint::invoke_from_event_loop(|| dispatch(|app| app.show()));
}
fn t<'a>(en: bool, de: &'a str, english: &'a str) -> &'a str {
    if en {
        english
    } else {
        de
    }
}
fn unit_from_index(index: i32) -> Option<TimeUnit> {
    match index {
        0 => Some(TimeUnit::Seconds),
        1 => Some(TimeUnit::Minutes),
        2 => Some(TimeUnit::Hours),
        _ => None,
    }
}
fn unit_index(unit: TimeUnit) -> i32 {
    match unit {
        TimeUnit::Seconds => 0,
        TimeUnit::Minutes => 1,
        TimeUnit::Hours => 2,
    }
}
/// Represent the stored whole seconds exactly in the selected display unit.
fn format_interval(amount: f64, unit: TimeUnit) -> String {
    let seconds = unit.seconds(amount);
    match unit {
        TimeUnit::Seconds => seconds.to_string(),
        TimeUnit::Minutes if seconds.is_multiple_of(60) => (seconds / 60).to_string(),
        TimeUnit::Minutes => format!("{}:{:02}", seconds / 60, seconds % 60),
        TimeUnit::Hours if seconds.is_multiple_of(3600) => (seconds / 3600).to_string(),
        TimeUnit::Hours => format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        ),
    }
}

/// Accept exact clock notation or the existing decimal-unit input.
fn parse_interval(input: &str, unit: TimeUnit) -> Option<f64> {
    let input = input.trim();
    if !input.contains(':') {
        return input
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite());
    }
    let parts: Vec<u32> = input
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let seconds = match (unit, parts.as_slice()) {
        (TimeUnit::Minutes, [m, s]) if *s < 60 => m.checked_mul(60)?.checked_add(*s)?,
        (TimeUnit::Hours, [h, m, s]) if *m < 60 && *s < 60 => {
            h.checked_mul(3600)?.checked_add(m * 60)?.checked_add(*s)?
        }
        _ => return None,
    };
    Some(unit.amount(seconds))
}

pub struct WallpaperXar {
    ui: slint::Weak<MainWindow>,
    rows: Rc<VecModel<MonitorView>>,
    settings: Settings,
    saved: Settings,
    settings_load_error: Option<String>,
    slideshow: Slideshow,
    sent_assignments: BTreeMap<String, Assignment>,
    status: String,
    error: bool,
    updater: crate::updater::Updater,
    #[cfg(windows)]
    tray: Option<Tray>,
    #[cfg(windows)]
    autostart: Option<bool>,
    hidden: bool,
    last_window_size: slint::LogicalSize,
    folder_pending: bool,
    #[cfg(windows)]
    folder_request: Option<crate::folder_dialog::Request>,
    #[cfg(windows)]
    folder_generation: u64,
    booted: bool,
    open_requested: bool,
    exiting: bool,
}
impl WallpaperXar {
    pub fn attach(ui: &MainWindow) -> Rc<RefCell<Self>> {
        // A failed load must never turn fallback defaults into writable preferences.
        let (settings, settings_load_error) = match Settings::load() {
            Ok(s) => (s, None),
            Err(e) => (Settings::default(), Some(e)),
        };
        let running = settings.start_slideshow && settings_load_error.is_none();
        let sent_assignments = settings.monitors.clone();
        let slideshow = Slideshow::new(sent_assignments.clone(), running, wake);
        let rows = Rc::new(VecModel::from(Vec::<MonitorView>::new()));
        ui.set_monitors(ModelRc::from(rows.clone()));
        let mut app = Self {
            ui: ui.as_weak(),
            rows,
            saved: settings.clone(),
            settings,
            settings_load_error,
            slideshow,
            sent_assignments,
            status: String::new(),
            error: false,
            updater: Default::default(),
            #[cfg(windows)]
            tray: None,
            #[cfg(windows)]
            autostart: None,
            hidden: false,
            last_window_size: slint::LogicalSize::new(760., 540.),
            folder_pending: false,
            #[cfg(windows)]
            folder_request: None,
            #[cfg(windows)]
            folder_generation: 0,
            booted: false,
            open_requested: false,
            exiting: false,
        };
        #[cfg(windows)]
        {
            match Tray::new(app.settings.english, app.slideshow.sender()) {
                Ok(tray) => app.tray = Some(tray),
                Err(e) => app.fail(e),
            }
            match desktop::startup_enabled() {
                Ok(enabled) => app.autostart = Some(enabled),
                Err(e) => app.fail(e),
            }
        }
        let app = Rc::new(RefCell::new(app));
        CONTROLLER.with(|slot| *slot.borrow_mut() = Rc::downgrade(&app));
        ui.set_version(env!("CARGO_PKG_VERSION").into());
        ui.on_monitor_enabled(|id, enabled| dispatch(|a| a.edit(&id, |x| x.enabled = enabled)));
        ui.on_monitor_shuffle(|id, shuffle| dispatch(|a| a.edit(&id, |x| x.shuffle = shuffle)));
        ui.on_monitor_folder(|id| dispatch(|a| a.folder(&id)));
        ui.on_monitor_mode(|id, index| {
            dispatch(|a| {
                a.edit(&id, |x| {
                    x.manual = index == 3;
                    if let Some(unit) = unit_from_index(index) {
                        x.unit = Some(unit);
                    }
                })
            })
        });
        ui.on_monitor_interval(|id, value| dispatch(|a| a.interval(&id, &value)));
        ui.on_monitor_next(|id| {
            dispatch(|a| {
                if a.settings
                    .monitors
                    .get(id.as_str())
                    .is_some_and(|x| x.enabled && x.folder.is_some())
                {
                    a.slideshow.send(SlideCommand::Next(id.to_string()));
                }
            })
        });
        ui.on_refresh_displays(|| dispatch(|a| a.slideshow.send(SlideCommand::Refresh)));
        ui.on_playback_changed(|running| {
            dispatch(|a| {
                a.slideshow.send(SlideCommand::Run(running));
            })
        });
        ui.on_preference_changed(|key, value| dispatch(|a| a.preference(key, value)));
        ui.on_update_action(|action| dispatch(|a| a.update_action(action)));
        ui.on_reset_confirmed(|| dispatch(|a| a.reset()));
        ui.on_hide_to_tray(|| dispatch(|a| a.hide()));
        ui.on_request_close(|| dispatch(|a| a.close()));
        ui.window().on_close_requested(|| {
            dispatch(|a| a.close());
            slint::CloseRequestResponse::KeepWindowShown
        });
        ui.on_window_command(|command| dispatch(|a| a.window_command(command)));
        // Queue acknowledgement after the first native redraw has been handled.
        // Backend draw errors exit the event loop instead of confirming startup.
        let mut first = true;
        ui.window().on_winit_window_event(move |_, event| {
            if first && matches!(event, winit::event::WindowEvent::RedrawRequested) {
                first = false;
                let _ = slint::invoke_from_event_loop(|| dispatch(|a| a.boot()));
            }
            EventResult::Propagate
        });
        app.borrow_mut().render();
        app
    }
    fn boot(&mut self) {
        if self.booted || self.exiting {
            return;
        }
        self.booted = true;
        crate::updater::acknowledge_start();
        self.poll();
        if self.settings.start_hidden && !self.open_requested {
            self.hide();
        }
    }
    fn fail(&mut self, e: impl ToString) {
        self.status = e.to_string();
        self.error = true;
    }
    fn clear_status(&mut self) {
        self.status.clear();
        self.error = false;
    }
    fn save(&mut self) {
        if self.settings_load_error.is_some() {
            return;
        }
        if self.saved != self.settings {
            match self.settings.save() {
                Ok(()) => self.saved = self.settings.clone(),
                Err(e) => self.fail(e),
            }
        }
    }
    fn sync_assignments(&mut self) {
        self.settings
            .monitors
            .retain(|_, a| *a != Assignment::default());
        if self.sent_assignments != self.settings.monitors {
            self.sent_assignments = self.settings.monitors.clone();
            self.slideshow
                .send(SlideCommand::Configure(self.sent_assignments.clone()));
        }
    }
    fn changed(&mut self) {
        self.sync_assignments();
        self.save();
        self.render();
    }
    fn edit(&mut self, id: &str, f: impl FnOnce(&mut Assignment)) {
        if self.settings_load_error.is_some() {
            self.render();
            return;
        }
        if !self
            .slideshow
            .snapshot()
            .monitors
            .iter()
            .any(|m| m.id == id)
        {
            return;
        }
        f(self.settings.monitors.entry(id.to_owned()).or_default());
        self.changed();
    }
    #[cfg(windows)]
    fn folder(&mut self, id: &str) {
        use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if self.settings_load_error.is_some()
            || self.folder_pending
            || self.exiting
            || self.hidden
            || self.settings.monitors.get(id).is_some_and(|x| !x.enabled)
        {
            return;
        }
        let owner = self.ui.upgrade().and_then(|ui| {
            ui.window()
                .with_winit_window(|w| match w.window_handle().ok()?.as_raw() {
                    RawWindowHandle::Win32(h) => Some(h.hwnd),
                    _ => None,
                })
                .flatten()
        });
        let Some(owner) = owner else {
            self.fail(t(
                self.settings.english,
                "Ordnerdialog nicht verfügbar",
                "Folder dialog unavailable",
            ));
            self.render();
            return;
        };
        self.folder_pending = true;
        let id = id.to_owned();
        self.folder_generation = self.folder_generation.wrapping_add(1);
        let generation = self.folder_generation;
        let english = self.settings.english;
        match crate::folder_dialog::Request::start(owner, english, move |result| {
            let _ = slint::invoke_from_event_loop(move || {
                dispatch(|a| {
                    // Ignore stale completions after shutdown or a failed startup.
                    if a.folder_request.is_none() || a.folder_generation != generation {
                        return;
                    }
                    drop(a.folder_request.take());
                    a.folder_pending = false;
                    if a.exiting {
                        return;
                    }
                    match result {
                        Ok(Some(folder))
                            if !a.settings.monitors.get(&id).is_some_and(|x| !x.enabled) =>
                        {
                            a.edit(&id, |x| x.folder = Some(folder));
                        }
                        Err(e) => {
                            a.fail(e);
                            a.render();
                        }
                        _ => {}
                    }
                })
            });
        }) {
            Ok(request) => self.folder_request = Some(request),
            Err(e) => {
                self.folder_pending = false;
                self.fail(e);
                self.render();
            }
        }
    }
    #[cfg(not(windows))]
    fn folder(&mut self, id: &str) {
        if self.settings_load_error.is_some()
            || self.folder_pending
            || self.settings.monitors.get(id).is_some_and(|x| !x.enabled)
        {
            return;
        }
        self.folder_pending = true;
        let id = id.to_owned();
        let dialog = if let Some(ui) = self.ui.upgrade() {
            ui.window()
                .with_winit_window(|w| rfd::AsyncFileDialog::new().set_parent(w))
                .unwrap_or_else(rfd::AsyncFileDialog::new)
        } else {
            rfd::AsyncFileDialog::new()
        };
        // The native modal dialog runs outside the controller's mutable borrow.
        // Re-check the monitor and its enabled state when the result returns.
        if let Err(e) = slint::spawn_local(async move {
            let folder = dialog.pick_folder().await;
            dispatch(|a| {
                a.folder_pending = false;
                if !a.exiting && !a.settings.monitors.get(&id).is_some_and(|x| !x.enabled) {
                    if let Some(folder) = folder {
                        a.edit(&id, |x| x.folder = Some(folder.path().to_path_buf()));
                    }
                }
            });
        }) {
            self.folder_pending = false;
            self.fail(e);
            self.render();
        }
    }
    fn interval(&mut self, id: &str, value: &str) {
        let a = self.settings.monitors.get(id).cloned().unwrap_or_default();
        if a.manual || !a.enabled {
            return;
        }
        let unit = a.unit.unwrap_or_else(|| TimeUnit::suitable(a.seconds));
        if let Some(amount) = parse_interval(value, unit) {
            self.clear_status();
            self.edit(id, |x| {
                x.seconds = unit.seconds(amount);
                x.unit = Some(unit);
            });
        } else {
            self.fail(t(
                self.settings.english,
                "Ungültiges Intervall",
                "Invalid interval",
            ));
            self.render();
        }
    }
    fn preference(&mut self, key: i32, value: bool) {
        if self.settings_load_error.is_some() {
            self.render();
            return;
        }
        match key {
            0 => {
                self.settings.english = value;
                #[cfg(windows)]
                if let Some(tray) = &self.tray {
                    tray.language(value);
                }
            }
            1 => self.settings.start_slideshow = value,
            2 =>
            {
                #[cfg(windows)]
                if self.autostart.is_some() {
                    match desktop::set_startup(value) {
                        Ok(()) => {
                            self.autostart = Some(value);
                            self.clear_status();
                        }
                        Err(e) => self.fail(e),
                    }
                }
            }
            3 => self.settings.start_hidden = value,
            4 => self.settings.close_to_tray = value,
            5 => self.settings.auto_update = value,
            _ => return,
        }
        self.changed();
    }
    fn reset(&mut self) {
        if self.folder_pending {
            return;
        }
        #[cfg(windows)]
        let startup_result = desktop::set_startup(false);
        #[cfg(not(windows))]
        let startup_result: Result<(), String> = Ok(());
        // Reset spans two independent resources. Reflect the actual shortcut state
        // immediately, even if removing preferences then fails.
        if let Err(e) = startup_result {
            #[cfg(windows)]
            {
                self.autostart = desktop::startup_enabled().ok();
            }
            self.fail(e);
            self.render();
            return;
        }
        #[cfg(windows)]
        {
            self.autostart = Some(false);
        }
        match Settings::reset() {
            Ok(()) => {
                self.slideshow.send(SlideCommand::Run(false));
                self.settings = Settings::default();
                self.saved = self.settings.clone();
                self.settings_load_error = None;
                self.clear_status();
                #[cfg(windows)]
                {
                    self.autostart = Some(false);
                    if let Some(tray) = &self.tray {
                        tray.language(false);
                    }
                }
                if let Some(ui) = self.ui.upgrade() {
                    ui.set_reset_open(false);
                    ui.set_settings_open(false);
                }
                self.sync_assignments();
            }
            Err(e) => self.fail(format!(
                "{}: {e}",
                t(
                    self.settings.english,
                    "Autostart deaktiviert; Einstellungen konnten nicht zurückgesetzt werden",
                    "Startup disabled; preferences could not be reset"
                )
            )),
        }
        self.render();
    }
    fn update_action(&mut self, action: i32) {
        match action {
            0 => self.updater.start_check(),
            1 => self.updater.start_download(),
            2 => self.updater.discard(),
            3 => {
                if self.folder_pending {
                    return;
                }
                if self.ui.upgrade().is_some_and(|u| u.get_reset_open()) {
                    return;
                }
                self.sync_assignments();
                self.save();
                if self.settings_load_error.is_some() || self.saved != self.settings {
                    self.updater.error("Settings could not be safely saved");
                } else {
                    match self.updater.install(self.settings.english) {
                        Ok(()) => {
                            self.exit();
                            return;
                        }
                        Err(e) => self.updater.error(e),
                    }
                }
            }
            _ => return,
        }
        self.render();
    }
    fn poll(&mut self) {
        if self.exiting {
            return;
        }
        self.updater.poll(self.settings.auto_update);
        #[cfg(windows)]
        {
            let commands = self.tray.as_ref().map(Tray::commands).unwrap_or_default();
            for command in commands {
                match command {
                    Command::Open => self.show(),
                    Command::Exit => {
                        self.exit();
                        return;
                    }
                }
            }
        }
        if !self.hidden {
            self.render();
        }
    }
    fn render(&mut self) {
        let Some(ui) = self.ui.upgrade() else {
            return;
        };
        let en = self.settings.english;
        let snapshot = self.slideshow.snapshot();
        ui.set_english(en);
        ui.set_running(snapshot.running);
        let status = if let Some(e) = &self.settings_load_error {
            let warning=t(en,"Einstellungen nicht lesbar – Original geschützt. Datei reparieren und neu starten oder bewusst zurücksetzen.",
                "Preferences unreadable – original protected. Repair and restart, or explicitly reset.");
            if self.status.is_empty() {
                format!("{warning} ({e})")
            } else {
                format!("{warning} ({e}) · {}", self.status)
            }
        } else {
            self.status.clone()
        };
        ui.set_status(status.into());
        ui.set_status_error(self.error || self.settings_load_error.is_some());
        ui.set_start_slideshow(self.settings.start_slideshow);
        ui.set_start_hidden(self.settings.start_hidden);
        ui.set_close_to_tray(self.settings.close_to_tray);
        ui.set_auto_update(self.settings.auto_update);
        #[cfg(windows)]
        {
            ui.set_tray_available(self.tray.is_some());
            ui.set_startup_available(self.autostart.is_some());
            ui.set_autostart(self.autostart.unwrap_or(false));
        }
        let (update_status, can_check, can_download, can_install, update_error) =
            self.updater.view(en);
        ui.set_update_status(update_status.into());
        ui.set_can_check(can_check);
        ui.set_can_download(can_download);
        ui.set_can_install(can_install && self.settings_load_error.is_none());
        ui.set_update_error(update_error);
        ui.set_update_available(self.updater.available());
        ui.set_save_status(
            if self.settings_load_error.is_some() {
                t(
                    en,
                    "Speichern gesperrt – Original geschützt",
                    "Saving blocked – original protected",
                )
            } else if self.error {
                t(
                    en,
                    "Status im Hauptfenster prüfen",
                    "Check status in main window",
                )
            } else if self.saved == self.settings {
                t(
                    en,
                    "Änderungen werden automatisch gespeichert",
                    "Changes are saved automatically",
                )
            } else {
                t(en, "Änderungen werden gespeichert", "Saving changes")
            }
            .into(),
        );
        if self.hidden {
            return;
        }
        ui.set_monitor_error(snapshot.monitor_error.clone().unwrap_or_default().into());
        let rows: Vec<MonitorView> = snapshot
            .monitors
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let a = self
                    .settings
                    .monitors
                    .get(&m.id)
                    .cloned()
                    .unwrap_or_default();
                let p = snapshot.playback.get(&m.id);
                let unit = a.unit.unwrap_or_else(|| TimeUnit::suitable(a.seconds));
                let current = p
                    .and_then(|p| p.current.as_ref())
                    .map(|path| path.file_name().unwrap_or_default().to_string_lossy());
                let status = if !a.enabled {
                    t(en, "Monitor deaktiviert", "Display disabled").to_owned()
                } else if let Some(name) = current {
                    format!(
                        "{}: {}{}",
                        t(en, "Aktuelles Bild", "Current image"),
                        name,
                        if a.manual {
                            t(en, " · Manueller Wechsel", " · Manual mode")
                        } else {
                            ""
                        }
                    )
                } else if a.manual {
                    t(
                        en,
                        "Manueller Wechsel · Hintergrund bleibt unverändert",
                        "Manual mode · Wallpaper stays unchanged",
                    )
                    .to_owned()
                } else {
                    t(en, "Noch kein Bild gewechselt", "No image changed yet").to_owned()
                };
                MonitorView {
                    id: m.id.clone().into(),
                    title: format!("{} {}", t(en, "Monitor", "Display"), i + 1).into(),
                    resolution: format!("{} × {}", m.width, m.height).into(),
                    folder: a
                        .folder
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| {
                            t(
                                en,
                                "Kein Bilderordner ausgewählt",
                                "No image folder selected",
                            )
                            .into()
                        })
                        .into(),
                    has_folder: a.folder.is_some(),
                    enabled: a.enabled,
                    shuffle: a.shuffle,
                    interval: format_interval(unit.amount(a.seconds), unit).into(),
                    mode: if a.manual { 3 } else { unit_index(unit) },
                    status: status.into(),
                    empty: a.enabled && p.is_some_and(|p| p.empty),
                    error: if a.enabled {
                        p.and_then(|p| p.error.clone()).unwrap_or_default().into()
                    } else {
                        "".into()
                    },
                }
            })
            .collect();
        // Keep existing delegates and focused interval edits on ordinary playback notifications.
        if self.rows.row_count() != rows.len()
            || (0..rows.len()).any(|i| self.rows.row_data(i).is_none_or(|old| old.id != rows[i].id))
        {
            self.rows.set_vec(rows);
        } else {
            for (i, row) in rows.into_iter().enumerate() {
                if self.rows.row_data(i).as_ref() != Some(&row) {
                    self.rows.set_row_data(i, row);
                }
            }
        }
    }
    fn show(&mut self) {
        if self.exiting || self.folder_pending {
            return;
        }
        self.open_requested = true;
        let Some(ui) = self.ui.upgrade() else {
            return;
        };
        let window = ui.window();
        if self.hidden {
            // The winit adapter recalculates preferred geometry when a hidden
            // component is shown again. Restore the last usable logical size
            // explicitly instead of leaving the UI at a transient layout size.
            if let Err(e) = ui.show() {
                self.fail(e);
                return;
            }
            window.set_minimized(false);
            if !window.is_maximized() {
                window.set_size(self.last_window_size);
            }
            // Synchronize the scene even if the native size did not change and
            // Windows therefore does not deliver another resize notification.
            let size = window.size().to_logical(window.scale_factor());
            if size.width >= 680. && size.height >= 420. {
                if let Err(e) =
                    window.try_dispatch_event(slint::platform::WindowEvent::Resized { size })
                {
                    self.fail(e);
                }
            }
            // Request a full damage region, not merely a redraw of changed controls.
            ui.set_surface_phase(!ui.get_surface_phase());
            self.hidden = false;
        } else {
            window.set_minimized(false);
        }
        self.render();
        window.request_redraw();
        window.with_winit_window(|w| w.focus_window());
    }
    fn hide(&mut self) {
        if self.folder_pending {
            return;
        }
        #[cfg(windows)]
        if self.tray.is_some() && !self.hidden {
            if let Some(ui) = self.ui.upgrade() {
                let window = ui.window();
                let size = window.size().to_logical(window.scale_factor());
                if !window.is_maximized() && size.width >= 680. && size.height >= 420. {
                    self.last_window_size = size;
                }
                self.save();
                ui.set_settings_open(false);
                ui.set_reset_open(false);
                match ui.hide() {
                    Ok(()) => self.hidden = true,
                    Err(e) => {
                        self.fail(e);
                        self.render();
                    }
                }
            }
        }
    }
    fn close(&mut self) {
        #[cfg(windows)]
        if self.settings.close_to_tray && self.tray.is_some() {
            self.hide();
            return;
        }
        self.exit();
    }
    fn exit(&mut self) {
        self.exiting = true;
        self.shutdown();
        let _ = slint::quit_event_loop();
    }
    pub fn shutdown(&mut self) {
        #[cfg(windows)]
        drop(self.folder_request.take());
        self.folder_pending = false;
        self.slideshow.send(SlideCommand::Quit);
        self.save();
    }
    fn window_command(&mut self, command: i32) {
        let Some(ui) = self.ui.upgrade() else {
            return;
        };
        let window = ui.window();
        match command {
            0 => window.set_minimized(true),
            1 => window.set_maximized(!window.is_maximized()),
            2 => {
                self.close();
            }
            3 => {
                window.with_winit_window(|w| {
                    let _ = w.drag_window();
                });
            }
            4..=11 => {
                use winit::window::ResizeDirection::*;
                let direction = [
                    North, South, West, East, NorthWest, NorthEast, SouthWest, SouthEast,
                ][(command - 4) as usize];
                if !window.is_maximized() {
                    window.with_winit_window(|w| {
                        let _ = w.drag_resize_window(direction);
                    });
                }
            }
            _ => (),
        }
    }
}
#[cfg(test)]
mod interval_display_tests {
    use super::*;
    use crate::settings::MAX_INTERVAL;

    #[test]
    fn displays_whole_and_fractional_units_readably() {
        assert_eq!(format_interval(10.0, TimeUnit::Minutes), "10");
        assert_eq!(
            format_interval(TimeUnit::Hours.amount(MAX_INTERVAL), TimeUnit::Hours),
            "99:59:59"
        );
        assert_eq!(
            format_interval(TimeUnit::Minutes.amount(61), TimeUnit::Minutes),
            "1:01"
        );
        assert_eq!(
            format_interval(TimeUnit::Hours.amount(3601), TimeUnit::Hours),
            "1:00:01"
        );
    }

    #[test]
    fn displayed_values_round_trip_without_changing_seconds() {
        for seconds in [1, 59, 60, 61, 600, 3599, 3600, 3601, MAX_INTERVAL] {
            for unit in [TimeUnit::Seconds, TimeUnit::Minutes, TimeUnit::Hours] {
                let display = format_interval(unit.amount(seconds), unit);
                assert_eq!(
                    unit.seconds(parse_interval(&display, unit).unwrap()),
                    seconds
                );
            }
        }
        assert_eq!(
            TimeUnit::Hours.seconds(parse_interval("1,5", TimeUnit::Hours).unwrap()),
            5400
        );
        assert_eq!(
            TimeUnit::Minutes.seconds(parse_interval("1.5", TimeUnit::Minutes).unwrap()),
            90
        );
        assert!(parse_interval("1:60", TimeUnit::Minutes).is_none());
        assert!(parse_interval("1:00:60", TimeUnit::Hours).is_none());
    }
}
