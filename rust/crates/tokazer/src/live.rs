use crate::report::{Stats, View};
use ccusage_adapter_common::roots::{self, RootsEnv};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

pub(crate) struct Activity {
    pub(crate) time: String,
    pub(crate) model: String,
    pub(crate) stats: Stats,
}
pub(crate) struct Live {
    _watcher: RecommendedWatcher,
    changed: Arc<AtomicBool>,
    failed: Arc<AtomicBool>,
    due: Option<Instant>,
    previous: Option<BTreeMap<String, Stats>>,
    pub(crate) history: VecDeque<Activity>,
    pub(crate) total: Stats,
    pub(crate) note: String,
}

impl Live {
    pub(crate) fn start(ctx: eframe::egui::Context) -> Result<Self, String> {
        let changed = Arc::new(AtomicBool::new(false));
        let failed = Arc::new(AtomicBool::new(false));
        let notify = changed.clone();
        let error = failed.clone();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
                Ok(ev)
                    if !matches!(ev.kind, EventKind::Access(_))
                        && ev.paths.iter().any(|p| {
                            matches!(
                                p.extension().and_then(|v| v.to_str()),
                                Some("jsonl" | "zst")
                            )
                        }) =>
                {
                    if !notify.swap(true, Ordering::Relaxed) {
                        ctx.request_repaint();
                    }
                }
                Err(_) => {
                    error.store(true, Ordering::Relaxed);
                    ctx.request_repaint();
                }
                _ => {}
            })
            .map_err(|_| "Windows file notifications are unavailable.")?;
        let homes = roots::resolve(RootsEnv::List("CODEX_HOME"), || {
            ccusage_cli::home::home_dir()
                .map(|p| p.join(".codex"))
                .into_iter()
                .collect()
        });
        let mut count = 0;
        for home in homes {
            for name in ["sessions", "archived_sessions"] {
                let path = home.join(name);
                if path.is_dir() {
                    watcher
                        .watch(&path, RecursiveMode::Recursive)
                        .map_err(|_| "Cannot watch the Codex sessions folder.")?;
                    count += 1;
                }
            }
        }
        if count == 0 {
            return Err("No Codex session folders found. Check CODEX_HOME.".into());
        }
        Ok(Self {
            _watcher: watcher,
            changed,
            failed,
            due: None,
            previous: None,
            history: VecDeque::new(),
            total: Stats::default(),
            note: "Establishing baseline…".into(),
        })
    }
    pub(crate) fn poll(&mut self, ctx: &eframe::egui::Context, busy: bool) -> Result<bool, String> {
        if self.failed.load(Ordering::Relaxed) {
            return Err("File monitoring stopped. Check permissions and try again.".into());
        }
        if self.changed.swap(false, Ordering::Relaxed) && self.due.is_none() {
            self.due = Some(Instant::now() + Duration::from_millis(750))
        }
        if let Some(at) = self.due.filter(|_| !busy) {
            if Instant::now() >= at {
                self.due = None;
                return Ok(true);
            }
            ctx.request_repaint_after(at.saturating_duration_since(Instant::now()));
        }
        Ok(false)
    }
    pub(crate) fn accept(&mut self, v: &View) {
        let Some(old) = self.previous.replace(v.models.clone()) else {
            self.note = "Listening for new Codex usage".into();
            return;
        };
        if old.iter().any(|(k, s)| {
            v.models
                .get(k)
                .is_none_or(|current| current.delta(*s).is_none())
        }) {
            self.note = "Source changed · baseline reset".into();
            return;
        }
        for (name, stats) in &v.models {
            if let Some(delta) = stats
                .delta(old.get(name).copied().unwrap_or_default())
                .filter(|d| d.total > 0)
            {
                self.total.add(delta);
                self.history.push_front(Activity {
                    model: name.clone(),
                    time: jiff::ZonedDateTime::now().strftime("%H:%M:%S").to_string(),
                    stats: delta,
                });
                self.history.truncate(18);
                self.note = "Listening for new Codex usage".into();
            }
        }
    }
}
