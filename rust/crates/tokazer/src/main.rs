#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod live;
mod providers;
mod report;
mod screens;
mod ui;
mod update;
use ccusage_cli::AGENTS;
use eframe::egui::{self, Context};
use report::{Query, Report, View};
use std::time::Instant;
use std::{sync::mpsc, thread};

enum ExportNotice {
    Saved {
        format: &'static str,
        until: Instant,
    },
    Failed,
}

impl ExportNotice {
    fn new(format: &'static str, result: std::io::Result<()>, now: Instant) -> Self {
        match result {
            Ok(()) => Self::Saved {
                format,
                until: now + std::time::Duration::from_secs(3),
            },
            Err(_) => Self::Failed,
        }
    }
}

const ICON: &[u8] = include_bytes!("../icon.rgba");
const PAGES: [&str; 6] = [
    "Overview",
    "Sessions",
    "Sources",
    "Live Monitoring",
    "Model pricing",
    "Settings",
];
const MODELS: &str = include_str!(concat!(env!("OUT_DIR"), "/models.txt"));

fn main() -> eframe::Result<()> {
    report::snapshots();
    let viewport = egui::ViewportBuilder::default()
        .with_title("Tokazer")
        .with_inner_size([1160., 622.])
        .with_min_inner_size([780., 540.])
        .with_icon(egui::IconData {
            rgba: ICON.to_vec(),
            width: 64,
            height: 64,
        });
    let options = eframe::NativeOptions {
        viewport,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Tokazer",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    )
}

struct App {
    page: usize,
    dark: bool,
    icon: egui::TextureHandle,
    entered: Instant,
    query: Query,
    selection: Vec<&'static str>,
    report: Report,
    view: View,
    active: Option<Query>,
    rx: Option<mpsc::Receiver<Result<Report, String>>>,
    pending: Option<Query>,
    status: String,
    export_notice: Option<ExportNotice>,
    updated: String,
    started: bool,
    model: String,
    search: String,
    sort: usize,
    reverse: bool,
    detail: Option<usize>,
    metric: usize,
    bucket: usize,
    chart_index: usize,
    by_source: bool,
    dates: bool,
    preset: Option<i64>,
    source_search: String,
    price_source: &'static str,
    usage:
        std::collections::BTreeMap<&'static str, std::collections::BTreeMap<String, report::Stats>>,
    live_rx: Option<mpsc::Receiver<Result<Report, String>>>,
    live_due: bool,
    live_index: usize,
    live: Option<live::Live>,
    live_query: Query,
    updates: update::Updates,
    price_map: Option<ccusage_core::PricingMap>,
    price_model: String,
    price_fields: [String; 3],
    price_search: String,
    price_message: String,
    draft: Query,
    marks: std::collections::BTreeMap<&'static str, egui::TextureHandle>,
    catalog_cache: Option<screens::PriceList>,
}

fn date_range(days: i64, zone: &str) -> (String, String) {
    let today = jiff::ZonedDateTime::now()
        .with_time_zone(
            zone.parse::<ccusage_cli::ReportTimezone>()
                .map(|z| z.zone().clone())
                .unwrap_or_else(|_| jiff::tz::TimeZone::system()),
        )
        .date();
    let first = today
        .checked_sub(jiff::Span::new().days(days - 1))
        .unwrap_or(today);
    (first.to_string(), today.to_string())
}

impl App {
    fn new(ctx: &Context) -> Self {
        ctx.set_theme(egui::Theme::Light);
        ui::setup(ctx);
        let updates = update::Updates::local();
        let (start, end) = date_range(14, "local");
        Self {
            page: 0,
            dark: false,
            icon: ctx.load_texture(
                "Tokazer",
                egui::ColorImage::from_rgba_unmultiplied([64, 64], ICON),
                Default::default(),
            ),
            entered: Instant::now(),
            query: Query {
                pricing: updates.catalog.as_ref().map(|c| c.map.clone()),
                ids: vec!["codex"],
                start,
                end,
                zone: "local".into(),
                ..Default::default()
            },
            selection: vec!["codex"],
            report: Report::default(),
            view: View::default(),
            active: None,
            rx: None,
            pending: None,
            status: String::new(),
            export_notice: None,
            updated: String::new(),
            started: false,
            model: String::new(),
            search: String::new(),
            sort: 0,
            reverse: true,
            detail: None,
            metric: 0,
            bucket: 0,
            chart_index: usize::MAX,
            by_source: false,
            dates: false,
            preset: Some(14),
            source_search: String::new(),
            price_source: "codex",
            usage: Default::default(),
            live_rx: None,
            live_due: false,
            live_index: usize::MAX,
            live: None,
            live_query: Query::default(),
            updates,
            price_map: None,
            price_model: String::new(),
            price_fields: Default::default(),
            price_search: String::new(),
            price_message: String::new(),
            draft: Query::default(),
            marks: Default::default(),
            catalog_cache: None,
        }
    }
    fn navigate(&mut self, page: usize, ctx: &Context) {
        if self.page == page {
            return;
        }
        self.page = page;
        self.entered = Instant::now();
        self.dates = false;
        self.detail = None;
        self.status.clear();
        self.export_notice = None;
        if page == 4 {
            if self.price_map.is_none() && self.query.pricing.is_none() {
                self.price_map = Some(ccusage_core::PricingMap::load_embedded());
            }
            self.sync_price();
        }
        if page <= 1
            && self.started
            && (self.query.sessions != (page == 1) || self.active.is_none())
        {
            self.refresh(ctx)
        }
    }
    fn stop_live(&mut self) {
        self.live = None;
        self.live_due = false;
        self.live_index = usize::MAX;
        self.live_rx = None;
    }
    fn start_live_job(&mut self, ctx: &Context) {
        self.live_due = true;
        if self.rx.is_none() && self.live_rx.is_none() {
            self.live_due = false;
            self.live_rx = Some(Self::worker(self.live_query.clone(), ctx));
        }
    }
    fn start_live(&mut self, ctx: &Context) {
        self.status.clear();
        self.export_notice = None;
        match live::Live::start(ctx.clone()) {
            Ok(live) => {
                self.live = Some(live);
                self.live_query = Query {
                    zone: self.query.zone.clone(),
                    ids: vec!["codex"],
                    rates: self.query.rates.clone(),
                    pricing: self.query.pricing.clone(),
                    ..Default::default()
                };
                self.start_live_job(ctx)
            }
            Err(msg) => self.status = msg,
        }
    }
    fn refresh(&mut self, ctx: &Context) {
        if let Some(days) = self.preset {
            (self.query.start, self.query.end) = if days == 0 {
                Default::default()
            } else {
                date_range(days, &self.query.zone)
            };
        }
        self.started = true;
        self.query.sessions = self.page == 1;
        if self.query.ids != ["codex"] && self.bucket == 3 {
            self.bucket = 0;
        }
        self.query.collect_hours = !self.query.sessions && self.query.ids == ["codex"];
        self.dates = false;
        self.status.clear();
        self.export_notice = None;
        self.updated.clear();
        self.detail = None;
        self.report = Report::default();
        self.view = View::default();
        self.request(self.query.clone(), ctx)
    }
    fn request(&mut self, q: Query, ctx: &Context) {
        if self.rx.is_some() || self.live_rx.is_some() {
            self.pending = Some(q);
            return;
        }
        self.pending = None;
        self.active = Some(q.clone());
        self.rx = Some(Self::worker(q, ctx));
    }
    fn worker(q: Query, ctx: &Context) -> mpsc::Receiver<Result<Report, String>> {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let result = q.load();
            let _ = tx.send(result);
            ctx.request_repaint();
        });
        rx
    }
    fn poll(&mut self, ctx: &Context) {
        if let Some(rx) = &self.rx {
            let result = match rx.try_recv() {
                Ok(v) => Some(v),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err("Report worker stopped.".into())),
                _ => None,
            };
            if let Some(result) = result {
                self.rx = None;
                if let Some(next) = self.pending.take() {
                    self.request(next, ctx)
                } else if self.active.is_some() {
                    match result {
                        Ok(r) => {
                            self.updated =
                                jiff::ZonedDateTime::now().strftime("%H:%M:%S").to_string();
                            self.usage.clear();
                            self.catalog_cache = None;
                            for row in &r.rows {
                                let group = self.usage.entry(row.source).or_default();
                                for (name, stats) in &row.models {
                                    group.entry(name.clone()).or_default().add(*stats);
                                }
                            }
                            self.report = r;
                            self.rebuild();
                            if self.page == 4 && self.price_model.is_empty() {
                                self.sync_price();
                            }
                        }
                        Err(msg) => {
                            self.active = None;
                            self.status = msg;
                        }
                    }
                }
            }
        }
        if let Some(rx) = &self.live_rx {
            let result = match rx.try_recv() {
                Ok(r) => Some(r),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Monitoring worker stopped.".into()))
                }
                _ => None,
            };
            if let Some(r) = result {
                self.live_rx = None;
                match r {
                    Ok(r) if !r.coverage.values().any(|s| s.starts_with("Partial")) => {
                        if let Some(l) = self.live.as_mut() {
                            self.live_index = usize::MAX;
                            l.accept(&r.view("", "", 0, false));
                        }
                    }
                    other => {
                        self.stop_live();
                        self.status = other.err().unwrap_or_else(|| {
                            "Monitoring stopped because the source is incomplete.".into()
                        });
                    }
                }
            }
        }
        if self.live_rx.is_none() && self.rx.is_none() {
            if let Some(q) = self.pending.take() {
                self.request(q, ctx)
            } else if self.live_due {
                self.start_live_job(ctx)
            }
        }
        if let Some(l) = self.live.as_mut() {
            match l.poll(ctx, self.live_rx.is_some() || self.rx.is_some()) {
                Ok(true) => self.start_live_job(ctx),
                Err(e) => {
                    self.stop_live();
                    self.status = e;
                }
                _ => {}
            }
        }
    }
    fn rebuild(&mut self) {
        self.detail = None;
        self.chart_index = usize::MAX;
        self.view = self
            .report
            .view(&self.model, &self.search, self.bucket, self.query.sessions);
        self.sort_rows();
    }
    fn sort_rows(&mut self) {
        self.view.records.sort_by(|a, b| {
            let order = match self.sort {
                1 => a.stats.total.cmp(&b.stats.total),
                2 => a.stats.usd.total_cmp(&b.stats.usd),
                3 => a.model.cmp(&b.model),
                _ => a
                    .last_activity
                    .cmp(&b.last_activity)
                    .then(a.period_or_session.cmp(&b.period_or_session)),
            };
            if self.reverse { order.reverse() } else { order }
        });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if ctx.style().spacing.interact_size.y != 34. {
            ui::theme(ctx, self.dark);
        }
        if self.updates.poll() {
            self.query.pricing = self.updates.catalog.as_ref().map(|c| c.map.clone());
            self.price_map = None;
            self.invalidate_prices();
            if self.started && self.page <= 1 {
                self.refresh(ctx);
            }
        }
        self.poll(ctx);
        self.draw(ctx);
    }
}
