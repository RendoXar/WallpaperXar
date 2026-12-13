//! Native Windows tray, single-instance guard and explicit startup shortcut.
use std::{path::{Path,PathBuf},os::windows::ffi::{OsStrExt,OsStringExt},sync::mpsc};
use eframe::egui;
use raw_window_handle::{HasWindowHandle,RawWindowHandle};
use tray_icon::{Icon,MouseButton,MouseButtonState,TrayIcon,TrayIconBuilder,TrayIconEvent,menu::{Menu,MenuEvent,MenuItem}};
use windows::{core::{w,Interface,PCWSTR},Win32::{
    Foundation::{CloseHandle,GetLastError,ERROR_ALREADY_EXISTS,HANDLE,HWND},
    System::{Com::{CoCreateInstance,CoInitializeEx,CoTaskMemFree,CoUninitialize,IPersistFile,CLSCTX_ALL,COINIT_APARTMENTTHREADED,STGM_READ},Threading::CreateMutexW},
    UI::{Shell::{SHGetKnownFolderPath,FOLDERID_Startup,KNOWN_FOLDER_FLAG,IShellLinkW,ShellLink},WindowsAndMessaging::{FindWindowW,ShowWindow,SetForegroundWindow,MessageBoxW,MB_OK,MB_ICONERROR,SW_RESTORE}},
}};
pub struct Instance(HANDLE);
impl Instance{
    pub fn acquire()->Result<Option<Self>,String>{
        unsafe{
            let handle=CreateMutexW(None,false,w!("Local\\RendoXar.WallpaperXar")).map_err(|e|e.to_string())?;
            if GetLastError()==ERROR_ALREADY_EXISTS{
                let _=CloseHandle(handle);
                if let Ok(hwnd)=FindWindowW(None,w!("WallpaperXar")){
                    let _=ShowWindow(hwnd,SW_RESTORE);
                    let _=SetForegroundWindow(hwnd);
                }
                Ok(None)
            }else{Ok(Some(Self(handle)))}
        }
    }
}
impl Drop for Instance{fn drop(&mut self){unsafe{let _=CloseHandle(self.0);}}}
pub fn show_error(message:&str){
    let text:Vec<u16>=message.encode_utf16().chain([0]).collect();
    unsafe{let _=MessageBoxW(None,PCWSTR(text.as_ptr()),w!("WallpaperXar"),MB_OK|MB_ICONERROR);}
}
struct Apartment;
impl Apartment{
    fn new()->Result<Self,String>{
        unsafe{CoInitializeEx(None,COINIT_APARTMENTTHREADED).ok().map_err(|e|e.to_string())?;}
        Ok(Self)
    }
}
impl Drop for Apartment{fn drop(&mut self){unsafe{CoUninitialize();}}}
fn wide(path:&Path)->Vec<u16>{path.as_os_str().encode_wide().chain([0]).collect()}
const MARKER:&str="RendoXar WallpaperXar startup shortcut";
fn startup_path()->Result<PathBuf,String>{
    unsafe{
        let ptr=SHGetKnownFolderPath(&FOLDERID_Startup,KNOWN_FOLDER_FLAG(0),None).map_err(|e|e.to_string())?;
        let path=PathBuf::from(std::ffi::OsString::from_wide(ptr.as_wide()));
        CoTaskMemFree(Some(ptr.0.cast()));
        Ok(path.join("RendoXar WallpaperXar.lnk"))
    }
}
fn owned_link(path:&Path)->Result<bool,String>{
    match std::fs::symlink_metadata(path){
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(false),
        Err(e)=>Err(e.to_string()),
        Ok(meta)=>{
            if !meta.is_file() || meta.file_type().is_symlink(){return Err("Startup path is not a regular shortcut".into());}
            let _apartment=Apartment::new()?;
            unsafe{
                let link:IShellLinkW=CoCreateInstance(&ShellLink,None,CLSCTX_ALL).map_err(|e|e.to_string())?;
                let persist:IPersistFile=link.cast().map_err(|e|e.to_string())?;
                let name=wide(path);
                persist.Load(PCWSTR(name.as_ptr()),STGM_READ).map_err(|e|e.to_string())?;
                let mut description=[0u16;256];
                link.GetDescription(&mut description).map_err(|e|e.to_string())?;
                let end=description.iter().position(|&c|c==0).unwrap_or(description.len());
                if String::from_utf16_lossy(&description[..end])!=MARKER{return Err("Unrelated startup shortcut; left unchanged".into());}
            }
            Ok(true)
        }
    }
}
pub fn startup_enabled()->Result<bool,String>{owned_link(&startup_path()?)}
pub fn set_startup(enable:bool)->Result<(),String>{
    let path=startup_path()?;
    let exists=owned_link(&path)?;
    if !enable{
        if exists{std::fs::remove_file(path).map_err(|e|e.to_string())?;}
        return Ok(());
    }
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;
    let target=wide(&exe);
    let name=wide(&path);
    let marker:Vec<u16>=MARKER.encode_utf16().chain([0]).collect();
    let _apartment=Apartment::new()?;
    unsafe{
        let link:IShellLinkW=CoCreateInstance(&ShellLink,None,CLSCTX_ALL).map_err(|e|e.to_string())?;
        link.SetPath(PCWSTR(target.as_ptr())).map_err(|e|e.to_string())?;
        link.SetArguments(w!("--autostart")).map_err(|e|e.to_string())?;
        link.SetDescription(PCWSTR(marker.as_ptr())).map_err(|e|e.to_string())?;
        let persist:IPersistFile=link.cast().map_err(|e|e.to_string())?;
        persist.Save(PCWSTR(name.as_ptr()),true).map_err(|e|e.to_string())?;
    }
    Ok(())
}
#[derive(Clone,Copy)]
pub enum Command{Open,Exit}
pub struct Tray{
    _icon:TrayIcon,
    receiver:mpsc::Receiver<Command>,
    open:MenuItem,
    start:MenuItem,
    stop:MenuItem,
    exit:MenuItem,
}
impl Tray{
    pub fn new(cc:&eframe::CreationContext<'_>,english:bool,slideshow:mpsc::Sender<crate::slideshow::Command>)->Result<Self,String>{
        let menu=Menu::new();
        let open=MenuItem::new("Open",true,None);
        let start=MenuItem::new("Start",true,None);
        let stop=MenuItem::new("Stop",true,None);
        let exit=MenuItem::new("Exit",true,None);
        menu.append_items(&[&open,&start,&stop,&exit]).map_err(|e|e.to_string())?;
        let image=crate::theme::window_icon();
        let icon=Icon::from_rgba(image.rgba,image.width,image.height).map_err(|e|e.to_string())?;
        let tray=TrayIconBuilder::new().with_menu(Box::new(menu)).with_icon(icon)
            .with_tooltip("WallpaperXar").with_menu_on_left_click(false).build().map_err(|e|e.to_string())?;
        let (sender,receiver)=mpsc::channel();
        let hwnd=match cc.window_handle().map_err(|e|e.to_string())?.as_raw(){
            RawWindowHandle::Win32(handle)=>handle.hwnd.get(),
            _=>return Err("Windows window handle unavailable".into()),
        };
        let open_window=move || unsafe{
            let hwnd=HWND(hwnd as *mut std::ffi::c_void);
            let _=ShowWindow(hwnd,SW_RESTORE);
            let _=SetForegroundWindow(hwnd);
        };
        let ctx=cc.egui_ctx.clone();
        let ids=[open.id().clone(),start.id().clone(),stop.id().clone(),exit.id().clone()];
        let tx=sender.clone();
        MenuEvent::set_event_handler(Some(move |event:MenuEvent|{
            use crate::slideshow::Command as SlideCommand;
            if event.id==ids[1]{let _=slideshow.send(SlideCommand::Run(true));return;}
            if event.id==ids[2]{let _=slideshow.send(SlideCommand::Run(false));return;}
            let command=if event.id==ids[0]{Command::Open}else if event.id==ids[3]{
                let _=slideshow.send(SlideCommand::Run(false));
                Command::Exit
            }else{return};
            // Re-show the native window for the UI's open/exit handling.
            open_window();
            let _=tx.send(command);
            ctx.request_repaint();
        }));
        let ctx=cc.egui_ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event:TrayIconEvent|{
            if matches!(event,TrayIconEvent::Click{button:MouseButton::Left,button_state:MouseButtonState::Up,..}){
                open_window();
                let _=sender.send(Command::Open);
                ctx.request_repaint();
            }
        }));
        let value=Self{_icon:tray,receiver,open,start,stop,exit};
        value.language(english);
        Ok(value)
    }
    pub fn commands(&self)->Vec<Command>{self.receiver.try_iter().collect()}
    pub fn language(&self,en:bool){
        self.open.set_text(if en{"Open WallpaperXar"}else{"WallpaperXar öffnen"});
        self.start.set_text(if en{"Start slideshow"}else{"Diashow starten"});
        self.stop.set_text(if en{"Stop slideshow"}else{"Diashow stoppen"});
        self.exit.set_text(if en{"Exit"}else{"Beenden"});
    }
    pub fn show(ctx:&egui::Context){ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));ctx.send_viewport_cmd(egui::ViewportCommand::Focus);}
    pub fn hide(ctx:&egui::Context){ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));}
}
