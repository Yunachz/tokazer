use crate::{
    AGENTS, App,
    report::{self, Report, View},
    ui::*,
};
use eframe::egui::*;
use std::collections::BTreeSet;

pub(super) struct PriceList {
    source: &'static str,
    search: String,
    names: std::sync::Arc<Vec<String>>,
    shared: bool,
}

// Family suggestions are for browsing rates, never a restriction on report models.
fn related(source: &str, name: &str) -> Option<bool> {
    let id = name.rsplit('/').next().unwrap_or(name);
    Some(match source {
        "codex" => ["gpt-", "chatgpt-", "codex", "o1", "o3", "o4"]
            .iter()
            .any(|p| id.starts_with(p)),
        "claude" => id.starts_with("claude"),
        "gemini" => id.starts_with("gemini"),
        "antigravity" => {
            id.starts_with("gemini") || id.starts_with("claude") || id.starts_with("gpt-")
        }
        "kimi" => id.starts_with("kimi") || id.starts_with("moonshot"),
        "qwen" => id.starts_with("qwen"),
        "grok" => id.starts_with("grok"),
        "zcode" => id.starts_with("glm"),
        "dsh" => id.starts_with("deepseek"),
        _ => return None,
    })
}

impl App {
    pub(crate) fn toolbar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if action(
                ui,
                if self.rx.is_some() || self.pending.is_some() {
                    "Loading…"
                } else {
                    "Refresh"
                },
            )
            .clicked()
            {
                self.refresh(&ctx)
            }
            ui.add_enabled_ui(
                !self.view.records.is_empty() && self.rx.is_none() && self.pending.is_none(),
                |ui| {
                    ui.menu_button("Export", |ui| {
                        for ext in ["JSON", "CSV"] {
                            if ui.button(ext).clicked() {
                                ui.close_menu();
                                let extension = ext.to_lowercase();
                                if let Some(file) = rfd::FileDialog::new()
                                    .set_file_name(format!("Tokazer.{extension}"))
                                    .add_filter(ext, &[extension.as_str()])
                                    .save_file()
                                {
                                    let result = report::export(
                                        &file,
                                        ext == "JSON",
                                        &self.query,
                                        &self.report,
                                        &self.view,
                                    );
                                    self.export_notice = Some(crate::ExportNotice::new(
                                        ext,
                                        result,
                                        std::time::Instant::now(),
                                    ));
                                }
                            }
                        }
                    });
                },
            );
            let presets = [
                (Some(1), "Today"),
                (Some(7), "7 days"),
                (Some(14), "14 days"),
                (Some(30), "30 days"),
                (Some(90), "90 days"),
                (Some(0), "All time"),
                (None, "Custom…"),
            ];
            ComboBox::from_id_salt("dates")
                .width(108.)
                .height(340.)
                .selected_text(
                    presets
                        .iter()
                        .find(|p| p.0 == self.preset)
                        .map_or("Custom", |p| p.1),
                )
                .show_ui(ui, |ui| {
                    for (days, name) in presets {
                        if ui.selectable_label(self.preset == days, name).clicked() {
                            if days.is_none() {
                                self.draft = self.query.clone();
                                self.dates = true;
                            } else {
                                self.preset = days;
                                self.refresh(&ctx);
                            }
                        }
                    }
                });
            let old = self.model.clone();
            ComboBox::from_id_salt("models")
                .width(146.)
                .truncate()
                .selected_text(if self.model.is_empty() {
                    "All models"
                } else {
                    &self.model
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.model, String::new(), "All models");
                    let all = self
                        .report
                        .rows
                        .iter()
                        .flat_map(|r| r.models.keys())
                        .collect::<BTreeSet<_>>();
                    for key in all {
                        ui.selectable_value(&mut self.model, key.clone(), key);
                    }
                });
            if old != self.model {
                self.stop_live();
                self.rebuild()
            }
        });
    }
    pub(crate) fn range_window(&mut self, ctx: &Context) {
        let mut open = true;
        Window::new("Custom date range")
            .collapsible(false)
            .resizable(false)
            .default_width(340.)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                Grid::new("range").show(ui, |ui| {
                    for (label, field) in [
                        ("From", &mut self.draft.start),
                        ("Through", &mut self.draft.end),
                        ("Time zone", &mut self.draft.zone),
                    ] {
                        ui.label(label);
                        ui.add(TextEdit::singleline(field).desired_width(212.));
                        ui.end_row();
                    }
                });
                label(ui, "YYYY-MM-DD   ·   local, UTC or Asia/Jakarta", self.dark);
                if let Err(msg) = self.draft.args() {
                    ui.colored_label(highlight(self.dark, 1), msg);
                } else if action(ui, "Apply").clicked() {
                    self.preset = None;
                    self.query = self.draft.clone();
                    self.refresh(ctx)
                }
            });
        if !open {
            self.dates = false;
        }
    }
    fn scope(&self, ui: &mut Ui) {
        let source = if self.query.ids.len() == 1 {
            self.query.ids[0].to_string()
        } else {
            format!("{} sources", self.query.ids.len())
        };
        let dates = if self.query.start.is_empty() && self.query.end.is_empty() {
            "All time".to_string()
        } else if self.query.start == self.query.end {
            self.query.start.clone()
        } else {
            format!("{} – {}", self.query.start, self.query.end)
        };
        ui.horizontal_wrapped(|ui| {
            label(
                ui,
                format!(
                    "{source}   /   {dates}   ·   {}   {}",
                    self.query.zone,
                    if !self.updated.is_empty() {
                        format!(" ·   Updated {}", self.updated)
                    } else {
                        String::new()
                    }
                ),
                self.dark,
            );
            if self
                .report
                .coverage
                .values()
                .any(|s| s.starts_with("Partial"))
            {
                ui.colored_label(highlight(self.dark, 1), "Partial · see Sources");
            }
        });
    }
    fn empty(&mut self, ui: &mut Ui) -> bool {
        if !self.view.records.is_empty() {
            return false;
        }
        let d = self.dark;
        let ctx = ui.ctx().clone();
        panel(d).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add_space(28.);
            ui.vertical_centered(|ui| {
                ui.image((self.icon.id(), vec2(58., 58.)));
                ui.heading(if self.rx.is_some() || self.pending.is_some() {
                    "Reading selected sources…"
                } else if self.query.ids.is_empty() {
                    "Select a source"
                } else if self.started {
                    "No matching usage"
                } else {
                    "Explore your local usage"
                });
                label(
                    ui,
                    if self.started {
                        "Check the source selection, local logs and date range."
                    } else {
                        "Refresh to read selected sources or choose other sources."
                    },
                    d,
                );
                if self.rx.is_none() && self.pending.is_none() {
                    if !self.query.ids.is_empty() && action(ui, "Load usage").clicked() {
                        self.refresh(&ctx)
                    }
                    if ui.button("Choose sources").clicked() {
                        self.navigate(2, &ctx)
                    }
                }
            });
            ui.add_space(28.);
        });
        true
    }
    pub(crate) fn overview(&mut self, ui: &mut Ui) {
        let d = self.dark;
        self.scope(ui);
        if self.bucket == 3 && !self.report.rows.is_empty() {
            let omitted = self.report.untimed.join(", ");
            if !omitted.is_empty() {
                ui.colored_label(
                    highlight(d, 1),
                    format!("Hourly excludes usage without event times · {omitted}"),
                );
            }
            if self.view.records.is_empty() && ui.button("Show daily usage").clicked() {
                self.bucket = 0;
                self.rebuild();
            }
        }
        if self.empty(ui) {
            return;
        }
        ui.add_space(4.);
        let points = self
            .view
            .trend
            .iter()
            .map(|(k, s)| (k.clone(), *s))
            .collect::<Vec<_>>();
        let trend = points.iter().map(|v| v.1).collect::<Vec<_>>();
        tiles(ui, d, self.view.total, &mut self.metric, &trend);
        ui.add_space(5.);
        panel(d).show(ui, |ui| {
            ui.horizontal(|ui| {
                let previous = self.bucket;
                for (i, n) in [(3, "Hourly"), (0, "Daily"), (1, "Weekly"), (2, "Monthly")] {
                    ui.selectable_value(&mut self.bucket, i, n);
                }
                if previous != self.bucket {
                    self.rebuild();
                    ui.ctx().request_repaint();
                }
            });
            chart(ui, d, &points, self.metric, &mut self.chart_index, false);
            if self.view.total.written > 0 {
                label(
                    ui,
                    format!("Cache write: {}", num(self.view.total.written)),
                    d,
                );
            }
        });
        ui.add_space(5.);
        panel(d).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Usage by").size(18.).strong());
                ui.selectable_value(&mut self.by_source, false, "Model");
                ui.selectable_value(&mut self.by_source, true, "Source");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.link("View sessions  →").clicked() {
                        self.navigate(1, ui.ctx())
                    }
                });
            });
            let mut list = if self.by_source {
                &self.view.sources
            } else {
                &self.view.models
            }
            .iter()
            .collect::<Vec<_>>();
            list.sort_by_key(|(_, s)| std::cmp::Reverse(s.total));
            let narrow = ui.available_width() < 790.;
            let mut heads = vec![
                if self.by_source { "Source" } else { "Model" },
                "Token share",
                "Total tokens",
                "Uncached",
                "Cached",
                "Output",
                "Est. USD",
            ];
            if narrow {
                heads.drain(3..5);
            }
            header_row(ui, &heads, d);
            for (i, (name, stats)) in list.iter().enumerate() {
                let pct = stats.total as f64 / self.view.total.total.max(1) as f64;
                let mut values = vec![
                    name.to_string(),
                    format!("{:.1}%", pct * 100.),
                    num(stats.total),
                    num(stats.input),
                    num(stats.cached),
                    num(stats.output),
                    stats.cost(),
                ];
                if narrow {
                    values.drain(3..5);
                }
                let brand = if self.by_source {
                    AGENTS
                        .iter()
                        .find(|a| a.name == name.as_str())
                        .map(|a| a.name)
                } else {
                    model_brand(name)
                };
                let texture = mark(&mut self.marks, ui.ctx(), brand);
                data_row(ui, &values, d, Some((i, pct as f32, texture)));
            }
        });
        label(
            ui,
            "Offline   ·   API costs are estimates. N/A indicates missing pricing. Only periods with reported usage are shown.",
            d,
        );
    }
    pub(crate) fn sessions(&mut self, ui: &mut Ui) {
        let d = self.dark;
        self.scope(ui);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    TextEdit::singleline(&mut self.search)
                        .hint_text("Search sessions or models")
                        .desired_width(200.),
                )
                .changed()
            {
                self.rebuild()
            }
            let mut changed = false;
            for (i, n) in ["Activity", "Tokens", "Cost", "Model"].iter().enumerate() {
                let title = if self.sort == i {
                    format!("{n} {}", if self.reverse { "↓" } else { "↑" })
                } else {
                    n.to_string()
                };
                if ui.selectable_label(self.sort == i, title).clicked() {
                    if self.sort == i {
                        self.reverse = !self.reverse
                    } else {
                        self.sort = i
                    }
                    changed = true;
                }
            }
            if changed {
                self.detail = None;
                self.sort_rows()
            }
            label(ui, format!("{} sessions", self.view.records.len()), d);
        });
        if self.empty(ui) {
            return;
        }
        let narrow = ui.available_width() < 860.;
        panel(d).show(ui, |ui| {
            let mut heads = vec![
                "Session", "Source", "Model", "Tokens", "Cached", "Output", "Est. USD",
            ];
            if narrow {
                heads.drain(4..6);
            }
            header_row(ui, &heads, d);
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, 35., self.view.records.len(), |ui, range| {
                    for i in range {
                        let row = &self.view.records[i];
                        let v = row.stats;
                        let mut values = vec![
                            row.period_or_session.clone(),
                            row.source.into(),
                            row.model.clone(),
                            num(v.total),
                            num(v.cached),
                            num(v.output),
                            v.cost(),
                        ];
                        if narrow {
                            values.drain(4..6);
                        }
                        if data_row(ui, &values, d, None) {
                            self.detail = Some(i);
                        }
                    }
                });
        });
        if let Some(row) = self.detail.and_then(|i| self.view.records.get(i)) {
            let modal = Modal::new(Id::new("session-details"))
                .frame(panel(d))
                .backdrop_color(Color32::from_black_alpha(90))
                .show(ui.ctx(), |ui| {
                    ui.set_width(450.);
                    ui.spacing_mut().item_spacing.y = 5.;
                    ui.spacing_mut().interact_size.y = 27.;
                    let mut close = false;
                    ui.horizontal(|ui| {
                        ui.heading("Session details");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            close = ui.button("Close").clicked();
                        });
                    });
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.), Sense::hover());
                        let id = mark(&mut self.marks, ui.ctx(), model_brand(&row.model));
                        paint_mark(ui.painter(), id, rect.center(), 22., d);
                        ui.add(
                            Label::new(
                                RichText::new(format!("{}   /   {}", row.source, row.model))
                                    .strong(),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&row.model);
                    });
                    ui.add_space(4.);
                    Frame::new()
                        .fill(tint(d))
                        .corner_radius(10)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.columns(2, |cols| {
                                for (col, i) in cols.iter_mut().zip([0, 4]) {
                                    label(col, METRICS[i], d);
                                    col.label(RichText::new(stat(row.stats, i)).strong().size(21.));
                                }
                            });
                        });
                    ui.add_space(5.);
                    let time = row.last_activity.as_deref().unwrap_or("N/A");
                    let time = time
                        .parse::<jiff::Timestamp>()
                        .map(|t| t.strftime("%Y-%m-%d   %H:%M:%S UTC").to_string())
                        .unwrap_or_else(|_| time.to_owned());
                    for (key, value) in [
                        ("Uncached input", num(row.stats.input)),
                        ("Cached input", num(row.stats.cached)),
                        ("Cache writes", num(row.stats.written)),
                        ("Output", num(row.stats.output)),
                        (
                            "Reasoning within output",
                            row.reasoning.map(num).unwrap_or("N/A".into()),
                        ),
                        ("Last activity", time),
                    ] {
                        ui.horizontal(|ui| {
                            label(ui, key, d);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(value);
                            });
                        });
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        label(ui, "Session ID", d);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Copy ID").clicked() {
                                ui.ctx().copy_text(row.period_or_session.clone());
                            }
                        });
                    });
                    ui.add(
                        Label::new(RichText::new(&row.period_or_session).size(13.))
                            .truncate()
                            .selectable(true),
                    )
                    .on_hover_text(&row.period_or_session);
                    close
                });
            if modal.inner
                || modal.should_close()
                || modal.backdrop_response.secondary_clicked()
                || modal.backdrop_response.middle_clicked()
            {
                self.detail = None;
            }
        }
    }
    pub(crate) fn apply_sources(&mut self, ctx: &Context) {
        if self.selection != self.query.ids {
            self.stop_live();
            self.model.clear();
            self.usage.clear();
            self.catalog_cache = None;
            self.query.ids = self.selection.clone();
            self.price_source = self.query.ids.first().copied().unwrap_or("");
            self.price_search.clear();
        }
        self.search.clear();
        self.page = 0;
        self.refresh(ctx);
    }

    pub(crate) fn sources(&mut self, ui: &mut Ui) {
        let d = self.dark;
        ui.horizontal_wrapped(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.source_search)
                    .margin(vec2(8., 7.))
                    .desired_width(180.)
                    .hint_text("Find a source"),
            );
            if ui.button("Select all").clicked() {
                self.selection = AGENTS.iter().map(|a| a.name).collect();
            }
            if ui.button("Clear").clicked() {
                self.selection.clear();
            }
            label(
                ui,
                format!("{} of {} selected", self.selection.len(), AGENTS.len()),
                d,
            );
            if action(ui, "Apply & refresh").clicked() {
                self.apply_sources(ui.ctx());
            }
        });
        label(
            ui,
            if self.query.ids != self.selection && self.live.is_some() {
                "Applying a new source selection stops live monitoring."
            } else {
                "Only selected sources are read when you apply changes."
            },
            d,
        );
        let needle = self.source_search.trim().to_lowercase();
        let mut agents = AGENTS
            .iter()
            .filter(|a| a.label.to_lowercase().contains(&needle) || a.name.contains(&needle))
            .collect::<Vec<_>>();
        agents.sort_by_key(|a| (!self.query.ids.contains(&a.name), a.label));
        if agents.is_empty() {
            ui.label("No matching sources.");
        }
        let columns = if ui.available_width() >= 790. {
            3
        } else if ui.available_width() >= 510. {
            2
        } else {
            1
        };
        for pair in agents.chunks(columns) {
            ui.columns(columns, |cols| {
                for (col, a) in cols.iter_mut().zip(pair) {
                    let on = self.selection.contains(&a.name);
                    let (r, response) =
                        col.allocate_exact_size(vec2(col.available_width(), 54.), Sense::click());
                    response.widget_info(|| {
                        WidgetInfo::selected(WidgetType::Checkbox, true, on, a.label)
                    });
                    let p = col.painter();
                    let accent = highlight(d, 0);
                    p.rect(
                        r,
                        12,
                        if on { tint(d) } else { card(d) },
                        Stroke::new(
                            if response.has_focus() { 2_f32 } else { 1_f32 },
                            if response.hovered() || response.has_focus() || on {
                                accent
                            } else {
                                line(d)
                            },
                        ),
                        StrokeKind::Inside,
                    );
                    let texture = mark(&mut self.marks, col.ctx(), Some(a.name));
                    paint_mark(&p, texture, r.left_center() + vec2(27., 0.), 29., d);
                    let x = r.left() + 53.;

                    let state = if on != self.query.ids.contains(&a.name) {
                        if on {
                            "Ready to add"
                        } else {
                            "Ready to remove"
                        }
                    } else {
                        self.report.coverage.get(a.name).copied().unwrap_or(if on {
                            "Selected"
                        } else {
                            ""
                        })
                    };
                    text(
                        p,
                        x,
                        if state.is_empty() {
                            r.center().y
                        } else {
                            r.top() + 16.
                        },
                        a.label,
                        if r.width() < 276. { 14. } else { 15. },
                        ink(d),
                    );
                    text(
                        p,
                        x,
                        r.top() + 37.,
                        state,
                        13.,
                        if on { accent } else { dim(d) },
                    );
                    paint_switch(&p, r.right_center() - vec2(28., 0.), on, d);
                    if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        if on {
                            self.selection.retain(|id| *id != a.name);
                        } else {
                            self.selection.push(a.name);
                            self.selection.sort_by_key(|id| {
                                AGENTS.iter().position(|agent| agent.name == *id)
                            });
                        }
                    }
                }
            });
        }
    }
    pub(crate) fn monitor(&mut self, ui: &mut Ui) {
        let d = self.dark;
        if self.live.is_none() {
            ui.add_space(22.);
            panel(d).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.add_space(18.);
                    ui.image((self.icon.id(), vec2(66., 66.)));
                    ui.heading("Allow live monitoring?");
                    label(ui, format!("Selected sources · {}", self.query.ids.join(", ")), d);
                    ui.add_space(10.);
                    ui.label("Watch new usage across tabs until you stop or close Tokazer.");
                    ui.label("Changing report sources or the model filter stops monitoring.");
                    if !self.model.is_empty() {
                        ui.label(format!("Model · {}", self.model));
                    }
                    if self.query.ids.iter().any(|id| matches!(*id, "droid" | "hermes" | "goose")) {
                        ui.label("Session counters start with the first reading. Only increases are counted.");
                    }
                    ui.add_space(16.);
                    let ready = !self.query.ids.is_empty();
                    if ready {
                        if action(ui, "Allow and start").clicked() {
                            self.start_live(ui.ctx())
                        }
                    } else if ui.button("Choose sources").clicked() {
                        self.navigate(2, ui.ctx())
                    }
                    if ui.button("Not now").clicked() {
                        self.navigate(0, ui.ctx())
                    }
                    ui.add_space(16.);
                });
            });
            return;
        }
        let mut off = false;
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(highlight(d, 2), "●  Live");
            if let Some(l) = &self.live {
                label(ui, &l.note, d);
                if self.live_rx.is_some() {
                    ui.spinner();
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                off = stop_switch(ui, d);
            });
        });
        if off {
            self.stop_live();
            return;
        }
        if let Some(l) = &self.live {
            let trend = l.history.iter().rev().map(|a| a.stats).collect::<Vec<_>>();
            tiles(ui, d, l.total, &mut self.metric, &trend);
            let points = l
                .history
                .iter()
                .rev()
                .map(|a| (a.time.clone(), a.stats))
                .collect::<Vec<_>>();
            panel(d).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                chart(ui, d, &points, self.metric, &mut self.live_index, true);
            });
            panel(d).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new("Recent activity").size(18.).strong());
                header_row(
                    ui,
                    &[
                        "Source / model",
                        "Observed",
                        "Total tokens",
                        "Input",
                        "Cached",
                        "Output",
                        "Est. USD",
                    ],
                    d,
                );
                for a in &l.history {
                    let s = a.stats;
                    data_row(
                        ui,
                        &[
                            a.model.clone(),
                            a.time.clone(),
                            num(s.total),
                            num(s.input),
                            num(s.cached),
                            num(s.output),
                            s.cost(),
                        ],
                        d,
                        None,
                    );
                }
            });
        }
    }
    fn original(&self) -> [Option<f64>; 3] {
        self.query
            .pricing
            .as_deref()
            .or(self.price_map.as_ref())
            .and_then(|m| m.find(&self.price_model))
            .map(|p| [p.input, p.cache_read_rate_at(p.input), p.output].map(|v| Some(v * 1e6)))
            .unwrap_or([None; 3])
    }
    pub(crate) fn pick_price(&mut self, name: String) {
        self.price_model = name;
        self.price_message.clear();

        let current = self
            .query
            .rates
            .get(&self.price_model)
            .copied()
            .unwrap_or_default();
        self.price_fields = std::array::from_fn(|i| {
            current[i]
                .map(|v| {
                    format!("{v:.10}")
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                })
                .unwrap_or_default()
        });
    }
    pub(crate) fn sync_price(&mut self) {
        if self.price_source.is_empty() {
            return;
        }
        let models = self.usage.get(self.price_source);
        if models.is_some_and(|m| m.contains_key(&self.price_model)) {
            return;
        }
        let next = models
            .and_then(|m| m.iter().max_by_key(|(_, v)| v.total))
            .map(|(n, _)| n.clone())
            .unwrap_or_default();
        self.pick_price(next);
    }

    #[cfg(test)]
    pub(crate) fn check_source_lists(&mut self) {
        for agent in AGENTS {
            self.price_source = agent.name;
            let choices = self.model_choices();
            println!(
                "{} {} shared={}",
                agent.name,
                choices.names.len(),
                choices.shared
            );
            assert!(!choices.names.is_empty(), "{}", agent.name);
            assert_eq!(
                choices.names.len(),
                choices
                    .names
                    .iter()
                    .map(|s| s.to_lowercase())
                    .collect::<BTreeSet<_>>()
                    .len()
            );
        }
    }

    fn model_choices(&self) -> PriceList {
        let source = self.price_source;
        let needle = self.price_search.trim().to_lowercase();
        let catalog = self.updates.catalog.as_ref();
        let groups = match catalog {
            Some(c) => &c.source_models,
            None => crate::update::bundled_sources(),
        };
        let provider = groups.get(source).filter(|ids| !ids.is_empty());
        let multi = !source.is_empty() && provider.is_none() && related(source, "").is_none();
        let families = self
            .usage
            .get(source)
            .into_iter()
            .flat_map(|m| m.keys())
            .filter_map(|id| model_brand(id))
            .collect::<BTreeSet<_>>();
        let shared = multi && families.is_empty();
        let mut seen = BTreeSet::new();
        let mut names = Vec::new();
        let mut add = |id: &str, observed: bool| {
            let key = id.to_lowercase();
            if !key.contains(&needle) {
                return;
            }
            if !observed && !source.is_empty() {
                let matches = provider.map_or_else(
                    || {
                        related(source, &key).unwrap_or_else(|| {
                            shared || model_brand(&key).is_some_and(|f| families.contains(f))
                        })
                    },
                    |ids| ids.contains(&key),
                );
                if !matches {
                    return;
                }
            }
            if seen.insert(key) {
                names.push(id.to_owned());
            }
        };
        let mut used = self
            .usage
            .iter()
            .filter(|(id, _)| source.is_empty() || **id == source)
            .flat_map(|(_, models)| models.iter())
            .collect::<Vec<_>>();
        used.sort_by_key(|(_, stats)| std::cmp::Reverse(stats.total));
        for (id, _) in used {
            add(id, true);
        }
        for id in self.query.rates.keys() {
            add(id, false);
        }
        let ids = catalog.map_or(crate::MODELS, |c| c.names.as_str());
        for qualified in [false, true] {
            for id in ids.lines().filter(|id| id.contains('/') == qualified) {
                add(id, false);
            }
        }
        PriceList {
            source,
            search: self.price_search.clone(),
            names: std::sync::Arc::new(names),
            shared,
        }
    }

    fn price_source_icon(&mut self, ui: &Ui, response: &Response, source: &'static str) {
        if !ui.is_rect_visible(response.rect) {
            return;
        }
        let center = response.rect.left_center() + vec2(ui.spacing().button_padding.x + 10., 0.);
        if source.is_empty() {
            for x in [-4.5, 4.5] {
                for y in [-4.5, 4.5] {
                    ui.painter().rect_stroke(
                        Rect::from_center_size(center + vec2(x, y), Vec2::splat(6.5)),
                        1.5,
                        Stroke::new(1.4_f32, ink(self.dark)),
                        StrokeKind::Inside,
                    );
                }
            }
        } else {
            let texture = mark(&mut self.marks, ui.ctx(), Some(source));
            paint_mark(ui.painter(), texture, center, 20., self.dark);
        }
    }

    fn price_source_option(&mut self, ui: &mut Ui, id: &'static str, name: &str) {
        let row = ui.selectable_value(&mut self.price_source, id, price_source_label(ui, name));
        self.price_source_icon(ui, &row, id);
    }

    pub(crate) fn pricing(&mut self, ui: &mut Ui) {
        let d = self.dark;
        let left = (ui.available_width() * 0.34).max(210.);
        let height = (ui.ctx().screen_rect().height() - 144.).clamp(478., 620.);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(left, height), Layout::top_down(Align::Min), |ui| {
                panel(d).show(ui, |ui| {
                    ui.set_width(left - 37.);
                    ui.set_min_height(height - 36.);
                    ui.label(RichText::new("Source").size(18.).strong());
                    let old = self.price_source;
                    let title = AGENTS
                        .iter()
                        .find(|a| a.name == old)
                        .map_or("Full catalog", |a| a.label);
                    let dropdown = ComboBox::from_id_salt("price-source")
                        .width(ui.available_width())
                        .selected_text(price_source_label(ui, title))
                        .truncate()
                        .show_ui(ui, |ui| {
                            self.price_source_option(ui, "", "Full catalog");
                            ui.separator();
                            let mut agents = AGENTS.iter().collect::<Vec<_>>();
                            agents.sort_by_key(|a| (!self.usage.contains_key(a.name), a.label));
                            for a in agents {
                                self.price_source_option(ui, a.name, a.label);
                            }
                        });
                    self.price_source_icon(ui, &dropdown.response, old);
                    if old != self.price_source {
                        self.price_search.clear();
                        self.pick_price(String::new());
                        self.sync_price();
                    }
                    ui.add(
                        TextEdit::singleline(&mut self.price_search)
                            .desired_width(ui.available_width() - 10.)
                            .margin(vec2(5., 6.))
                            .hint_text("Search models"),
                    );
                    if self.catalog_cache.as_ref().is_none_or(|c| {
                        c.source != self.price_source || c.search != self.price_search
                    }) {
                        self.catalog_cache = Some(self.model_choices());
                    }
                    let Some(cache) = self.catalog_cache.as_ref() else {
                        return;
                    };
                    let list = cache.names.clone();
                    let full = self.price_source.is_empty();
                    let kind = if full {
                        "models"
                    } else if cache.shared {
                        "shared models"
                    } else {
                        "related models"
                    };
                    label(ui, format!("{} {kind}", num(list.len() as u64)), d);
                    if full
                        && !self.price_search.trim().is_empty()
                        && !list.iter().any(|s| s == self.price_search.trim())
                        && ui.button("Use exact ID").clicked()
                    {
                        self.pick_price(self.price_search.trim().into())
                    }
                    if list.is_empty() {
                        label(ui, "No matching models.", d);
                    }
                    let row_height = if full { 36. } else { 46. };
                    ScrollArea::vertical()
                        .id_salt(("prices", self.price_source, &self.price_search))
                        .max_height(height - 208.)
                        .show_rows(ui, row_height, list.len(), |ui, range| {
                            for n in list[range].iter().cloned() {
                                let title = if self.query.rates.contains_key(&n) {
                                    format!("• {n}")
                                } else {
                                    n.clone()
                                };
                                let selected = n == self.price_model;
                                let color = if selected { highlight(d, 0) } else { ink(d) };
                                let usage =
                                    self.usage.get(self.price_source).and_then(|m| m.get(&n));
                                let (row, res) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), row_height),
                                    Sense::click(),
                                );
                                res.widget_info(|| {
                                    WidgetInfo::selected(
                                        WidgetType::SelectableLabel,
                                        true,
                                        selected,
                                        &title,
                                    )
                                });
                                let p = ui.painter().with_clip_rect(row);
                                if selected || res.hovered() {
                                    p.rect_filled(row, 8, tint(d));
                                }
                                if res.has_focus() {
                                    p.rect_stroke(
                                        row,
                                        8,
                                        Stroke::new(2_f32, highlight(d, 0)),
                                        StrokeKind::Inside,
                                    );
                                }
                                let texture = mark(&mut self.marks, ui.ctx(), model_brand(&n));
                                paint_mark(&p, texture, row.left_center() + vec2(19., 0.), 22., d);
                                text(
                                    &p,
                                    row.left() + 36.,
                                    row.top() + if full { 18. } else { 14. },
                                    title,
                                    15.,
                                    color,
                                );
                                if !full {
                                    text(
                                        &p,
                                        row.left() + 36.,
                                        row.top() + 33.,
                                        usage.map_or_else(
                                            || "Catalog".into(),
                                            |stats| format!("{} tokens", num(stats.total)),
                                        ),
                                        13.,
                                        dim(d),
                                    );
                                }
                                if res
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text(&n)
                                    .clicked()
                                {
                                    self.pick_price(n)
                                }
                            }
                        });
                });
            });
            ui.vertical(|ui| {
                panel(d).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.set_min_height(height - 36.);
                    if self.price_model.is_empty() {
                        ui.heading("Choose a model");
                        label(
                            ui,
                            "Select a model to compare catalog prices and edit your rates.",
                            d,
                        );
                        if !self.price_source.is_empty()
                            && ui.button("Search full catalog").clicked()
                        {
                            self.price_source = "";
                        }
                        return;
                    }
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.), Sense::hover());
                        let texture =
                            mark(&mut self.marks, ui.ctx(), model_brand(&self.price_model));
                        paint_mark(ui.painter(), texture, rect.center(), 30., d);
                        ui.add(
                            Label::new(RichText::new(&self.price_model).size(23.).strong())
                                .truncate(),
                        )
                        .on_hover_text(&self.price_model);
                    });
                    label(
                        ui,
                        "USD per million tokens   ·   Rates apply across sources",
                        d,
                    );
                    let orig = self.original();
                    let mut parsed = [None; 3];
                    let mut ok = true;
                    let width = ui.available_width();
                    let field = (width * 0.27).min(140.);
                    let first = width - field * 2. - 22.;
                    let (header, _) = ui.allocate_exact_size(vec2(width, 29.), Sense::hover());
                    ui.painter().rect_filled(header, 7, tint(d));
                    text(
                        ui.painter(),
                        header.left() + 10.,
                        header.center().y,
                        "Token type",
                        13.,
                        dim(d),
                    );
                    for (i, title) in ["Catalog", "Your rate"].iter().enumerate() {
                        ui.painter().text(
                            pos2(
                                header.left() + first + 10. + field / 2. + i as f32 * (field + 10.),
                                header.center().y,
                            ),
                            Align2::CENTER_CENTER,
                            title,
                            FontId::proportional(13.),
                            dim(d),
                        );
                    }
                    for i in 0..3 {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(first, 36.), Sense::hover());
                            ui.painter().circle_filled(
                                r.left_center() + vec2(5., 0.),
                                4.,
                                highlight(d, i + 1),
                            );
                            text(
                                ui.painter(),
                                r.left() + 16.,
                                r.center().y,
                                if width < 370. {
                                    ["Input", "Cached", "Output"][i]
                                } else {
                                    METRICS[i + 1]
                                },
                                14.,
                                ink(d),
                            );
                            let price = orig[i].map_or("N/A".into(), format_rate);
                            ui.add_sized([field, 34.], Label::new(&price).truncate())
                                .on_hover_text(price);
                            ui.add_sized(
                                [field, 34.],
                                TextEdit::singleline(&mut self.price_fields[i])
                                    .margin(vec2(8., 6.))
                                    .horizontal_align(Align::Center)
                                    .hint_text("Default"),
                            )
                            .widget_info(|| {
                                WidgetInfo::labeled(
                                    WidgetType::TextEdit,
                                    true,
                                    format!("{} rate", METRICS[i + 1]),
                                )
                            });
                        });
                        let v = self.price_fields[i].trim();
                        if !v.is_empty() {
                            parsed[i] = v
                                .replace(',', ".")
                                .parse::<f64>()
                                .ok()
                                .filter(|v| (0.0..=1e6).contains(v));
                            ok &= parsed[i].is_some();
                        }
                    }
                    let sample = self
                        .usage
                        .get(self.price_source)
                        .and_then(|m| m.get(&self.price_model));
                    let counts = sample.map_or([10000, 0, 2000], |s| [s.input, s.cached, s.output]);
                    let cost = (0..3)
                        .map(|i| {
                            if counts[i] == 0 {
                                Some(0.)
                            } else {
                                parsed[i].or(orig[i]).map(|v| v * counts[i] as f64 / 1e6)
                            }
                        })
                        .sum::<Option<f64>>();
                    Frame::new()
                        .fill(tint(d))
                        .inner_margin(12)
                        .corner_radius(10)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                ui.heading(if ok {
                                    cost.map_or("N/A".into(), |v| format!("${v:.5}"))
                                } else {
                                    "Check rates".into()
                                });
                                label(
                                    ui,
                                    if sample.is_some() {
                                        "Report estimate"
                                    } else {
                                        "Sample estimate"
                                    },
                                    d,
                                );
                            });
                            ui.columns(3, |cols| {
                                for (i, col) in cols.iter_mut().enumerate() {
                                    col.spacing_mut().item_spacing.y = 2.;
                                    label(col, ["Input", "Cached", "Output"][i], d);
                                    let value = num(counts[i]);
                                    let (area, res) = col.allocate_exact_size(
                                        vec2(col.available_width(), 19.),
                                        Sense::hover(),
                                    );
                                    let size = (area.width() / (value.len() as f32 * 0.57))
                                        .clamp(11., 15.);
                                    text(
                                        &col.painter().with_clip_rect(area),
                                        area.left(),
                                        area.center().y,
                                        &value,
                                        size,
                                        ink(d),
                                    );
                                    res.on_hover_text(value);
                                }
                            });
                        });
                    let old = self.query.rates.get(&self.price_model).copied();
                    let mut dirty = parsed != old.unwrap_or_default();
                    if dirty || !ok {
                        self.price_message.clear();
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_enabled_ui(ok && dirty, |ui| action(ui, "Apply rates"))
                            .inner
                            .clicked()
                        {
                            for i in 0..3 {
                                if parsed[i]
                                    .zip(orig[i])
                                    .is_some_and(|(a, b)| (a - b).abs() < 1e-10)
                                {
                                    parsed[i] = None
                                }
                            }
                            if parsed.iter().all(Option::is_none) {
                                self.query.rates.remove(&self.price_model);
                            } else {
                                self.query.rates.insert(self.price_model.clone(), parsed);
                            }
                            dirty = false;
                            self.pick_price(self.price_model.clone());
                            self.price_message = "Rates applied".into();
                        }
                        if ui.button("Restore defaults").clicked() {
                            self.query.rates.remove(&self.price_model);
                            self.pick_price(self.price_model.clone());
                            dirty = false;
                            self.price_message = "Defaults restored".into();
                        }
                    });
                    if old != self.query.rates.get(&self.price_model).copied() {
                        self.invalidate_prices();
                    }
                    label(
                        ui,
                        if !ok {
                            "Use rates between 0 and 1,000,000."
                        } else if dirty {
                            "Unapplied changes"
                        } else if !self.price_message.is_empty() {
                            &self.price_message
                        } else {
                            "Blank fields use catalog rates. Edits last until exit."
                        },
                        d,
                    );
                });
            });
        });
        label(
            ui,
            "Base rates exclude tiers and cache writes. Live keeps the rates it started with.",
            d,
        );
    }
    pub(crate) fn invalidate_prices(&mut self) {
        self.catalog_cache = None;
        self.pending = None;
        self.active = None;
        self.updated.clear();
        self.view = View::default();
        self.report = Report::default();
        self.detail = None;
    }

    pub(crate) fn settings(&mut self, ui: &mut Ui) {
        let d = self.dark;
        panel(d).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let busy = self.updates.busy();
            ui.horizontal(|ui| {
                ui.heading("Model pricing");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled_ui(!busy, |ui| {
                            action(
                                ui,
                                if busy {
                                    "Updating..."
                                } else {
                                    "Update pricing"
                                },
                            )
                        })
                        .inner
                        .on_hover_text("Fetch both catalogs once and save beside Tokazer.exe. No usage data is sent. Live sessions keep their starting rates.")
                        .clicked()
                    {
                        self.updates.start(ui.ctx().clone());
                    }
                });
            });
            let status = self.updates.catalog.as_ref().map_or_else(
                || "Bundled rates".to_owned(),
                |c| format!("Updated {}", c.date),
            );
            label(ui, format!("LiteLLM + models.dev   \u{b7}   {status}"), d);
            if !self.updates.message.is_empty() {
                ui.strong(self.updates.message);
            }
        });
        ui.add_space(12.);
        ui.heading("About");
        ui.add_space(4.);
        self.about(ui);
    }

    fn about(&mut self, ui: &mut Ui) {
        let d = self.dark;
        panel(d).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add_space(8.);
            ui.horizontal(|ui| {
                ui.image((self.icon.id(), vec2(64., 64.)));
                ui.add_space(6.);
                ui.vertical(|ui| {
                    ui.heading("Tokazer");
                    label(
                        ui,
                        concat!(
                            "Version ",
                            env!("CARGO_PKG_VERSION"),
                            "   ·   Windows x64   ·   Portable"
                        ),
                        d,
                    );
                });
            });
            ui.add_space(6.);
            ui.label("Track token usage and compare estimated API costs on this device.");
            ui.add_space(10.);
            ui.separator();
            Grid::new("about-details")
                .min_col_width(122.)
                .spacing(vec2(22., 16.))
                .show(ui, |ui| {
                    label(ui, "Repository", d);
                    ui.hyperlink_to(
                        RichText::new("Yunachz/tokazer  ↗").color(highlight(d, 0)),
                        "https://github.com/Yunachz/tokazer",
                    );
                    ui.end_row();
                    label(ui, "License", d);
                    ui.label("MIT · © 2026 Yunachz");
                    ui.end_row();
                    label(ui, "Privacy", d);
                    ui.label("Local processing. No telemetry.");
                    ui.end_row();
                });
            ui.add_space(8.);
            ui.separator();
            ui.collapsing("Read MIT license", |ui| {
                ui.label(include_str!("../../../../LICENSE"))
            });
        });
        label(
            ui,
            "Closing Tokazer stops monitoring and clears preferences and custom rates.",
            d,
        );
    }
}

fn format_rate(v: f64) -> String {
    if v > 0. && v < 1e-9 {
        return format!("${v:.3e}");
    }
    let amount = format!("{v:.10}");
    let (whole, decimals) = amount.split_once('.').unwrap_or((&amount, ""));
    format!("${whole}.{:0<2}", decimals.trim_end_matches('0'))
}

fn paint_switch(p: &Painter, center: Pos2, on: bool, d: bool) {
    let toggle = Rect::from_center_size(center, vec2(34., 20.));
    p.rect_filled(toggle, 11, if on { highlight(d, 0) } else { dim(d) });
    p.circle_filled(center + vec2(if on { 7.5 } else { -7.5 }, 0.), 7.5, card(d));
}
fn stop_switch(ui: &mut Ui, d: bool) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(118., 36.), Sense::click());
    res.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, true, "Live monitoring"));
    let p = ui.painter();
    if res.hovered() || res.has_focus() {
        p.rect_filled(r, 8, tint(d));
    }
    if res.has_focus() {
        p.rect_stroke(
            r,
            8,
            Stroke::new(2_f32, highlight(d, 0)),
            StrokeKind::Inside,
        );
    }
    text(p, r.left() + 8., r.center().y, "Monitor", 15., ink(d));
    paint_switch(p, r.right_center() - vec2(25., 0.), true, d);
    res.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Stop monitoring")
        .clicked()
}
fn price_source_label(ui: &Ui, name: &str) -> eframe::egui::text::LayoutJob {
    let mut job = eframe::egui::text::LayoutJob::default();
    // Leave room for a 20-point icon without adding whitespace to the accessible name.
    job.append(
        name,
        28.,
        eframe::egui::TextFormat::simple(
            TextStyle::Button.resolve(ui.style()),
            Color32::PLACEHOLDER,
        ),
    );
    job
}

fn model_brand(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    let model = lower.rsplit('/').next()?;
    for (prefix, id) in [
        ("gpt", "openai"),
        ("chatgpt", "openai"),
        ("codex", "openai"),
        ("o1", "openai"),
        ("o3", "openai"),
        ("o4", "openai"),
        ("text-embedding", "openai"),
        ("claude", "claude"),
        ("gemini", "gemini"),
        ("gemma", "gemma"),
        ("mistral", "mistral"),
        ("mixtral", "mistral"),
        ("codestral", "mistral"),
        ("llama", "meta"),
        ("meta-llama", "meta"),
        ("deepseek", "dsh"),
        ("qwen", "qwen"),
        ("kimi", "kimi"),
        ("grok", "grok"),
        ("glm", "zcode"),
        ("command-r", "cohere"),
        ("minimax", "minimax"),
        ("moonshot", "moonshot"),
        ("sonar", "perplexity"),
        ("phi-", "microsoft"),
        ("doubao", "doubao"),
    ] {
        if model.starts_with(prefix) {
            return Some(id);
        }
    }
    match lower.split_once('/')?.0 {
        "openai" => Some("openai"),
        "google" => Some("google"),
        "anthropic" => Some("anthropic"),
        "meta-llama" => Some("meta"),
        "mistralai" => Some("mistral"),
        "deepseek" => Some("dsh"),
        "nvidia" => Some("nvidia"),
        "microsoft" => Some("microsoft"),
        "cohere" => Some("cohere"),
        "bytedance" => Some("bytedance"),
        "openrouter" => Some("openrouter"),
        "ollama" => Some("ollama"),
        "perplexity" => Some("perplexity"),
        _ => None,
    }
}
fn mark(
    marks: &mut std::collections::BTreeMap<&'static str, TextureHandle>,
    ctx: &Context,
    id: Option<&'static str>,
) -> Option<TextureId> {
    let id = id?;
    Some(
        marks
            .entry(id)
            .or_insert_with(|| {
                ctx.load_texture(
                    id,
                    ColorImage::from_rgba_unmultiplied([64, 64], source_mark(id)),
                    Default::default(),
                )
            })
            .id(),
    )
}
fn paint_mark(p: &Painter, id: Option<TextureId>, center: Pos2, size: f32, d: bool) {
    let rect = Rect::from_center_size(center, Vec2::splat(size));
    if let Some(id) = id {
        if d {
            p.rect_filled(rect, 5, Color32::WHITE);
        }
        p.image(
            id,
            rect.shrink(if d { 2. } else { 1. }),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
    } else {
        let stroke = Stroke::new(1.5_f32, dim(d));
        p.rect_stroke(rect.shrink(3.), 4, stroke, StrokeKind::Inside);
        p.rect_filled(rect.shrink(size * 0.38), 2, dim(d));
    }
}
fn source_mark(id: &str) -> &'static [u8] {
    match id {
        "claude" => include_bytes!("../marks/claude-color.rgba"),
        "codex" => include_bytes!("../marks/codex-color.rgba"),
        "opencode" => include_bytes!("../marks/opencode.rgba"),
        "amp" => include_bytes!("../marks/amp-color.rgba"),
        "droid" => include_bytes!("../marks/droid.rgba"),
        "codebuff" => include_bytes!("../marks/codebuff.rgba"),
        "hermes" => include_bytes!("../marks/hermesagent.rgba"),
        "pi" => include_bytes!("../marks/pi.rgba"),
        "goose" => include_bytes!("../marks/goose.rgba"),
        "openclaw" => include_bytes!("../marks/openclaw-color.rgba"),
        "kilo" => include_bytes!("../marks/kilocode.rgba"),
        "copilot" => include_bytes!("../marks/githubcopilot.rgba"),
        "gemini" => include_bytes!("../marks/gemini-color.rgba"),
        "antigravity" => include_bytes!("../marks/antigravity-color.rgba"),
        "kimi" => include_bytes!("../marks/kimi-color.rgba"),
        "qwen" => include_bytes!("../marks/qwen-color.rgba"),
        "grok" => include_bytes!("../marks/grok.rgba"),
        "zcode" => include_bytes!("../marks/zai.rgba"),
        "cline" => include_bytes!("../marks/cline.rgba"),
        "dsh" => include_bytes!("../marks/deepseek-color.rgba"),
        "openai" => include_bytes!("../marks/openai.rgba"),
        "mistral" => include_bytes!("../marks/mistral-color.rgba"),
        "meta" => include_bytes!("../marks/meta-color.rgba"),
        "cohere" => include_bytes!("../marks/cohere-color.rgba"),
        "minimax" => include_bytes!("../marks/minimax-color.rgba"),
        "moonshot" => include_bytes!("../marks/moonshot.rgba"),
        "perplexity" => include_bytes!("../marks/perplexity-color.rgba"),
        "gemma" => include_bytes!("../marks/gemma-color.rgba"),
        "microsoft" => include_bytes!("../marks/microsoft-color.rgba"),
        "nvidia" => include_bytes!("../marks/nvidia-color.rgba"),
        "bytedance" => include_bytes!("../marks/bytedance-color.rgba"),
        "openrouter" => include_bytes!("../marks/openrouter-color.rgba"),
        "anthropic" => include_bytes!("../marks/anthropic.rgba"),
        "google" => include_bytes!("../marks/google-color.rgba"),
        "ollama" => include_bytes!("../marks/ollama.rgba"),
        "doubao" => include_bytes!("../marks/doubao-color.rgba"),
        _ => crate::ICON,
    }
}

fn columns(r: Rect, n: usize, i: usize) -> Rect {
    let w = r.width() / (n as f32 + 0.65);
    let x = if i == 0 {
        r.left()
    } else {
        r.left() + (i as f32 + 0.65) * w
    };
    Rect::from_min_size(
        pos2(x, r.top()),
        vec2(if i == 0 { 1.65 * w } else { w }, r.height()),
    )
}
fn header_row(ui: &mut Ui, values: &[&str], d: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 29.), Sense::hover());
    ui.painter().rect_filled(r, 6, tint(d));
    for (i, v) in values.iter().enumerate() {
        let col = columns(r, values.len(), i);
        ui.painter().text(
            if i == 0 {
                col.left_center() + vec2(6., 0.)
            } else {
                col.right_center() - vec2(5., 0.)
            },
            if i == 0 {
                Align2::LEFT_CENTER
            } else {
                Align2::RIGHT_CENTER
            },
            v,
            FontId::proportional(13.),
            dim(d),
        );
    }
}
fn data_row(
    ui: &mut Ui,
    values: &[String],
    d: bool,
    share: Option<(usize, f32, Option<TextureId>)>,
) -> bool {
    let (r, res) = ui.allocate_exact_size(
        vec2(ui.available_width(), 35.),
        if share.is_some() {
            Sense::hover()
        } else {
            Sense::click()
        },
    );
    let p = ui.painter();
    if res.hovered() || res.has_focus() {
        p.rect_filled(r, 5, tint(d));
    }
    for (i, v) in values.iter().enumerate() {
        let col = columns(r, values.len(), i).shrink2(vec2(5., 0.));
        if let Some((idx, f, texture)) = share {
            if i == 0 {
                paint_mark(p, texture, col.left_center() + vec2(10., 0.), 20., d);
            }
            if i == 1 && col.width() > 94. {
                let mut bar = Rect::from_center_size(
                    pos2(col.left() + (col.width() - 53.) / 2., col.center().y),
                    vec2(col.width() - 53., 7.),
                );
                p.rect_filled(bar, 3, line(d));
                bar.set_width(bar.width() * f);
                p.rect_filled(bar, 3, highlight(d, idx));
            }
        }
        let pos = if i == 0 {
            col.left_center() + vec2(if share.is_some() { 27. } else { 0. }, 0.)
        } else {
            col.right_center()
        };
        p.with_clip_rect(col).text(
            pos,
            if i == 0 {
                Align2::LEFT_CENTER
            } else {
                Align2::RIGHT_CENTER
            },
            v,
            FontId::proportional(14.),
            ink(d),
        );
    }
    p.hline(r.x_range(), r.bottom(), Stroke::new(1_f32, line(d)));
    res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, values.join(", ")));
    res.on_hover_text(values.join("   ·   ")).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pointer_frame(ctx: &Context, event: Option<(Pos2, bool)>, mut draw: impl FnMut(&mut Ui)) {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 650.))),
            ..Default::default()
        };
        if let Some((pos, pressed)) = event {
            input.events.push(Event::PointerMoved(pos));
            input.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| draw(ui));
        });
    }
    #[test]
    fn settings_show_one_pricing_line_and_about_without_downloading() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.updates = Default::default();
        for width in [780., 1160.] {
            for dark in [false, true] {
                app.dark = dark;
                crate::ui::theme(&ctx, dark);
                let output = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            vec2(width - 250., 620.),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default().show(ctx, |ui| app.settings(ui));
                    },
                );
                let labels: Vec<_> = output
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        epaint::Shape::Text(t) => Some(t.galley.text()),
                        _ => None,
                    })
                    .collect();
                assert!(labels.contains(&"Update pricing"), "{labels:?}");
                assert!(labels.contains(&"About"));
                assert!(labels.contains(&"Yunachz/tokazer  ↗"));
                assert!(labels.contains(&"MIT · © 2026 Yunachz"));
                assert!(!labels.iter().any(|t| t.contains("Usage engine")
                    || t.contains("ccusage 20.1.4")
                    || t.contains("ryoppippi")));
                assert_eq!(
                    labels
                        .iter()
                        .filter(|t| t.contains("LiteLLM") && t.contains("Bundled rates"))
                        .count(),
                    1
                );
                assert!(!labels.iter().any(|t| t.contains("Fetch both catalogs")));
                assert!(!app.updates.busy());
            }
        }
    }

    #[test]
    fn session_backdrop_dismisses_without_click_through() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.view.records.push(report::Record {
            source: "codex",
            period_or_session: "test".into(),
            model: "gpt-5".into(),
            last_activity: None,
            reasoning: None,
            stats: Default::default(),
        });
        app.detail = Some(0);
        for _ in 0..3 {
            pointer_frame(&ctx, None, |ui| app.sessions(ui));
        }
        for (pos, expected) in [(pos2(500., 320.), Some(0)), (pos2(25., 25.), None)] {
            for pressed in [true, false] {
                pointer_frame(&ctx, Some((pos, pressed)), |ui| app.sessions(ui));
            }
            assert_eq!(app.detail, expected);
        }
    }
    #[test]
    fn multi_source_consent_and_hourly_limits_render_in_both_themes() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.query.ids = AGENTS.iter().map(|a| a.name).collect();
        app.bucket = 3;
        app.report.untimed = vec!["droid", "goose", "hermes"];
        app.report.rows.push(crate::report::Row::default());
        for dark in [false, true] {
            app.dark = dark;
            crate::ui::theme(&ctx, dark);
            for live in [false, true] {
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(780., 540.))),
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        if live {
                            app.monitor(ui)
                        } else {
                            app.overview(ui)
                        }
                    });
                });
                let expected = if live {
                    "Allow and start"
                } else {
                    "Show daily usage"
                };
                assert!(output.shapes.iter().any(|s|matches!(&s.shape,epaint::Shape::Text(t) if t.galley.text()==expected && t.pos.y<540.)));
            }
        }
    }

    #[test]
    fn consent_button_starts_and_dashboard_switch_stops() {
        let ctx = Context::default();
        let mut on = false;
        for event in [
            None,
            Some((pos2(60., 24.), true)),
            Some((pos2(60., 24.), false)),
        ] {
            pointer_frame(&ctx, event, |ui| {
                if action(ui, "Allow and start").clicked() {
                    on = true;
                }
            });
            assert_eq!(on, event.is_some_and(|(_, pressed)| !pressed));
        }
        for pressed in [true, false] {
            pointer_frame(&ctx, Some((pos2(60., 24.), pressed)), |ui| {
                if stop_switch(ui, false) {
                    on = false;
                }
            });
        }
        assert!(!on);
    }
    #[test]
    fn model_icons_follow_family_before_provider() {
        assert_eq!(model_brand("gpt-6.3-astra"), Some("openai"));
        assert_eq!(model_brand("openrouter/anthropic/Claude-4"), Some("claude"));
        assert_eq!(model_brand("custom"), None);
    }
    #[test]
    fn format_catalog_prices_and_missing_points() {
        assert_eq!(format_rate(0.39999999999999997), "$0.40");
        assert_eq!(format_rate(8.), "$8.00");
        assert_eq!(format_rate(0.0125), "$0.0125");
        let missing = report::Stats {
            missing: true,
            ..Default::default()
        };
        assert!(!missing.available(4));
        assert!(missing.available(0));
        assert!(report::Stats::default().available(4));
        assert!(
            report::Stats {
                usd: 0.1,
                ..missing
            }
            .available(4)
        );
        for a in AGENTS {
            assert_eq!(source_mark(a.name).len(), 64 * 64 * 4);
            assert_ne!(source_mark(a.name), crate::ICON);
        }
    }

    #[test]
    fn pricing_source_rows_render_their_icons_before_the_label() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        for dark in [false, true] {
            app.dark = dark;
            crate::ui::theme(&ctx, dark);
            for a in AGENTS {
                let output = ctx.run(RawInput::default(), |ctx| {
                    CentralPanel::default()
                        .show(ctx, |ui| app.price_source_option(ui, a.name, a.label));
                });
                let icon = output
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        epaint::Shape::Mesh(m) if m.texture_id == app.marks[a.name].id() => {
                            Some(m.calc_bounds())
                        }
                        _ => None,
                    })
                    .unwrap();
                let name = output
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        epaint::Shape::Text(t) if t.galley.text() == a.label => {
                            Some(t.pos.x + t.galley.rows[0].glyphs[0].pos.x)
                        }
                        _ => None,
                    })
                    .unwrap();
                assert!(icon.right() + 4. <= name, "{}", a.name);
            }
        }
    }

    #[test]
    fn full_catalog_renders_without_search_or_loading_logs() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.price_source = "";
        for _ in 0..2 {
            pointer_frame(&ctx, None, |ui| app.pricing(ui));
        }
        assert!(app.catalog_cache.as_ref().unwrap().names.len() > 1000);
        assert!(!app.started && app.rx.is_none());
        app.price_source = "gemini";
        pointer_frame(&ctx, None, |ui| app.pricing(ui));
        let list = app.catalog_cache.as_ref().unwrap();
        assert_eq!(list.source, "gemini");
        assert!(
            list.names
                .iter()
                .all(|id| id.to_lowercase().contains("gemini"))
        );
        assert_eq!(app.query.ids, ["codex"]);
    }

    #[test]
    fn pricing_prioritizes_report_models_and_browses_all_sources() {
        let mut app = App::new(&Context::default());
        for (id, model, total) in [
            ("codex", "small", 4),
            ("codex", "large", 80),
            ("fixture", "unrelated", 90),
        ] {
            app.usage.entry(id).or_default().insert(
                model.into(),
                report::Stats {
                    total,
                    ..Default::default()
                },
            );
        }
        app.sync_price();
        assert_eq!(app.price_model, "large");
        let choices = app.model_choices();
        assert_eq!(choices.names[..2], ["large", "small"]);
        assert!(!choices.names.iter().any(|s| s == "unrelated"));
        app.price_search = "SMALL".into();
        assert_eq!(app.model_choices().names[0], "small");
        app.price_search.clear();
        app.price_source = "fixture";
        app.sync_price();
        assert_eq!(app.price_model, "unrelated");
        app.price_source = "";
        let all = app.model_choices();
        assert!(all.names.len() > 1000);
        app.check_source_lists();
        app.price_source = "goose";
        app.usage
            .entry("goose")
            .or_default()
            .insert("claude-demo".into(), report::Stats::default());
        let choices = app.model_choices();
        assert!(!choices.shared);
        assert!(
            choices
                .names
                .iter()
                .all(|id| model_brand(id) == Some("claude"))
        );
        assert_eq!(app.query.ids, ["codex"]);
        assert!(!app.started);
        app.price_source = "claude";
        assert!(
            app.model_choices()
                .names
                .iter()
                .all(|s| s.to_lowercase().contains("claude"))
        );
        app.price_source = "";
        app.price_search = "gpt".into();
        assert!(app.model_choices().names.len() > 50);
    }

    #[test]
    fn today_is_one_calendar_day_and_does_not_start_monitoring() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.query.ids.clear();
        app.query.zone = "Asia/Jakarta".into();
        app.preset = Some(1);
        app.refresh(&ctx);
        assert_eq!(app.query.start, app.query.end);
        assert_eq!(app.query.start, crate::date_range(1, "Asia/Jakarta").0);
        app.navigate(3, &ctx);
        assert!(app.live.is_none());
        app.navigate(0, &ctx);
        assert!(app.live_rx.is_none());
    }
}
