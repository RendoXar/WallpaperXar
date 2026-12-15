//! Isolated Windows measurement only. No settings, updater, tray or wallpaper writes.
use eframe::egui;
use std::{fs::OpenOptions,io::Write,path::PathBuf,sync::{Arc,atomic::{AtomicU8,AtomicBool,Ordering}},thread,time::{Duration,Instant}};
use windows::Win32::{
    Foundation::FILETIME,
    System::{Threading::{GetCurrentProcess,GetProcessTimes},
        ProcessStatus::{GetProcessMemoryInfo,PROCESS_MEMORY_COUNTERS,PROCESS_MEMORY_COUNTERS_EX,PROCESS_MEMORY_COUNTERS_EX2}},
};
const PERIOD:Duration=Duration::from_secs(30);
const LABELS:[&str;8]=["A_headless","B_open_1","C_hidden","D_closed_1","E_open_2","F_closed_2","transition","complete"];
type Result<T>=std::result::Result<T,Box<dyn std::error::Error>>;

fn counters()->Result<(usize,Option<usize>,usize,u64)>{
    let process=unsafe{GetCurrentProcess()};
    let mut ex2=PROCESS_MEMORY_COUNTERS_EX2::default();
    ex2.cb=std::mem::size_of_val(&ex2) as u32;
    let (ws,private_ws,commit)=if unsafe{GetProcessMemoryInfo(process,(&mut ex2 as *mut PROCESS_MEMORY_COUNTERS_EX2).cast::<PROCESS_MEMORY_COUNTERS>(),ex2.cb)}.is_ok(){
        (ex2.WorkingSetSize,Some(ex2.PrivateWorkingSetSize),ex2.PrivateUsage)
    }else{
        let mut ex=PROCESS_MEMORY_COUNTERS_EX::default();
        ex.cb=std::mem::size_of_val(&ex) as u32;
        unsafe{GetProcessMemoryInfo(process,(&mut ex as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(),ex.cb)}?;
        (ex.WorkingSetSize,None,ex.PrivateUsage)
    };
    let (mut created,mut exited,mut kernel,mut user)=(FILETIME::default(),FILETIME::default(),FILETIME::default(),FILETIME::default());
    unsafe{GetProcessTimes(process,&mut created,&mut exited,&mut kernel,&mut user)}?;
    let ticks=|t:FILETIME|((t.dwHighDateTime as u64)<<32)|t.dwLowDateTime as u64;
    Ok((ws,private_ws,commit,ticks(kernel)+ticks(user)))
}

struct WindowProbe {
    phase:Arc<AtomicU8>,
    completed:Arc<AtomicBool>,
    visible_phase:u8,
    hide_first:bool,
    started:Option<Instant>,
    hidden:bool,
}
impl eframe::App for WindowProbe{
    fn logic(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        let Some(start)=self.started else{return;};
        let elapsed=start.elapsed();
        if elapsed<PERIOD{
            ctx.request_repaint_after(PERIOD-elapsed);
            return;
        }
        if self.hide_first && !self.hidden{
            self.hidden=true;
            self.started=Some(Instant::now());
            self.phase.store(2,Ordering::SeqCst);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            ctx.request_repaint_after(PERIOD);
        }else{
            self.phase.store(6,Ordering::SeqCst);
            self.completed.store(true,Ordering::SeqCst);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    fn ui(&mut self,root:&mut egui::Ui,_:&mut eframe::Frame){
        if self.hidden{return;}
        crate::chrome::show(root,"WallpaperXar","0.5.6 probe",true);
        egui::Panel::bottom("probe_footer").resizable(false).show_separator_line(false)
            .frame(crate::theme::footer()).show_inside(root,|ui|{
            ui.horizontal(|ui|{
                ui.label(egui::RichText::new("by RendoXar").font(crate::theme::bold(12.0)));
                ui.label("Diagnose · keine produktiven Änderungen");
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::default().fill(crate::theme::WINDOW).inner_margin(12)).show_inside(root,|ui|{
            crate::theme::heading(ui,"Monitore");
            for i in 1..=2{
                ui.scope_builder(egui::UiBuilder::new().id_salt(i),|ui|{
                    ui.horizontal(|ui|{
                        crate::theme::monitor_icon(ui);
                        ui.label(egui::RichText::new(format!("Monitor {i}")).font(crate::theme::bold(14.0)));
                        ui.label("3440 × 1440");
                        let mut active=true;ui.checkbox(&mut active,"Aktiv");
                    });
                    ui.horizontal(|ui|{
                        let width=(ui.available_width()-crate::theme::CONTROL_HEIGHT-ui.spacing().item_spacing.x).max(64.0);
                        crate::theme::path_field(ui,r"C:\WallpaperXar\Diagnostic",width);
                        let _=crate::theme::icon_button(ui,crate::theme::Icon::Folder,"Bilderordner",false);
                    });
                    ui.horizontal(|ui|{
                        ui.label("Intervall");
                        ui.scope(|ui|{
                            crate::theme::interval_style(ui);
                            let mut value=10.0_f64;
                            ui.add(egui::DragValue::new(&mut value));
                            egui::ComboBox::from_id_salt("unit").selected_text("Minuten").show_ui(ui,|ui|{ui.label("Minuten");});
                        });
                        let mut shuffle=false;ui.checkbox(&mut shuffle,"Zufällig");
                        let _=crate::theme::icon_button(ui,crate::theme::Icon::Next,"Nächstes Bild",false);
                    });
                    ui.label(egui::RichText::new("Aktuelles Bild: diagnostic.webp").small().color(crate::theme::MUTED));
                });
                ui.add_space(14.0);
            }
            ui.label("Automatische Messung – bitte das Fenster nicht schließen.");
        });
        if self.started.is_none(){
            self.started=Some(Instant::now());
            self.phase.store(self.visible_phase,Ordering::SeqCst);
            root.ctx().request_repaint_after(PERIOD);
        }
    }
}

fn window(phase:&Arc<AtomicU8>,visible_phase:u8,hide_first:bool)->Result<()>{
    phase.store(6,Ordering::SeqCst);
    let completed=Arc::new(AtomicBool::new(false));
    let state=Arc::clone(phase);
    let done=Arc::clone(&completed);
    let options=eframe::NativeOptions{
        run_and_return:true,
        viewport:egui::ViewportBuilder::default().with_decorations(false)
            .with_icon(crate::theme::window_icon()).with_inner_size(crate::theme::WINDOW_SIZE)
            .with_min_inner_size(crate::theme::MIN_WINDOW_SIZE),
        ..Default::default()
    };
    eframe::run_native("WallpaperXar memory probe",options,Box::new(move|cc|{
        crate::theme::apply(&cc.egui_ctx);
        Ok(Box::new(WindowProbe{phase:state,completed:done,visible_phase,hide_first,started:None,hidden:false}))
    }))?;
    if !completed.load(Ordering::SeqCst){return Err("Probe window closed before its planned transition".into());}
    Ok(())
}

pub fn run()->Result<PathBuf>{
    let path=std::env::current_exe()?.with_file_name(format!("memory-probe-{}.csv",std::process::id()));
    let mut file=OpenOptions::new().write(true).create_new(true).open(&path)?;
    writeln!(file,"elapsed_s,phase,pid,working_set_bytes,private_working_set_bytes,private_commit_bytes,cpu_percent_machine")?;
    let phase=Arc::new(AtomicU8::new(0));
    let stop=Arc::new(AtomicBool::new(false));
    // The real playback worker stays alive through both window lifetimes.
    // Empty assignments + stopped state: only monitor enumeration, no image writes.
    let _worker=crate::slideshow::Slideshow::new(Default::default(),false,||{});
    let sampler={
        let phase=Arc::clone(&phase);let stop=Arc::clone(&stop);
        thread::spawn(move||->std::io::Result<()>{
            let start=Instant::now();
            let cpus=thread::available_parallelism().map(|n|n.get()).unwrap_or(1) as f64;
            let mut last:Option<(Instant,u64)>=None;
            loop{
                let now=Instant::now();
                match counters(){
                    Ok((ws,pws,commit,ticks))=>{
                        let cpu=last.map(|(at,old)|format!("{:.4}",ticks.saturating_sub(old) as f64/10_000_000.0/now.duration_since(at).as_secs_f64().max(0.001)/cpus*100.0)).unwrap_or_default();
                        last=Some((now,ticks));
                        writeln!(file,"{:.3},{},{},{},{},{},{}",start.elapsed().as_secs_f64(),LABELS[phase.load(Ordering::SeqCst) as usize],std::process::id(),ws,pws.map(|v|v.to_string()).unwrap_or_default(),commit,cpu)?;
                    }
                    Err(_)=>{writeln!(file,"{:.3},measurement_error,{},,,,",start.elapsed().as_secs_f64(),std::process::id())?;}
                }
                file.flush()?;
                if stop.load(Ordering::SeqCst){break;}
                thread::park_timeout(Duration::from_secs(2));
            }
            Ok(())
        })
    };
    let result=(||->Result<()>{
        thread::sleep(PERIOD);
        window(&phase,1,true)?;
        phase.store(3,Ordering::SeqCst);
        thread::sleep(PERIOD);
        window(&phase,4,false)?;
        phase.store(5,Ordering::SeqCst);
        thread::sleep(PERIOD);
        phase.store(7,Ordering::SeqCst);
        Ok(())
    })();
    stop.store(true,Ordering::SeqCst);
    sampler.thread().unpark();
    sampler.join().map_err(|_|"Measurement thread failed")??;
    result?;
    Ok(path)
}
