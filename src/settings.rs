//! Local preferences only. No image cache or registry access.
use serde::{Deserialize,Serialize};
use std::{collections::BTreeMap,fs,path::{Path,PathBuf},io::Write};

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(default)]
pub struct Assignment{
    pub folder:Option<PathBuf>,
    pub seconds:u32,
    pub shuffle:bool,
    pub enabled:bool,
}
impl Default for Assignment{
    fn default()->Self{Self{folder:None,seconds:60,shuffle:true,enabled:true}}
}
#[derive(Clone,Debug,Default,Serialize,Deserialize,PartialEq,Eq)]
#[serde(default)]
pub struct Settings{
    pub english:bool,
    pub monitors:BTreeMap<String,Assignment>,
}
fn path()->Result<PathBuf,String>{
    std::env::var_os("APPDATA").map(PathBuf::from).map(|p|p.join("RendoXar").join("WallpaperXar").join("settings.json"))
        .ok_or_else(||"APPDATA unavailable".into())
}
fn stale(dir:&Path)->std::io::Result<()>{
    let entries=match fs::read_dir(dir){Ok(e)=>e,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(()),Err(e)=>return Err(e)};
    for entry in entries{
        let entry=entry?;
        let name=entry.file_name();
        let Some(name)=name.to_str() else{continue};
        let parts:Vec<_>=name.split('.').collect();
        if parts.len()!=4 || parts[0]!="settings" || parts[3]!="tmp" || parts[1].parse::<u32>().is_err() || parts[2].parse::<u128>().is_err(){continue;}
        let meta=fs::symlink_metadata(entry.path())?;
        if meta.is_file() && meta.modified()?.elapsed().is_ok_and(|age|age.as_secs()>86400){fs::remove_file(entry.path())?;}
    }
    Ok(())
}
impl Settings{
    pub fn load()->Result<Self,String>{
        let path=path()?;
        stale(path.parent().ok_or("Missing parent")?).map_err(|e|e.to_string())?;
        match fs::read(path){
            Ok(bytes)=>{
                let mut s:Self=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
                for a in s.monitors.values_mut(){a.seconds=a.seconds.clamp(1,359999);}
                Ok(s)
            }
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(Self::default()),
            Err(e)=>Err(e.to_string()),
        }
    }
    pub fn save(&self)->Result<(),String>{
        let path=path()?;
        let parent=path.parent().ok_or("Missing parent")?;
        fs::create_dir_all(parent).map_err(|e|e.to_string())?;
        let tmp=path.with_extension(format!("{}.{}.tmp",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos()));
        let bytes=serde_json::to_vec_pretty(self).map_err(|e|e.to_string())?;
        let mut file=fs::OpenOptions::new().create_new(true).write(true).open(&tmp).map_err(|e|e.to_string())?;
        let result=(||{file.write_all(&bytes)?;file.sync_all()?;drop(file);fs::rename(&tmp,&path)})();
        if result.is_err(){let _=fs::remove_file(&tmp);}
        result.map_err(|e|e.to_string())
    }
    pub fn reset()->Result<(),String>{
        let path=path()?;
        match fs::remove_file(&path){
            Ok(())=>(),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>(),
            Err(e)=>return Err(e.to_string()),
        }
        if let Some(dir)=path.parent(){stale(dir).map_err(|e|e.to_string())?;let _=fs::remove_dir(dir);}
        Ok(())
    }
}
