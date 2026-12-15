use crate::{chrome,theme,settings::{Settings,Assignment,TimeUnit,MAX_INTERVAL},slideshow::{Slideshow,Command as SlideCommand}};
use eframe::egui::{self,RichText};
use std::collections::BTreeMap;
#[cfg(windows)]
use crate::desktop::{self,Tray,Command};

pub struct WallpaperXar{
    settings:Settings,
    saved:Settings,
    slideshow:Slideshow,
    sent_assignments:BTreeMap<String,Assignment>,
    running:bool,
    status:String,
    error:bool,
    reset:bool,
    system_settings:bool,
    settings_tab:SettingsTab,
    updater:crate::updater::Updater,
    #[cfg(windows)] tray:Option<Tray>,
    #[cfg(windows)] autostart:Option<bool>,
    first_frame:bool,
    in_tray:bool,
    exiting:bool,
}
#[derive(Clone,Copy,PartialEq,Eq,Hash)]
enum SettingsTab { General, Updates, Maintenance }
fn t<'a>(english:bool,de:&'a str,en:&'a str)->&'a str{if english{en}else{de}}
fn unit_label(en:bool,unit:TimeUnit)->&'static str{
    match unit{TimeUnit::Seconds=>t(en,"Sekunden","Seconds"),TimeUnit::Minutes=>t(en,"Minuten","Minutes"),TimeUnit::Hours=>t(en,"Stunden","Hours")}
}
/// Represent the stored whole seconds exactly in the selected display unit.
fn format_interval(amount: f64, unit: TimeUnit) -> String {
    let seconds = unit.seconds(amount);
    match unit {
        TimeUnit::Seconds => seconds.to_string(),
        TimeUnit::Minutes if seconds % 60 == 0 => (seconds / 60).to_string(),
        TimeUnit::Minutes => format!("{}:{:02}", seconds / 60, seconds % 60),
        TimeUnit::Hours if seconds % 3600 == 0 => (seconds / 3600).to_string(),
        TimeUnit::Hours => format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60),
    }
}

/// Accept exact clock notation or the existing decimal-unit input.
fn parse_interval(input: &str, unit: TimeUnit) -> Option<f64> {
    let input = input.trim();
    if !input.contains(':') {
        return input.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite());
    }
    let parts: Vec<u32> = input.split(':').map(str::parse).collect::<Result<_, _>>().ok()?;
    let seconds = match (unit, parts.as_slice()) {
        (TimeUnit::Minutes, [m, s]) if *s < 60 => m.checked_mul(60)?.checked_add(*s)?,
        (TimeUnit::Hours, [h, m, s]) if *m < 60 && *s < 60 => h.checked_mul(3600)?.checked_add(m * 60)?.checked_add(*s)?,
        _ => return None,
    };
    Some(unit.amount(seconds))
}
impl WallpaperXar{
    pub fn new(cc:&eframe::CreationContext<'_>)->Self{
        let (settings,status,error)=match Settings::load(){Ok(s)=>(s,String::new(),false),Err(e)=>(Settings::default(),e,true)};
        let running=settings.start_slideshow && !error;
        let sent_assignments=settings.monitors.clone();
        let repaint_ctx=cc.egui_ctx.clone();
        let slideshow=Slideshow::new(sent_assignments.clone(),running,move || repaint_ctx.request_repaint());
        let mut app=Self{saved:settings.clone(),settings,slideshow,sent_assignments,running,status,error,reset:false,system_settings:false,settings_tab:SettingsTab::General,updater:Default::default(),
            #[cfg(windows)] tray:None,#[cfg(windows)] autostart:None,first_frame:true,in_tray:false,exiting:false};
        #[cfg(windows)]{
            match Tray::new(cc,app.settings.english,app.slideshow.sender()){Ok(tray)=>{app.tray=Some(tray);},Err(e)=>{app.status=e;app.error=true;}}
            match desktop::startup_enabled(){Ok(enabled)=>app.autostart=Some(enabled),Err(e)=>{app.status=e;app.error=true;}}
        }
        app
    }
    fn set_running(&mut self,running:bool){
        self.running=running;
        self.slideshow.send(SlideCommand::Run(running));
    }
    fn sync_assignments(&mut self){
        self.settings.monitors.retain(|_,a|*a!=Default::default());
        if self.sent_assignments!=self.settings.monitors{
            self.sent_assignments=self.settings.monitors.clone();
            self.slideshow.send(SlideCommand::Configure(self.sent_assignments.clone()));
        }
    }
    fn save(&mut self){
        if self.saved!=self.settings{
            match self.settings.save(){
                Ok(())=>{self.saved=self.settings.clone();}
                Err(e)=>{self.status=e;self.error=true;}
            }
        }
    }
}
impl eframe::App for WallpaperXar{
    // eframe 0.34 separates non-visual events from visible rendering.
    fn logic(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        if self.exiting{self.save();ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;}
        self.updater.poll(ctx,self.settings.auto_update);
        #[cfg(windows)]{
            let commands=self.tray.as_ref().map(Tray::commands).unwrap_or_default();
            for command in commands{
                match command{
                    Command::Open=>{self.in_tray=false;Tray::show(ctx);},
                    Command::Exit=>{self.exiting=true;self.set_running(false);ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
                }
            }
            if ctx.input(|i|i.viewport().close_requested()) && !self.exiting && self.settings.close_to_tray && self.tray.is_some(){
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.system_settings=false;
                self.in_tray=true;
                Tray::hide(ctx);
                self.save();
            }
        }
        if self.exiting || self.in_tray || ctx.input(|i|i.viewport().minimized.unwrap_or(false)){
            self.save();
        }
    }
    fn ui(&mut self,root:&mut egui::Ui,_:&mut eframe::Frame){
        if self.exiting || self.in_tray{return;}
        let ctx=root.ctx().clone();
        let en=self.settings.english;
        let snapshot=self.slideshow.snapshot();
        self.running=snapshot.running;
        chrome::show(root,"WallpaperXar",env!("CARGO_PKG_VERSION"),!en);
        let mut advance=Vec::new();
        egui::Panel::bottom("footer").resizable(false).show_separator_line(false).frame(theme::footer()).show_inside(root,|ui|{
            if !self.status.is_empty(){
                ui.add(egui::Label::new(RichText::new(&self.status).color(if self.error{theme::ERROR}else{theme::TEXT})).truncate()).on_hover_text(&self.status);
            }
            ui.horizontal(|ui|{
                let (mark,_)=ui.allocate_exact_size(egui::vec2(10.0,16.0),egui::Sense::hover());
                ui.painter().line_segment([mark.left_bottom(),mark.right_top()],egui::Stroke::new(2.5_f32,theme::CYAN));
                ui.label(RichText::new("by RendoXar").font(theme::bold(12.0)).color(theme::TEXT));
                let available=self.updater.available();
                let label=if available{t(en,"Update verfügbar · Einstellungen","Update available · Settings")}else{t(en,"Einstellungen","Settings")};
                if theme::icon_button(ui,theme::Icon::Settings,label,available||self.system_settings).clicked(){self.system_settings=true;}
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    let label=if self.running{t(en,"Diashow stoppen","Stop slideshow")}else{t(en,"Diashow starten","Start slideshow")};
                    if theme::toggle_switch(ui,self.running,label).clicked(){self.set_running(!self.running);}
                    ui.label(RichText::new(if self.running{t(en,"Diashow aktiv","Slideshow running")}else{t(en,"Diashow gestoppt","Slideshow stopped")}).size(13.0).color(if self.running{theme::SUCCESS}else{theme::MUTED}));
                });
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::default().fill(theme::WINDOW).inner_margin(12)).show_inside(root,|ui|{
            ui.horizontal(|ui|{
                theme::heading(ui,t(en,"Monitore","Displays"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if theme::icon_button(ui,theme::Icon::Refresh,t(en,"Monitore aktualisieren","Refresh displays"),false).clicked(){self.slideshow.send(SlideCommand::Refresh);}
                });
            });
            ui.add_space(6.0);
            let scroll=&mut ui.spacing_mut().scroll;
            *scroll=egui::style::ScrollStyle::floating();
            scroll.bar_width=5.0;
            scroll.floating_width=1.5;
            scroll.bar_inner_margin=2.0;
            scroll.foreground_color=false;
            scroll.active_background_opacity=0.0;
            scroll.active_handle_opacity=0.20;
            scroll.interact_background_opacity=0.0;
            scroll.interact_handle_opacity=0.65;
            egui::ScrollArea::vertical().show(ui,|ui|{
                for (i,m) in snapshot.monitors.iter().enumerate(){
                    let a=self.settings.monitors.entry(m.id.clone()).or_default();
                    let p=snapshot.playback.get(&m.id);
                    ui.scope_builder(egui::UiBuilder::new().id_salt(&m.id),|ui|{
                        ui.horizontal(|ui|{
                            theme::monitor_icon(ui);
                            ui.label(RichText::new(format!("{} {}",t(en,"Monitor","Display"),i+1)).font(theme::bold(14.0)).color(theme::TITLE));
                            ui.label(RichText::new(format!("{} × {}",m.width,m.height)).size(12.0).color(theme::MUTED));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                                ui.checkbox(&mut a.enabled,t(en,"Aktiv","Enabled"));
                            });
                        });
                        ui.add_enabled_ui(a.enabled,|ui|{
                            let path=a.folder.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||t(en,"Kein Bilderordner ausgewählt","No image folder selected").to_owned());
                            ui.horizontal(|ui|{
                                let width=(ui.available_width()-theme::CONTROL_HEIGHT-ui.spacing().item_spacing.x).max(64.0);
                                theme::path_field(ui,&path,width);
                                if theme::icon_button(ui,theme::Icon::Folder,t(en,"Bilderordner wählen · JPG, PNG, BMP, WebP","Choose image folder · JPG, PNG, BMP, WebP"),false).clicked(){
                                    if let Some(dir)=rfd::FileDialog::new().pick_folder(){a.folder=Some(dir);}
                                }
                            });
                            ui.horizontal(|ui|{
                                ui.label(RichText::new(t(en,"Intervall","Interval")).size(13.0).color(theme::MUTED));
                                let old_unit=a.unit.unwrap_or_else(||TimeUnit::suitable(a.seconds));
                                ui.scope(|ui|{
                                    theme::interval_style(ui);
                                    ui.horizontal(|ui|{
                                        if !a.manual{
                                            let mut amount=old_unit.amount(a.seconds);
                                            let factor=f64::from(old_unit.factor());
                                            let decimals=if old_unit==TimeUnit::Seconds{0}else{4};
                                            let width=if format_interval(amount,old_unit).len()>5 {72.0} else {48.0};
                                            let interval=egui::DragValue::new(&mut amount)
                                                .range(1.0/factor..=f64::from(MAX_INTERVAL)/factor)
                                                .min_decimals(0).max_decimals(decimals).speed(0.1)
                                                .custom_formatter(move |value,_| format_interval(value,old_unit))
                                                .custom_parser(move |value| parse_interval(value,old_unit));
                                            let response=ui.add_sized([width,theme::CONTROL_HEIGHT],interval)
                                                .on_hover_text(t(en,"Ganze Einheiten, Dezimalzahl oder M:SS / H:MM:SS","Whole units, decimal number or M:SS / H:MM:SS"));
                                            let r=response.rect;
                                            ui.painter().line_segment([r.left_bottom()+egui::vec2(3.0,-1.0),r.right_bottom()+egui::vec2(-3.0,-1.0)],egui::Stroke::new(1.0_f32,if response.has_focus(){theme::CYAN}else{theme::BORDER}));
                                            if response.changed(){a.seconds=old_unit.seconds(amount);a.unit=Some(old_unit);}
                                        }
                                        let mut mode=if a.manual{None}else{Some(old_unit)};
                                        let previous=mode;
                                        egui::ComboBox::from_id_salt("interval-unit").width(84.0)
                                            .selected_text(if a.manual{t(en,"Manuell","Manual")}else{unit_label(en,old_unit)})
                                            .show_ui(ui,|ui|{
                                                for choice in [TimeUnit::Seconds,TimeUnit::Minutes,TimeUnit::Hours]{
                                                    ui.selectable_value(&mut mode,Some(choice),unit_label(en,choice));
                                                }
                                                ui.selectable_value(&mut mode,None,t(en,"Manuell","Manual"));
                                            });
                                        if mode!=previous{
                                            a.manual=mode.is_none();
                                            if let Some(unit)=mode{a.unit=Some(unit);}
                                        }
                                    });
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                                    if ui.add_enabled_ui(a.folder.is_some(),|ui|theme::icon_button(ui,theme::Icon::Next,t(en,"Nächstes Bild","Next image"),false)).inner.clicked(){advance.push(m.id.clone());}
                                    ui.checkbox(&mut a.shuffle,t(en,"Zufällig","Shuffle"));
                                });
                            });
                        });
                        let current=p.and_then(|p|p.current.as_ref()).map(|path|path.file_name().unwrap_or_default().to_string_lossy());
                        let label=if !a.enabled{t(en,"Monitor deaktiviert","Display disabled").to_owned()}
                            else if let Some(name)=current{format!("{}: {}{}",t(en,"Aktuelles Bild","Current image"),name,if a.manual{t(en," · Manueller Wechsel"," · Manual mode")}else{""})}
                            else if a.manual{t(en,"Manueller Wechsel · Hintergrund bleibt unverändert","Manual mode · Wallpaper stays unchanged").to_owned()}
                            else{t(en,"Noch kein Bild gewechselt","No image changed yet").to_owned()};
                        ui.add(egui::Label::new(RichText::new(&label).size(12.0).color(theme::MUTED)).truncate()).on_hover_text(&label);
                        if a.enabled{
                            if let Some(p)=p{
                                if p.empty{ui.label(RichText::new(t(en,"Keine Bilder – Monitor bleibt unverändert","No images – display remains unchanged")).color(theme::MUTED));}
                                if let Some(error)=&p.error{ui.label(RichText::new(error).color(theme::ERROR));}
                            }
                        }
                    });
                    ui.add_space(14.0);
                }
                if snapshot.monitors.is_empty(){ui.label(t(en,"Keine aktiven Monitore erkannt.","No active monitors detected."));}
                if let Some(error)=&snapshot.monitor_error{ui.label(RichText::new(error).color(theme::ERROR));}
            });
        });
        if self.system_settings{
            let mut close=false;let mut reset=false;let mut hide=false;let mut install=false;
            let old_language=self.settings.english;
            theme::settings_window(&ctx,|ui,body_height|{
                ui.horizontal(|ui|{
                    ui.label(RichText::new(t(en,"Einstellungen","Settings")).font(theme::bold(16.0)).color(theme::TITLE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                        close=theme::icon_button(ui,theme::Icon::Close,t(en,"Schließen","Close"),false).clicked();
                    });
                });
                ui.horizontal(|ui|{
                    for (tab,label) in [
                        (SettingsTab::General,t(en,"Allgemein","General")),
                        (SettingsTab::Updates,t(en,"Updates","Updates")),
                        (SettingsTab::Maintenance,t(en,"Wartung","Maintenance")),
                    ]{
                        if theme::settings_tab(ui,label,self.settings_tab==tab).clicked(){self.settings_tab=tab;}
                    }
                });
                ui.add_space(6.0);
                let width=ui.available_width();
                // Reserve the entire dialog width before laying out any individual tab.
                // Keep the header and footer outside the scroll area.
                egui::ScrollArea::vertical()
                    .id_salt(("settings-content",self.settings_tab))
                    .max_height(body_height).auto_shrink([false,false])
                    .show(ui,|ui|{
                        ui.set_width(ui.available_width().min(width));
                        match self.settings_tab{
                            SettingsTab::General=>{
                                ui.horizontal(|ui|{
                                    ui.label(RichText::new(t(en,"Sprache","Language")).size(13.0));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                                        ui.scope(|ui|{
                                            theme::interval_style(ui);
                                            egui::ComboBox::from_id_salt("settings-language").width(94.0)
                                                .selected_text(if self.settings.english{"English"}else{"Deutsch"}).show_ui(ui,|ui|{
                                                    ui.selectable_value(&mut self.settings.english,false,"Deutsch");
                                                    ui.selectable_value(&mut self.settings.english,true,"English");
                                                });
                                        });
                                    });
                                });
                                ui.label(RichText::new(t(en,"Programmverhalten","Program behavior")).small().color(theme::MUTED));
                                theme::preference_toggle(ui,t(en,"Diashow beim Programmstart","Start slideshow on launch"),&mut self.settings.start_slideshow);
                                #[cfg(windows)]{
                                    if let Some(mut enabled)=self.autostart{
                                        if theme::preference_toggle(ui,t(en,"Mit Windows starten","Start with Windows"),&mut enabled){
                                            match desktop::set_startup(enabled){
                                                Ok(())=>{self.autostart=Some(enabled);self.status=String::new();self.error=false;}
                                                Err(e)=>{self.status=e;self.error=true;}
                                            }
                                        }
                                    }else{ui.label(RichText::new(t(en,"Autostart nicht verfügbar","Startup unavailable")).color(theme::MUTED));}
                                    ui.add_enabled_ui(self.tray.is_some(),|ui|{
                                        theme::preference_toggle(ui,t(en,"Im Tray starten","Start in tray"),&mut self.settings.start_hidden);
                                        theme::preference_toggle(ui,t(en,"Beim Schließen in den Tray","Close to tray"),&mut self.settings.close_to_tray);
                                        hide=ui.add(egui::Button::new(t(en,"In den Tray","Hide to tray")).frame(false)).clicked();
                                    });
                                }
                            }
                            SettingsTab::Updates=>{
                                install=self.updater.ui(ui,en,&mut self.settings.auto_update,!self.reset);
                            }
                            SettingsTab::Maintenance=>{
                                ui.label(RichText::new(t(en,"Programmeinstellungen zurücksetzen","Reset program settings")).font(theme::bold(14.0)).color(theme::TITLE));
                                ui.label(RichText::new(t(en,"Entfernt die lokalen WallpaperXar-Einstellungen und die eigene Autostartverknüpfung. Deine Bilder bleiben unverändert.","Removes local WallpaperXar settings and its own startup shortcut. Your images remain unchanged.")).size(13.0).color(theme::MUTED));
                                ui.add_space(6.0);
                                reset=ui.button(RichText::new(t(en,"Zurücksetzen","Reset settings")).color(theme::ERROR)).clicked();
                            }
                        }
                    });
                ui.add_space(4.0);
                ui.horizontal(|ui|{
                    ui.label(RichText::new("/").font(theme::bold(12.0)).color(theme::CYAN));
                    ui.label(RichText::new("by RendoXar").font(theme::bold(11.0)).color(theme::TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                        ui.label(RichText::new(if self.saved==self.settings && !self.error{t(en,"Änderungen werden automatisch gespeichert","Changes are saved automatically")}else if self.error{t(en,"Status im Hauptfenster prüfen","Check status in main window")}else{t(en,"Änderungen werden gespeichert","Saving changes")}).small().color(theme::MUTED));
                    });
                });
            });
            self.system_settings=!close&&!reset&&!hide;
            if old_language!=self.settings.english{
                #[cfg(windows)]
                if let Some(tray)=&self.tray{tray.language(self.settings.english);}
            }
            if reset{self.reset=true;}
            #[cfg(windows)]
            if hide{self.in_tray=true;Tray::hide(&ctx);}
            if install{
                self.sync_assignments();
                self.save();
                if self.saved!=self.settings{self.updater.error("Settings could not be saved");}
                else{match self.updater.install(self.settings.english){
                    Ok(())=>{
                        self.exiting=true;self.system_settings=false;self.set_running(false);
                        self.slideshow.send(SlideCommand::Quit);
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;
                    }
                    Err(e)=>self.updater.error(e),
                }}
            }
        }
        if self.reset{
            egui::Window::new(t(en,"Einstellungen löschen?","Remove settings?"))
                .id(egui::Id::new("wallpaperxar-reset"))
                .anchor(egui::Align2::CENTER_CENTER,egui::Vec2::ZERO)
                .collapsible(false).resizable(false).default_width(420.0).show(&ctx,|ui|{
                ui.set_max_width(420.0);
                ui.label(t(en,"Nur WallpaperXar-Einstellungen und der eigene Autostart werden entfernt. Bilder bleiben unverändert.","Only WallpaperXar settings and its startup shortcut are removed. Images are not touched."));
                ui.horizontal(|ui|{
                    if ui.button(t(en,"Löschen","Remove")).clicked(){
                        #[cfg(windows)]
                        let startup_result=desktop::set_startup(false);
                        #[cfg(not(windows))]
                        let startup_result:Result<(),String>=Ok(());
                        match startup_result.and_then(|_|Settings::reset()){
                            Ok(())=>{
                                self.set_running(false);self.settings=Settings::default();self.saved=self.settings.clone();advance.clear();self.reset=false;
                                #[cfg(windows)]{self.autostart=Some(false);if let Some(tray)=&self.tray{tray.language(false);}}
                            }
                            Err(e)=>{self.status=e;self.error=true;}
                        }
                    }
                    if ui.button(t(en,"Abbrechen","Cancel")).clicked(){self.reset=false;}
                });
            });
        }
        self.sync_assignments();
        for id in advance{self.slideshow.send(SlideCommand::Next(id));}
        if !ctx.input(|i|i.pointer.any_down())||ctx.input(|i|i.viewport().close_requested()){self.save();}
        chrome::resize_edges(&ctx);
        // Keep the first real UI frame and startup acknowledgement before hiding.
        crate::updater::acknowledge_start();
        if self.first_frame{
            self.first_frame=false;
            #[cfg(windows)]
            if self.settings.start_hidden && self.tray.is_some(){
                self.in_tray=true;
                Tray::hide(&ctx);
            }
        }
    }
    fn on_exit(&mut self,_:Option<&eframe::glow::Context>){
        self.slideshow.send(SlideCommand::Quit);
        self.save();
    }
}

#[cfg(test)]
mod interval_display_tests {
    use super::*;

    #[test]
    fn displays_whole_and_fractional_units_readably() {
        assert_eq!(format_interval(10.0, TimeUnit::Minutes), "10");
        assert_eq!(format_interval(TimeUnit::Hours.amount(MAX_INTERVAL), TimeUnit::Hours), "99:59:59");
        assert_eq!(format_interval(TimeUnit::Minutes.amount(61), TimeUnit::Minutes), "1:01");
        assert_eq!(format_interval(TimeUnit::Hours.amount(3601), TimeUnit::Hours), "1:00:01");
    }

    #[test]
    fn displayed_values_round_trip_without_changing_seconds() {
        for seconds in [1, 59, 60, 61, 600, 3599, 3600, 3601, MAX_INTERVAL] {
            for unit in [TimeUnit::Seconds, TimeUnit::Minutes, TimeUnit::Hours] {
                let display = format_interval(unit.amount(seconds), unit);
                assert_eq!(unit.seconds(parse_interval(&display, unit).unwrap()), seconds);
            }
        }
        assert_eq!(TimeUnit::Hours.seconds(parse_interval("1,5", TimeUnit::Hours).unwrap()), 5400);
        assert_eq!(TimeUnit::Minutes.seconds(parse_interval("1.5", TimeUnit::Minutes).unwrap()), 90);
        assert!(parse_interval("1:60", TimeUnit::Minutes).is_none());
        assert!(parse_interval("1:00:60", TimeUnit::Hours).is_none());
    }
}
