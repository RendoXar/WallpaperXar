//! Playback lives independently of the visible window and its repaint timer.
use crate::{
    settings::Assignment,
    wallpaper::{self, Monitor},
};
use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Playback {
    pub current: Option<PathBuf>,
    attempted: Option<PathBuf>,
    due: Option<Instant>,
    pub error: Option<String>,
    pub empty: bool,
}
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub monitors: Vec<Monitor>,
    pub playback: HashMap<String, Playback>,
    pub running: bool,
    pub monitor_error: Option<String>,
}
pub enum Command {
    Configure(BTreeMap<String, Assignment>),
    Run(bool),
    Next(String),
    Refresh,
    Quit,
}
pub struct Slideshow {
    tx: mpsc::Sender<Command>,
    view: Arc<Mutex<Snapshot>>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Slideshow {
    pub fn new(
        assignments: BTreeMap<String, Assignment>,
        running: bool,
        notify: impl Fn() + Send + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let initial = Snapshot {
            running,
            ..Default::default()
        };
        let view = Arc::new(Mutex::new(initial.clone()));
        let target = Arc::clone(&view);
        let thread = thread::spawn(move || worker(rx, target, assignments, initial, notify));
        Self {
            tx,
            view,
            thread: Some(thread),
        }
    }
    pub fn sender(&self) -> mpsc::Sender<Command> {
        self.tx.clone()
    }
    pub fn send(&self, c: Command) {
        let _ = self.tx.send(c);
    }
    pub fn snapshot(&self) -> Snapshot {
        self.view.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
impl Drop for Slideshow {
    fn drop(&mut self) {
        self.send(Command::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
fn configure(
    state: &mut Snapshot,
    old: &mut BTreeMap<String, Assignment>,
    new: BTreeMap<String, Assignment>,
) {
    state.playback.retain(|id, p| {
        let Some(next) = new.get(id) else {
            return false;
        };
        if old.get(id).is_none_or(|a| a.folder != next.folder) {
            *p = Playback::default();
        } else if old.get(id).is_some_and(|a| {
            a.seconds != next.seconds
                || a.shuffle != next.shuffle
                || a.enabled != next.enabled
                || a.manual != next.manual
        }) {
            p.due = None;
        }
        true
    });
    *old = new;
}
fn advance(state: &mut Snapshot, assignments: &BTreeMap<String, Assignment>, id: &str) {
    if !state.monitors.iter().any(|m| m.id == id) {
        return;
    }
    let Some(a) = assignments.get(id) else { return };
    if !a.enabled {
        return;
    }
    let Some(folder) = &a.folder else { return };
    let p = state.playback.entry(id.to_owned()).or_default();
    let result = wallpaper::next_in_folder(
        folder,
        p.attempted.as_deref().or(p.current.as_deref()),
        a.shuffle,
    )
    .and_then(|next| {
        let Some(next) = next else { return Ok(None) };
        // Advance the selection cursor even if Windows rejects a file.
        p.attempted = Some(next.clone());
        wallpaper::set(id, &next)?;
        Ok(Some(next))
    });
    match result {
        Ok(Some(path)) => {
            p.current = Some(path);
            p.error = None;
            p.empty = false;
        }
        Ok(None) => {
            p.current = None;
            p.attempted = None;
            p.error = None;
            p.empty = true;
        }
        Err(e) => {
            p.error = Some(e);
            p.empty = false;
        }
    }
    p.due = (!a.manual).then(|| Instant::now() + Duration::from_secs(u64::from(a.seconds.max(1))));
}
fn automatic_ids(state: &Snapshot, assignments: &BTreeMap<String, Assignment>) -> Vec<String> {
    state
        .monitors
        .iter()
        .filter(|m| {
            assignments
                .get(&m.id)
                .is_some_and(|a| a.enabled && !a.manual && a.folder.is_some())
        })
        .map(|m| m.id.clone())
        .collect()
}
/// Publish only a changed snapshot; never call the UI while holding the state lock.
fn publish(view: &Mutex<Snapshot>, state: &Snapshot, notify: &impl Fn()) {
    let changed = {
        let mut previous = view.lock().unwrap_or_else(|e| e.into_inner());
        if *previous == *state {
            false
        } else {
            *previous = state.clone();
            true
        }
    };
    if changed {
        notify();
    }
}
fn worker(
    rx: mpsc::Receiver<Command>,
    view: Arc<Mutex<Snapshot>>,
    mut assignments: BTreeMap<String, Assignment>,
    mut state: Snapshot,
    notify: impl Fn(),
) {
    let mut refresh = Instant::now();
    let mut manual = Vec::new();
    loop {
        if Instant::now() >= refresh {
            match wallpaper::monitors() {
                Ok(monitors) => {
                    state.monitors = monitors;
                    state
                        .playback
                        .retain(|id, _| state.monitors.iter().any(|m| m.id == *id));
                    state.monitor_error = None;
                }
                Err(e) => state.monitor_error = Some(e),
            }
            refresh = Instant::now() + Duration::from_secs(10);
        }
        let mut due = std::mem::take(&mut manual);
        if state.running {
            for id in automatic_ids(&state, &assignments) {
                if state
                    .playback
                    .get(&id)
                    .and_then(|p| p.due)
                    .is_none_or(|d| d <= Instant::now())
                {
                    due.push(id);
                }
            }
        }
        due.sort();
        due.dedup();
        for id in due {
            advance(&mut state, &assignments, &id);
        }
        publish(&view, &state, &notify);
        let mut wake = refresh;
        if state.running {
            for id in automatic_ids(&state, &assignments) {
                wake = wake.min(
                    state
                        .playback
                        .get(&id)
                        .and_then(|p| p.due)
                        .unwrap_or_else(Instant::now),
                );
            }
        }
        match rx.recv_timeout(wake.saturating_duration_since(Instant::now())) {
            Ok(first) => {
                // Drain pending edits before the next timer tick.
                for command in std::iter::once(first).chain(rx.try_iter()) {
                    match command {
                        Command::Quit => return,
                        Command::Configure(new) => configure(&mut state, &mut assignments, new),
                        Command::Run(running) => {
                            if running && !state.running {
                                for p in state.playback.values_mut() {
                                    p.due = None;
                                }
                            }
                            state.running = running;
                            if !running {
                                manual.clear();
                            }
                        }
                        Command::Next(id) => manual.push(id),
                        Command::Refresh => refresh = Instant::now(),
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => (),
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unchanged_snapshot_does_not_wake_ui() {
        use std::cell::Cell;
        let view = Mutex::new(Snapshot::default());
        let count = Cell::new(0);
        let notify = || {
            assert!(view.try_lock().is_ok());
            count.set(count.get() + 1);
        };
        let mut state = Snapshot::default();
        publish(&view, &state, &notify);
        assert_eq!(count.get(), 0);
        state.running = true;
        publish(&view, &state, &notify);
        publish(&view, &state, &notify);
        assert_eq!(count.get(), 1);
        state.monitors.push(Monitor {
            id: "a".into(),
            width: 1920,
            height: 1080,
            x: 0,
            y: 0,
        });
        publish(&view, &state, &notify);
        assert_eq!(count.get(), 2);
        state.playback.insert(
            "a".into(),
            Playback {
                current: Some(PathBuf::from("a.png")),
                ..Default::default()
            },
        );
        publish(&view, &state, &notify);
        assert_eq!(count.get(), 3);
        state.running = false;
        publish(&view, &state, &notify);
        assert_eq!(count.get(), 4);
        assert!(*view.lock().unwrap() == state);
    }
    #[test]
    fn manual_displays_are_never_scheduled_automatically() {
        let monitor = |id: &str| Monitor {
            id: id.to_owned(),
            width: 1920,
            height: 1080,
            x: 0,
            y: 0,
        };
        let state = Snapshot {
            monitors: vec![monitor("a"), monitor("b"), monitor("c")],
            ..Default::default()
        };
        let folder = Some(PathBuf::from("wallpapers"));
        let mut assignments = BTreeMap::from([
            (
                "a".into(),
                Assignment {
                    folder: folder.clone(),
                    manual: true,
                    ..Default::default()
                },
            ),
            (
                "b".into(),
                Assignment {
                    folder: folder.clone(),
                    ..Default::default()
                },
            ),
            (
                "c".into(),
                Assignment {
                    folder,
                    enabled: false,
                    ..Default::default()
                },
            ),
        ]);
        assert_eq!(automatic_ids(&state, &assignments), vec!["b".to_owned()]);
        assignments.get_mut("a").unwrap().manual = false;
        assert_eq!(
            automatic_ids(&state, &assignments),
            vec!["a".to_owned(), "b".to_owned()]
        );
    }
    #[test]
    fn changing_one_display_preserves_the_other_timer() {
        let mut assignments = BTreeMap::from([
            ("a".to_owned(), Assignment::default()),
            ("b".to_owned(), Assignment::default()),
        ]);
        let due = Instant::now() + Duration::from_secs(60);
        let mut state = Snapshot {
            playback: HashMap::from([
                (
                    "a".into(),
                    Playback {
                        due: Some(due),
                        ..Default::default()
                    },
                ),
                (
                    "b".into(),
                    Playback {
                        due: Some(due),
                        ..Default::default()
                    },
                ),
            ]),
            ..Default::default()
        };
        let mut new = assignments.clone();
        new.get_mut("a").unwrap().seconds = 2;
        configure(&mut state, &mut assignments, new);
        assert!(state.playback["a"].due.is_none());
        assert_eq!(state.playback["b"].due, Some(due));
        state.playback.get_mut("a").unwrap().due = Some(due);
        let mut new = assignments.clone();
        new.get_mut("a").unwrap().unit = Some(crate::settings::TimeUnit::Seconds);
        configure(&mut state, &mut assignments, new);
        assert_eq!(state.playback["a"].due, Some(due));
        let mut new = assignments.clone();
        new.get_mut("a").unwrap().manual = true;
        configure(&mut state, &mut assignments, new);
        assert!(state.playback["a"].due.is_none());
        assert_eq!(state.playback["b"].due, Some(due));
    }
}
