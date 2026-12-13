use crate::{chrome,theme,settings::Settings,wallpaper::{self,Monitor}};
use eframe::egui::{self,RichText,TextureHandle};
use std::{collections::HashMap,path::PathBuf,time::{Duration,Instant}};

#[derive(Default)]
struct Playback{
    current:Option<PathBuf>,
    due:Option<Instant>,
    error:Option<String>,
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
}
fn t<'a>(english:bool,de:&'a str,en:&'a str)->&'a str{if english{en}else{de}}
impl WallpaperXar{
    pub fn new()->Self{
        let (settings,status,error)=match Settings::load(){Ok(s)=>(s,String::new(),false),Err(e)=>(Settings::default(),e,true)};
        let mut app=Self{saved:settings.clone(),settings,monitors:Vec::new(),playback:HashMap::new(),running:false,banner:None,status,error,refresh:Instant::now(),reset:false};
        app.refresh_monitors();
        app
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
            let next=wallpaper::next(&files,p.current.as_deref(),a.shuffle).ok_or_else(||t(self.settings.english,"Keine Bilder im Ordner","No images in folder").to_owned())?;
            wallpaper::set(id,&next)?;
            Ok(next)
        });
        match result{
            Ok(path)=>{p.current=Some(path);p.error=None;}
            Err(e)=>{p.error=Some(e);}
        }
    }
}
impl eframe::App for WallpaperXar{
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        let en=self.settings.english;
        if Instant::now()>=self.refresh{self.refresh_monitors();}
        if self.banner.is_none(){self.banner=Some(chrome::banner(ctx));}
        if let Some(banner)=&self.banner{
            if let Some(de)=chrome::show(ctx,banner,"WallpaperXar",env!("CARGO_PKG_VERSION"),t(en,"Wallpaper · Monitore · Diashow","Wallpaper · Monitors · Slideshow"),!en){self.settings.english=!de;}
        }
        let mut advance=Vec::new();
        egui::TopBottomPanel::bottom("footer").frame(theme::footer()).show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.label(RichText::new("by RendoXar").small().color(theme::MUTED));
                if !self.status.is_empty(){ui.label(RichText::new(&self.status).color(if self.error{theme::ERROR}else{theme::TEXT}));}
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if ui.add(theme::primary(if self.running{t(en,"Diashow stoppen","Stop slideshow")}else{t(en,"Diashow starten","Start slideshow")})).clicked(){
                        self.running=!self.running;
                        if self.running{for p in self.playback.values_mut(){p.due=None;}}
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
            ui.label(RichText::new(t(en,"Monitore von links nach rechts. WebP wird in diesem Prüfstand direkt an Windows übergeben.","Displays ordered left to right. This test build passes WebP directly to Windows.")).color(theme::MUTED));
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
                            if let Some(error)=&p.error{ui.label(RichText::new(error).color(theme::ERROR));}
                        });
                    });
                    if *a!=before{p.due=None;if a.folder!=before.folder{p.current=None;p.error=None;}}
                    ui.add_space(10.0);
                }
                if self.monitors.is_empty(){ui.label(t(en,"Keine aktiven Monitore erkannt.","No active monitors detected."));}
            });
        });
        if self.reset{
            egui::Window::new(t(en,"Einstellungen löschen?","Remove settings?")).collapsible(false).resizable(false).show(ctx,|ui|{
                ui.label(t(en,"Nur WallpaperXar-Einstellungen werden entfernt. Bilder bleiben unverändert.","Only WallpaperXar settings are removed. Images are not touched."));
                ui.horizontal(|ui|{
                    if ui.button(t(en,"Löschen","Remove")).clicked(){
                        match Settings::reset(){Ok(())=>{self.running=false;self.settings=Settings::default();self.saved=self.settings.clone();self.playback.clear();self.reset=false;},Err(e)=>{self.status=e;self.error=true;}}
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
}
