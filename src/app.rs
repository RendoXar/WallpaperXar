use crate::{chrome,theme,settings::{Settings,Assignment},slideshow::{Slideshow,Command as SlideCommand}};
use eframe::egui::{self,RichText,TextureHandle};
use std::{collections::BTreeMap,time::Duration};
#[cfg(windows)]
use crate::desktop::{self,Tray,Command};

pub struct WallpaperXar{
    settings:Settings,
    saved:Settings,
    slideshow:Slideshow,
    sent_assignments:BTreeMap<String,Assignment>,
    running:bool,
    banner:Option<TextureHandle>,
    status:String,
    error:bool,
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
        let sent_assignments=settings.monitors.clone();
        let slideshow=Slideshow::new(sent_assignments.clone(),running);
        let mut app=Self{saved:settings.clone(),settings,slideshow,sent_assignments,running,banner:None,status,error,reset:false,
            #[cfg(windows)] tray:None,#[cfg(windows)] autostart:None,first_frame:true,exiting:false};
        #[cfg(windows)]{
            match Tray::new(cc,app.settings.english,app.slideshow.sender()){Ok(tray)=>{app.tray=Some(tray);},Err(e)=>{app.status=e;app.error=true;}}
            match desktop::startup_enabled(){Ok(enabled)=>app.autostart=Some(enabled),Err(e)=>{app.status=e;app.error=true;}}
        }
        #[cfg(not(windows))] let _=cc;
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
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        let en=self.settings.english;
        let snapshot=self.slideshow.snapshot();
        self.running=snapshot.running;
        #[cfg(windows)]{
            let commands=self.tray.as_ref().map(Tray::commands).unwrap_or_default();
            for command in commands{
                match command{
                    Command::Open=>Tray::show(ctx),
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
                    if ui.button(t(en,"Aktualisieren","Refresh")).clicked(){self.slideshow.send(SlideCommand::Refresh);}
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
                for (i,m) in snapshot.monitors.iter().enumerate(){
                    let a=self.settings.monitors.entry(m.id.clone()).or_default();
                    let p=snapshot.playback.get(&m.id);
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
                            if let Some(p)=p{
                                if let Some(path)=&p.current{ui.label(RichText::new(path.file_name().unwrap_or_default().to_string_lossy()).color(theme::MUTED));}
                                if p.empty{ui.label(RichText::new(t(en,"Keine Bilder – Monitor bleibt unverändert","No images – display remains unchanged")).color(theme::MUTED));}
                                if let Some(error)=&p.error{ui.label(RichText::new(error).color(theme::ERROR));}
                            }
                        });
                    });
                    ui.add_space(10.0);
                }
                if snapshot.monitors.is_empty(){ui.label(t(en,"Keine aktiven Monitore erkannt.","No active monitors detected."));}
                if let Some(error)=&snapshot.monitor_error{ui.label(RichText::new(error).color(theme::ERROR));}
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
        ctx.request_repaint_after(Duration::from_secs(1));
        chrome::resize_edges(ctx);
    }
    fn on_exit(&mut self,_:Option<&eframe::glow::Context>){
        self.slideshow.send(SlideCommand::Quit);
        self.save();
    }
}
