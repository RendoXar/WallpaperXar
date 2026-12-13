use crate::{chrome,theme,settings::Settings,wallpaper::{self,Monitor}};
use eframe::egui::{self,RichText,TextureHandle};
use std::{collections::HashMap,path::PathBuf,time::{Duration,Instant}};
#[cfg(windows)]
use crate::desktop::{self,Tray,Command};

#[derive(Default)]
struct Playback{
    current:Option<PathBuf>,
    due:Option<Instant>,
    error:Option<String>,
    empty:bool,
}
pub struct WallpaperXar{
    settings:Settings,
    saved:Settings,
    monitors:Vec<Monitor>,
    playback:HashMap<String,Playback>,
    running:bool,
    banner:Option<TextureHandle>,
    status:String,
    error:bool,
    refresh:Instant,
    reset:bool,
    #[cfg(windows)] tray:Option<Tray>,
    #[cfg(windows)] autostart:Option<bool>,
    first_frame:bool,
    exiting:bool,
}
fn t<'a>(english:bool,de:&'a str,en:&'a str)->&'a str{if english{en}else{de}}
impl WallpaperXar{
    pub fn new(cc:&eframe::CreationContext<'_>)->Self{
        let (settings,status,error)=match Settings::load(){Ok(s)=>(s,String::new(),false),Err(e)=>(Settings::default(),e,true)};
        let running=settings.start_slideshow && !error;
        let mut app=Self{saved:settings.clone(),settings,monitors:Vec::new(),playback:HashMap::new(),running,banner:None,status,error,refresh:Instant::now(),reset:false,
            #[cfg(windows)] tray:None,#[cfg(windows)] autostart:None,first_frame:true,exiting:false};
        #[cfg(windows)]{
            match Tray::new(cc,app.settings.english){Ok(tray)=>{tray.running(running);app.tray=Some(tray);},Err(e)=>{app.status=e;app.error=true;}}
            match desktop::startup_enabled(){Ok(enabled)=>app.autostart=Some(enabled),Err(e)=>{app.status=e;app.error=true;}}
        }
        #[cfg(not(windows))] let _=cc;
        app.refresh_monitors();
        app
    }
    fn set_running(&mut self,running:bool){
        if running && !self.running{for p in self.playback.values_mut(){p.due=None;}}
        self.running=running;
        #[cfg(windows)]
        if let Some(tray)=&self.tray{tray.running(running);}
    }
    fn refresh_monitors(&mut self){
        match wallpaper::monitors(){
            Ok(monitors)=>{self.monitors=monitors;self.playback.retain(|id,_|self.monitors.iter().any(|m|m.id==*id));}
            Err(e)=>{self.status=e;self.error=true;}
        }
        self.refresh=Instant::now()+Duration::from_secs(10);
    }
    fn save(&mut self){
        if self.saved!=self.settings{
            match self.settings.save(){
                Ok(())=>{self.saved=self.settings.clone();}
                Err(e)=>{self.status=e;self.error=true;}
            }
        }
    }
    fn advance(&mut self,id:&str){
        let Some(a)=self.settings.monitors.get(id) else{return};
        if !a.enabled{return;}
        let Some(folder)=&a.folder else{return};
        let p=self.playback.entry(id.to_owned()).or_default();
        p.due=Some(Instant::now()+Duration::from_secs(u64::from(a.seconds)));
        let result=wallpaper::images(folder).and_then(|files|{
            let Some(next)=wallpaper::next(&files,p.current.as_deref(),a.shuffle) else{return Ok(None)};
            wallpaper::set(id,&next)?;
            Ok(Some(next))
        });
        match result{
            Ok(Some(path))=>{p.current=Some(path);p.error=None;p.empty=false;}
            Ok(None)=>{p.current=None;p.error=None;p.empty=true;}
            Err(e)=>{p.error=Some(e);p.empty=false;}
        }
    }
}
impl eframe::App for WallpaperXar{
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        let en=self.settings.english;
        #[cfg(windows)]{
            let commands=self.tray.as_ref().map(Tray::commands).unwrap_or_default();
            for command in commands{
                match command{
                    Command::Open=>Tray::show(ctx),
                    Command::Start=>self.set_running(true),
                    Command::Stop=>self.set_running(false),
                    Command::Exit=>{self.exiting=true;self.set_running(false);ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
                }
            }
            if self.first_frame && self.settings.start_hidden && self.tray.is_some(){Tray::hide(ctx);}
            if ctx.input(|i|i.viewport().close_requested()) && !self.exiting && self.settings.close_to_tray && self.tray.is_some(){
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                Tray::hide(ctx);
                self.save();
            }
        }
        self.first_frame=false;
        if self.exiting{self.save();return;}
        if Instant::now()>=self.refresh{self.refresh_monitors();}
        if self.banner.is_none(){self.banner=Some(chrome::banner(ctx));}
        if let Some(banner)=&self.banner{
            if let Some(de)=chrome::show(ctx,banner,"WallpaperXar",env!("CARGO_PKG_VERSION"),t(en,"Wallpaper · Monitore · Diashow","Wallpaper · Monitors · Slideshow"),!en){
                self.settings.english=!de;
                #[cfg(windows)]
                if let Some(tray)=&self.tray{tray.language(!de);}
            }
        }
        let mut advance=Vec::new();
        egui::TopBottomPanel::bottom("footer").frame(theme::footer()).show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.label(RichText::new("by RendoXar").small().color(theme::MUTED));
                if !self.status.is_empty(){ui.label(RichText::new(&self.status).color(if self.error{theme::ERROR}else{theme::TEXT}));}
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if ui.add(theme::primary(if self.running{t(en,"Diashow stoppen","Stop slideshow")}else{t(en,"Diashow starten","Start slideshow")})).clicked(){
                        self.set_running(!self.running);
                    }
                    ui.label(RichText::new(if self.running{t(en,"Aktiv","Running")}else{t(en,"Gestoppt","Stopped")}).color(if self.running{theme::SUCCESS}else{theme::MUTED}));
                });
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::default().fill(theme::WINDOW).inner_margin(20)).show(ctx,|ui|{
            ui.horizontal(|ui|{
                theme::heading(ui,t(en,"Deine Monitore","Your monitors"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if ui.button(t(en,"Aktualisieren","Refresh")).clicked(){self.refresh_monitors();}
                    if ui.button(t(en,"Einstellungen zurücksetzen","Reset settings")).clicked(){self.reset=true;}
                });
            });
            ui.label(RichText::new(t(en,"Monitore von links nach rechts · JPG, PNG, BMP und WebP","Displays ordered left to right · JPG, PNG, BMP and WebP")).color(theme::MUTED));
            ui.separator();
            ui.horizontal_wrapped(|ui|{
                ui.checkbox(&mut self.settings.start_slideshow,t(en,"Diashow beim Programmstart","Start slideshow on launch"));
                #[cfg(windows)]{
                    if let Some(mut enabled)=self.autostart{
                        if ui.checkbox(&mut enabled,t(en,"Mit Windows starten","Start with Windows")).changed(){
                            match desktop::set_startup(enabled){
                                Ok(())=>{self.autostart=Some(enabled);self.status=String::new();self.error=false;}
                                Err(e)=>{self.status=e;self.error=true;}
                            }
                        }
                    }else{ui.label(RichText::new(t(en,"Autostart nicht verfügbar","Startup unavailable")).color(theme::MUTED));}
                    ui.add_enabled_ui(self.tray.is_some(),|ui|{
                        ui.checkbox(&mut self.settings.start_hidden,t(en,"Im Tray starten","Start in tray"));
                        ui.checkbox(&mut self.settings.close_to_tray,t(en,"Beim Schließen in den Tray","Close to tray"));
                        if ui.button(t(en,"In den Tray","Hide to tray")).clicked(){Tray::hide(ctx);}
                    });
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().show(ui,|ui|{
                for (i,m) in self.monitors.iter().enumerate(){
                    let a=self.settings.monitors.entry(m.id.clone()).or_default();
                    let before=a.clone();
                    let p=self.playback.entry(m.id.clone()).or_default();
                    theme::panel().show(ui,|ui|{
                        ui.horizontal(|ui|{
                            theme::section(ui,"image",&format!("{} {}   ·   {} × {}",t(en,"Monitor","Display"),i+1,m.width,m.height));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.checkbox(&mut a.enabled,t(en,"Aktiv","Enabled"));});
                        });
                        ui.add_enabled_ui(a.enabled,|ui|{
                            ui.label(RichText::new(t(en,"Bilderordner","Image folder")).font(theme::bold(14.0)));
                            let path=a.folder.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||t(en,"Ordner wählen …","Choose folder …").to_owned());
                            if ui.add_sized([ui.available_width(),34.0],egui::Button::new(&path).truncate()).on_hover_text(&path).clicked(){
                                if let Some(dir)=rfd::FileDialog::new().pick_folder(){a.folder=Some(dir);}
                            }
                            ui.horizontal(|ui|{
                                ui.label(t(en,"Intervall (Sekunden)","Interval (seconds)"));
                                ui.add(egui::DragValue::new(&mut a.seconds).range(1..=359999));
                                ui.checkbox(&mut a.shuffle,t(en,"Zufällig","Shuffle"));
                                if ui.add_enabled(a.folder.is_some(),egui::Button::new(t(en,"Nächstes Bild","Next image"))).clicked(){advance.push(m.id.clone());}
                            });
                            if let Some(path)=&p.current{ui.label(RichText::new(path.file_name().unwrap_or_default().to_string_lossy()).color(theme::MUTED));}
                            if p.empty{ui.label(RichText::new(t(en,"Keine Bilder – Monitor bleibt unverändert","No images – display remains unchanged")).color(theme::MUTED));}
                            if let Some(error)=&p.error{ui.label(RichText::new(error).color(theme::ERROR));}
                        });
                    });
                    if *a!=before{p.due=None;if a.folder!=before.folder{p.current=None;p.error=None;p.empty=false;}}
                    ui.add_space(10.0);
                }
                if self.monitors.is_empty(){ui.label(t(en,"Keine aktiven Monitore erkannt.","No active monitors detected."));}
            });
        });
        if self.reset{
            egui::Window::new(t(en,"Einstellungen löschen?","Remove settings?")).collapsible(false).resizable(false).show(ctx,|ui|{
                ui.label(t(en,"Nur WallpaperXar-Einstellungen und der eigene Autostart werden entfernt. Bilder bleiben unverändert.","Only WallpaperXar settings and its startup shortcut are removed. Images are not touched."));
                ui.horizontal(|ui|{
                    if ui.button(t(en,"Löschen","Remove")).clicked(){
                        #[cfg(windows)]
                        let startup_result=desktop::set_startup(false);
                        #[cfg(not(windows))]
                        let startup_result:Result<(),String>=Ok(());
                        match startup_result.and_then(|_|Settings::reset()){
                            Ok(())=>{
                                self.set_running(false);self.settings=Settings::default();self.saved=self.settings.clone();self.playback.clear();advance.clear();self.reset=false;
                                #[cfg(windows)]{self.autostart=Some(false);if let Some(tray)=&self.tray{tray.language(false);}}
                            }
                            Err(e)=>{self.status=e;self.error=true;}
                        }
                    }
                    if ui.button(t(en,"Abbrechen","Cancel")).clicked(){self.reset=false;}
                });
            });
        }
        if self.running && !self.reset{
            for m in &self.monitors{
                if self.settings.monitors.get(&m.id).is_some_and(|a|a.enabled&&a.folder.is_some()) && self.playback.get(&m.id).and_then(|p|p.due).is_none_or(|due|due<=Instant::now()){
                    advance.push(m.id.clone());
                }
            }
        }
        advance.sort();advance.dedup();
        for id in advance{self.advance(&id);}
        // Empty default assignments do not create a settings file after reset or on first launch.
        self.settings.monitors.retain(|_,a|*a!=Default::default());
        if !ctx.input(|i|i.pointer.any_down())||ctx.input(|i|i.viewport().close_requested()){self.save();}
        ctx.request_repaint_after(Duration::from_secs(1));
        chrome::resize_edges(ctx);
    }
    fn on_exit(&mut self,_:Option<&eframe::glow::Context>){self.save();}
}
