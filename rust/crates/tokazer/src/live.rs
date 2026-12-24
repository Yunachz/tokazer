#[cfg(test)]
mod tests;
use crate::report::{Report, Stats};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(crate) struct Activity {
    pub(crate) time: String,
    pub(crate) model: String,
    pub(crate) stats: Stats,
}

struct Target {
    id: &'static str,
    root: PathBuf,
    file: Option<PathBuf>,
}

impl Target {
    fn matches(&self, path: &Path) -> bool {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        let base = name
            .strip_suffix("-wal")
            .or_else(|| name.strip_suffix("-journal"))
            .unwrap_or(name);
        if let Some(file) = &self.file {
            return path == file || (base != name && path.with_file_name(base) == *file);
        }
        if !path.starts_with(&self.root) {
            return false;
        }
        match self.id {
            "antigravity" => base.ends_with(".db"),
            "opencode" => base.ends_with(".db") || name.ends_with(".json"),
            "amp" => name.ends_with(".json"),
            "cline" => name == "ui_messages.json" || name.ends_with(".messages.json"),
            "codebuff" => name == "chat-messages.json",
            "grok" => name == "updates.jsonl",
            "kimi" => name == "wire.jsonl",
            "droid" => name.ends_with(".settings.json") || name.ends_with(".jsonl"),
            "gemini" => name.ends_with(".json") || name.ends_with(".jsonl"),
            "dsh" => name.ends_with(".jsonl") || name.ends_with(".jsonl.zstd"),
            "codex" => name.ends_with(".jsonl") || name.ends_with(".jsonl.zst"),
            "openclaw" => {
                base == "openclaw-agent.sqlite"
                    || name.ends_with(".jsonl")
                    || name.contains(".jsonl.deleted.")
                    || name.contains(".jsonl.reset.")
            }
            _ => name.ends_with(".jsonl"),
        }
    }
}

#[derive(Default)]
struct Changes {
    ids: BTreeSet<&'static str>,
    failed: bool,
    first: Option<Instant>,
    last: Option<Instant>,
}

#[derive(Default)]
struct Baseline {
    ready: BTreeSet<&'static str>,
    partial: BTreeSet<&'static str>,
    seen: BTreeMap<(&'static str, String, String), Stats>,
}

impl Baseline {
    fn update(&mut self, r: &Report, model: &str) -> BTreeMap<(&'static str, String), Stats> {
        let mut changes = BTreeMap::<_, Stats>::new();
        for (&id, status) in &r.coverage {
            if status.starts_with("Partial") {
                self.partial.insert(id);
            } else {
                self.partial.remove(id);
            }
        }
        // A mirror can move between providers while its peer is unreadable.
        if r.coverage.contains_key("claude")
            && r.coverage.contains_key("opencode")
            && (self.partial.contains("claude") || self.partial.contains("opencode"))
        {
            self.partial.extend(["claude", "opencode"]);
        }
        for row in &r.rows {
            if self.partial.contains(row.source) {
                continue;
            }
            for (name, &stats) in &row.models {
                if !model.is_empty() && name != model {
                    continue;
                }
                let key = (row.source, row.key.clone(), name.clone());
                let old = self.seen.get(&key).copied();
                // Retain high-water marks across deletion, truncation and replay.
                let Some(delta) = stats.delta(old.unwrap_or_default()) else {
                    continue;
                };
                self.seen.insert(key, stats);
                if !self.ready.contains(row.source) || delta.total == 0 {
                    continue;
                }
                // An unfamiliar cumulative counter has no trustworthy event time.
                if old.is_none() && row.key.starts_with("session:") {
                    continue;
                }
                changes
                    .entry((row.source, name.clone()))
                    .or_default()
                    .add(delta);
            }
        }
        for &id in r.coverage.keys() {
            if !self.partial.contains(id) {
                self.ready.insert(id);
            }
        }
        changes
    }
}

pub(crate) struct Live {
    _watcher: RecommendedWatcher,
    changes: Arc<Mutex<Changes>>,
    ids: Vec<&'static str>,
    unavailable: Vec<&'static str>,
    baseline: Baseline,
    pub(crate) history: VecDeque<Activity>,
    pub(crate) total: Stats,
    pub(crate) note: String,
}

impl Live {
    pub(crate) fn start(ctx: eframe::egui::Context, ids: &[&'static str]) -> Result<Self, String> {
        let mut targets = Vec::new();
        let mut roots = BTreeMap::new();
        for &id in ids {
            for path in ccusage_adapter_all::watch_paths(id).unwrap_or_default() {
                let file =
                    (path.is_file() || matches!(id, "kilo" | "zcode")).then_some(path.clone());
                let root = if file.is_some() {
                    let Some(p) = path.parent() else { continue };
                    p.to_path_buf()
                } else {
                    path
                };
                if !root.is_dir() {
                    continue;
                }
                let recursive = roots.entry(root.clone()).or_insert(false);
                *recursive |= file.is_none();
                targets.push(Target { id, root, file });
            }
        }
        let changes = Arc::new(Mutex::new(Changes::default()));
        let pending = changes.clone();
        let locations = targets
            .iter()
            .map(|t| (t.id, t.root.clone()))
            .collect::<Vec<_>>();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let mut state = pending.lock().unwrap_or_else(|e| e.into_inner());
                let wake = state.ids.is_empty();
                match event {
                    Ok(ev) if !matches!(ev.kind, EventKind::Access(_)) => {
                        let mut matched = false;
                        for target in &targets {
                            if ev.need_rescan() || ev.paths.iter().any(|p| target.matches(p)) {
                                state.ids.insert(target.id);
                                matched = true;
                            }
                        }
                        if !matched {
                            return;
                        }
                        let now = Instant::now();
                        state.first.get_or_insert(now);
                        state.last = Some(now);
                    }
                    Err(_) => state.failed = true,
                    _ => return,
                }
                if wake || state.failed {
                    ctx.request_repaint();
                }
            })
            .map_err(|_| "Windows notifications unavailable.")?;
        let mut watched = BTreeSet::new();
        for (path, recursive) in roots {
            if watcher
                .watch(
                    &path,
                    if recursive {
                        RecursiveMode::Recursive
                    } else {
                        RecursiveMode::NonRecursive
                    },
                )
                .is_ok()
            {
                watched.insert(path);
            }
        }
        if watched.is_empty() {
            return Err("No accessible log folders. Check Sources and restart monitoring.".into());
        }
        let unavailable = ids
            .iter()
            .copied()
            .filter(|id| {
                !locations
                    .iter()
                    .any(|(source, path)| source == id && watched.contains(path))
            })
            .collect();
        Ok(Self {
            _watcher: watcher,
            changes,
            ids: ids.to_vec(),
            unavailable,
            baseline: Baseline::default(),
            history: VecDeque::new(),
            total: Stats::default(),
            note: "Establishing baseline…".into(),
        })
    }
    pub(crate) fn poll(&mut self, ctx: &eframe::egui::Context, busy: bool) -> Result<bool, String> {
        let state = self.changes.lock().map_err(|_| "Monitoring stopped.")?;
        if state.failed {
            return Err("File monitoring stopped. Check permissions and try again.".into());
        }
        if let Some(last) = state.last.filter(|_| !busy) {
            // Continuous writes must not postpone a refresh indefinitely.
            let remaining = Duration::from_millis(750)
                .saturating_sub(last.elapsed())
                .min(Duration::from_secs(3).saturating_sub(state.first.unwrap_or(last).elapsed()));
            if remaining.is_zero() {
                return Ok(true);
            }
            ctx.request_repaint_after(remaining);
        }
        Ok(false)
    }
    pub(crate) fn dirty_sources(&self) -> Vec<&'static str> {
        let mut state = self.changes.lock().unwrap_or_else(|e| e.into_inner());
        state.last = None;
        state.first = None;
        let dirty = std::mem::take(&mut state.ids);
        // These adapters must resolve mirror claims in the same query.
        let linked = dirty.contains("claude") || dirty.contains("opencode");
        self.ids
            .iter()
            .copied()
            .filter(|id| dirty.contains(id) || linked && matches!(*id, "claude" | "opencode"))
            .collect()
    }
    pub(crate) fn accept(&mut self, r: &Report, model: &str) {
        for ((id, name), delta) in self.baseline.update(r, model) {
            self.total.add(delta);
            self.history.push_front(Activity {
                model: format!("{id} · {name}"),
                time: jiff::ZonedDateTime::now().strftime("%H:%M:%S").to_string(),
                stats: delta,
            });
            self.history.truncate(18);
        }
        self.note = format!("Listening · {} selected", self.ids.len());
        if !self.unavailable.is_empty() {
            self.note
                .push_str(&format!(" · Unavailable: {}", self.unavailable.join(", ")));
        }
        if !self.baseline.partial.is_empty() {
            self.note.push_str(&format!(
                " · Partial: {}",
                self.baseline
                    .partial
                    .iter()
                    .copied()
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
}
