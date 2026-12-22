use crate::{App, PAGES, report::Stats};
use eframe::egui::*;

pub(crate) fn setup(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    if let Some(path) = std::env::var_os("WINDIR") {
        if let Ok(data) = std::fs::read(std::path::PathBuf::from(path).join("Fonts/segoeui.ttf")) {
            fonts
                .font_data
                .insert("Segoe".into(), FontData::from_owned(data).into());
            fonts
                .families
                .get_mut(&FontFamily::Proportional)
                .unwrap()
                .insert(0, "Segoe".into());
        }
    }
    ctx.set_fonts(fonts);
    theme(ctx, false);
}
pub(crate) fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub(crate) fn ink(d: bool) -> Color32 {
    rgb(if d { 0xcdd6f4 } else { 0x242642 })
}
pub(crate) fn dim(d: bool) -> Color32 {
    rgb(if d { 0xbac2de } else { 0x59617a })
}
pub(crate) fn card(d: bool) -> Color32 {
    rgb(if d { 0x1e1e2e } else { 0xffffff })
}
pub(crate) fn line(d: bool) -> Color32 {
    rgb(if d { 0x45475a } else { 0xe2e5f1 })
}
pub(crate) fn tint(d: bool) -> Color32 {
    rgb(if d { 0x313244 } else { 0xecedff })
}
pub(crate) fn highlight(d: bool, i: usize) -> Color32 {
    rgb(if d {
        [0x89b4fa, 0xfab387, 0x94e2d5, 0xcba6f7, 0xf9e2af]
    } else {
        [0x4459cc, 0xbb4f4b, 0x11786a, 0x8247bb, 0x9d5810]
    }[i % 5])
}
pub(crate) fn theme(ctx: &Context, d: bool) {
    let mut v = if d { Visuals::dark() } else { Visuals::light() };
    v.override_text_color = Some(ink(d));
    v.panel_fill = rgb(if d { 0x181825 } else { 0xf6f7fd });
    v.window_fill = card(d);
    v.extreme_bg_color = card(d);
    v.widgets.inactive.weak_bg_fill = card(d);
    v.widgets.inactive.bg_stroke = Stroke::new(1_f32, line(d));
    v.widgets.hovered.weak_bg_fill = tint(d);
    v.widgets.active.weak_bg_fill = tint(d);
    v.widgets.open = v.widgets.active;
    v.widgets.open.bg_fill = tint(d);
    v.widgets.open.weak_bg_fill = tint(d);
    v.widgets.open.bg_stroke = Stroke::new(1.4_f32, highlight(d, 0));
    v.widgets.open.fg_stroke.color = highlight(d, 0);
    v.widgets.hovered.bg_stroke = Stroke::new(1_f32, highlight(d, 0));
    v.widgets.active.bg_stroke = v.widgets.open.bg_stroke;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, line(d));
    v.widgets.inactive.bg_stroke = Stroke::new(1_f32, rgb(if d { 0x747b99 } else { 0x878fa8 }));
    v.selection.bg_fill = tint(d);
    v.selection.stroke = Stroke::new(1.5_f32, highlight(d, 0));
    v.hyperlink_color = highlight(d, 0);
    ctx.set_visuals(v);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = vec2(10., 9.);
        style.spacing.button_padding = vec2(12., 8.);
        style.spacing.interact_size.y = 34.;
        for t in [TextStyle::Button, TextStyle::Body] {
            style.text_styles.insert(t, FontId::proportional(15.));
        }
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(26.));
        for widget in [
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
            &mut style.visuals.widgets.open,
        ] {
            widget.corner_radius = CornerRadius::same(8);
        }
    });
}
pub(crate) fn panel(d: bool) -> Frame {
    Frame::new()
        .fill(card(d))
        .stroke(Stroke::new(1_f32, line(d)))
        .corner_radius(16)
        .inner_margin(17)
}
pub(crate) fn action(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).color(Color32::WHITE).strong())
            .fill(rgb(0x4657c9))
            .corner_radius(9),
    )
}
pub(crate) fn num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',')
        }
        out.push(c)
    }
    out
}
pub(crate) fn stat(s: Stats, i: usize) -> String {
    if i == 4 {
        s.cost()
    } else {
        num(s.value(i) as u64)
    }
}
pub(crate) fn label(ui: &mut Ui, text: impl Into<String>, d: bool) {
    ui.label(RichText::new(text.into()).color(dim(d)).size(14.));
}
pub(crate) fn text(p: &Painter, x: f32, y: f32, s: impl ToString, size: f32, c: Color32) {
    p.text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        s,
        FontId::proportional(size),
        c,
    );
}
fn menu(ui: &mut Ui, d: bool, id: usize, selected: bool, name: &str) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 42.), Sense::click());
    res.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, name));
    let color = if selected { highlight(d, 0) } else { ink(d) };
    let k = ui.ctx().animate_bool(res.id, selected || res.hovered());
    let p = ui.painter();
    p.rect_filled(r, 11, card(d).lerp_to_gamma(tint(d), k));
    if res.has_focus() {
        p.rect_stroke(
            r,
            11,
            Stroke::new(2_f32, highlight(d, 0)),
            StrokeKind::Inside,
        );
    }
    let center = pos2(r.left() + 22., r.center().y);
    let pt = |x: f32, y: f32| center + vec2(x, y);
    let stroke = Stroke::new(1.6_f32, color);
    match id {
        0 => {
            for x in [-5., 5.] {
                for y in [-5., 5.] {
                    p.rect_stroke(
                        Rect::from_center_size(pt(x, y), vec2(7., 7.)),
                        1,
                        stroke,
                        StrokeKind::Inside,
                    );
                }
            }
        }
        1 => {
            p.rect_stroke(
                Rect::from_center_size(center, vec2(19., 16.)),
                3,
                stroke,
                StrokeKind::Inside,
            );
            p.add(Shape::line(
                vec![pt(-5., -3.), pt(-2., 0.), pt(-5., 3.)],
                stroke,
            ));
            p.line_segment([pt(0., 3.), pt(5., 3.)], stroke);
        }
        2 => {
            p.add(Shape::closed_line(
                vec![pt(-9., -4.), pt(0., -9.), pt(9., -4.), pt(0., 1.)],
                stroke,
            ));
            for y in [0., 4.] {
                p.add(Shape::line(
                    vec![pt(-9., y), pt(0., y + 5.), pt(9., y)],
                    stroke,
                ));
            }
        }
        3 => {
            p.add(Shape::line(
                vec![
                    pt(-10., 0.),
                    pt(-6., 0.),
                    pt(-3., -8.),
                    pt(2., 8.),
                    pt(5., 0.),
                    pt(10., 0.),
                ],
                stroke,
            ));
        }
        4 => {
            p.add(Shape::closed_line(
                vec![
                    pt(-8., -8.),
                    pt(1., -8.),
                    pt(9., 0.),
                    pt(0., 9.),
                    pt(-8., 1.),
                ],
                stroke,
            ));
            p.circle_filled(pt(-4., -4.), 1.6, color);
        }
        5 => {
            for (y, x) in [(-6., -3.), (0., 4.), (6., -1.)] {
                p.line_segment([pt(-9., y), pt(x - 2., y)], stroke);
                p.line_segment([pt(x + 2., y), pt(9., y)], stroke);
                p.circle_stroke(pt(x, y), 2., stroke);
            }
        }
        _ => {
            p.circle_stroke(center, 8., stroke);
            p.circle_filled(pt(3., -3.), 5., color);
        }
    }
    text(p, r.left() + 43., r.center().y, name, 15., color);
    res.clicked()
}
impl App {
    pub(crate) fn draw(&mut self, ctx: &Context) {
        let d = self.dark;
        let narrow = ctx.screen_rect().width() < 1050.;
        let pad = if narrow { 14 } else { 26 };
        SidePanel::left("sidebar")
            .exact_width(if narrow { 174. } else { 211. })
            .resizable(false)
            .frame(Frame::new().fill(card(d)).inner_margin(12))
            .show(ctx, |ui| {
                ui.add_space(14.);
                ui.horizontal(|ui| {
                    ui.add_space(5.);
                    ui.image((self.icon.id(), vec2(39., 39.)));
                    ui.label(RichText::new("Tokazer").strong().size(24.));
                });
                ui.add_space(26.);
                for (i, name) in PAGES.iter().enumerate().take(5) {
                    if menu(ui, d, i, self.page == i, name) {
                        self.navigate(i, ctx)
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    if menu(ui, d, 5, self.page == 5, "Settings") {
                        self.navigate(5, ctx)
                    }
                    if menu(
                        ui,
                        d,
                        6,
                        false,
                        if d {
                            "Theme · Mocha"
                        } else {
                            "Theme · Light"
                        },
                    ) {
                        self.dark = !d;
                        theme(ctx, !d)
                    }
                    ui.add_space(6.);
                });
            });
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(pad),
            )
            .show(ctx, |ui| {
                let t = (self.entered.elapsed().as_secs_f32() / 0.22).min(1.);
                if t < 1. {
                    ctx.request_repaint();
                    ui.set_opacity(1. - 0.6 * (1. - t).powi(3));
                    ui.add_space(6. * (1. - t).powi(3));
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(PAGES[self.page]).size(28.).strong());
                    if self.page <= 1 {
                        self.toolbar(ui)
                    }
                });
                self.show_export_notice(ui, std::time::Instant::now());
                if !self.status.is_empty() {
                    ui.colored_label(highlight(d, 1), &self.status);
                }
                ui.add_space(5.);
                if self.page == 1 {
                    self.sessions(ui);
                    return;
                }
                ScrollArea::vertical()
                    .id_salt(("body", self.page))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        match self.page {
                            0 => self.overview(ui),
                            2 => self.sources(ui),
                            3 => self.monitor(ui),
                            4 => self.pricing(ui),
                            _ => self.settings(ui),
                        }
                    });
            });
        if self.dates {
            self.range_window(ctx)
        }
    }
}
pub(crate) const METRICS: [&str; 5] = [
    "Total tokens",
    "Uncached input",
    "Cached input",
    "Output",
    "Est. API (USD)",
];
pub(crate) fn tiles(ui: &mut Ui, d: bool, stats: Stats, metric: &mut usize, trend: &[Stats]) {
    let w = (ui.available_width() - 40.) / 5.;
    ui.horizontal(|ui| {
        for (i, name) in METRICS.iter().enumerate() {
            let (r, response) =
                ui.allocate_exact_size(vec2(w, if w > 150. { 111. } else { 93. }), Sense::click());
            if response.clicked() {
                *metric = i;
            }
            let p = ui.painter();
            let bg = rgb(if d {
                [0x30374c, 0x42343e, 0x293e42, 0x3a334e, 0x413940]
            } else {
                [0xe0e7ff, 0xffdfd6, 0xcfefe7, 0xeadffd, 0xffecc9]
            }[i]);
            let c = highlight(d, i);
            p.rect_filled(r, 14, bg);
            if *metric == i || response.hovered() || response.has_focus() {
                p.rect_stroke(r, 14, Stroke::new(1.8_f32, c), StrokeKind::Inside);
            }
            let x = r.left() + 10.;
            text(
                p,
                x,
                r.top() + 20.,
                if w < 128. {
                    ["Tokens", "Input", "Cached", "Output", "Est. USD"][i]
                } else {
                    *name
                },
                13.,
                ink(d),
            );
            let value = stat(stats, i);
            response.widget_info(|| {
                WidgetInfo::selected(
                    WidgetType::SelectableLabel,
                    true,
                    *metric == i,
                    format!("{name} {value}"),
                )
            });
            let size = ((w - 20.) / (value.len() as f32 * 0.58)).clamp(12., 26.);
            let display = if value.len() as f32 * 7. > w - 20. && i < 4 {
                format!("{:.2}M", stats.value(i) / 1e6)
            } else {
                value.clone()
            };
            text(
                &p.with_clip_rect(r),
                x,
                r.top() + 47.,
                &display,
                size,
                ink(d),
            );
            if trend.len() > 1 {
                let max = trend.iter().map(|s| s.value(i)).fold(0.01, f64::max);
                let pts: Vec<_> = trend
                    .iter()
                    .enumerate()
                    .map(|(j, s)| {
                        pos2(
                            x + (w - 20.) * j as f32 / (trend.len() - 1) as f32,
                            r.bottom() - 10. - (s.value(i) / max) as f32 * 18.,
                        )
                    })
                    .collect();
                for (j, pair) in pts.windows(2).enumerate() {
                    if trend[j].available(i) && trend[j + 1].available(i) {
                        p.line_segment([pair[0], pair[1]], Stroke::new(1.6_f32, c));
                    }
                }
            }
            response.on_hover_text(format!("{name}: {value}"));
        }
    });
}

pub(crate) fn chart(
    ui: &mut Ui,
    d: bool,
    points: &[(String, Stats)],
    metric: usize,
    idx: &mut usize,
    bars: bool,
) {
    if points.is_empty() {
        label(ui, "Waiting for usage…", d);
        return;
    }
    let n = points.len();
    *idx = (*idx).min(n - 1);
    let (outer, res) = ui.allocate_exact_size(vec2(ui.available_width(), 200.), Sense::click());
    let plot = Rect::from_min_max(outer.min + vec2(74., 34.), outer.max - vec2(26., 26.));
    let spacing = plot.width() / (if bars { n } else { n.saturating_sub(1).max(1) }) as f32;
    let x = |j: usize| {
        if n == 1 {
            plot.center().x
        } else {
            plot.left() + (j as f32 + if bars { 0.5 } else { 0. }) * spacing
        }
    };
    if res.clicked() {
        res.request_focus()
    }
    if res.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO || i.pointer.any_pressed()) {
        if let Some(pt) = res.hover_pos() {
            *idx = (((pt.x - x(0)) / spacing).round() as usize).min(n - 1);
        }
    }
    if res.has_focus() {
        if ui.input(|i| i.key_pressed(Key::ArrowLeft)) {
            *idx = idx.saturating_sub(1)
        }
        if ui.input(|i| i.key_pressed(Key::ArrowRight)) {
            *idx = (*idx + 1).min(n - 1)
        }
        ui.painter().rect_stroke(
            outer,
            5,
            Stroke::new(1_f32, highlight(d, 0)),
            StrokeKind::Inside,
        );
    }
    let p = ui.painter();
    let color = highlight(d, metric);
    let title = if bars {
        format!("{} per update", METRICS[metric])
    } else {
        METRICS[metric].to_owned()
    };
    text(p, outer.left() + 4., outer.top() + 9., title, 17., ink(d));

    res.widget_info(|| {
        WidgetInfo::labeled(
            WidgetType::Other,
            true,
            format!(
                "{} {} {}. Use left and right arrows.",
                METRICS[metric],
                points[*idx].0,
                stat(points[*idx].1, metric)
            ),
        )
    });
    let max = points
        .iter()
        .map(|v| v.1.value(metric))
        .fold(if metric == 4 { 0.0001 } else { 1. }, f64::max);
    for i in 0..=4 {
        let y = plot.bottom() - plot.height() * i as f32 / 4.;
        p.line_segment(
            [pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1_f32, line(d)),
        );
        let a = max * i as f64 / 4.;
        let s = if metric == 4 {
            format!("${a:.4}")
        } else if a >= 1e6 {
            format!("{:.1}M", a / 1e6)
        } else if a >= 1000. {
            format!("{:.1}k", a / 1000.)
        } else {
            format!("{a:.0}")
        };
        p.text(
            pos2(plot.left() - 7., y),
            Align2::RIGHT_CENTER,
            s,
            FontId::proportional(12.),
            dim(d),
        );
    }
    let mut last = None;
    let hourly = points[0].0.len() > 16;
    let tick = ((plot.width() / if hourly { 125. } else { 93. }) as usize).max(1);
    for (j, (date, s)) in points.iter().enumerate() {
        let v = pos2(
            x(j),
            plot.bottom() - (s.value(metric) / max) as f32 * plot.height(),
        );
        let available = s.available(metric);
        if available && (bars || n == 1) {
            let area = Rect::from_center_size(
                pos2(v.x, (v.y + plot.bottom()) / 2.),
                vec2((spacing * 0.66).min(38.), plot.bottom() - v.y),
            );
            p.rect_filled(
                area,
                4,
                if j == *idx {
                    color
                } else {
                    color.gamma_multiply(0.75)
                },
            );
        } else if let Some(prev) = last.filter(|_| available) {
            let prev: Pos2 = prev;
            p.add(Shape::convex_polygon(
                vec![
                    prev,
                    v,
                    pos2(v.x, plot.bottom()),
                    pos2(prev.x, plot.bottom()),
                ],
                color.gamma_multiply(0.11),
                Stroke::NONE,
            ));
            p.line_segment([prev, v], Stroke::new(2.6_f32, color));
        } else if available {
            p.circle_filled(v, 2.5, color);
        }
        last = available.then_some(v);
        if j == *idx {
            if available {
                p.line_segment([v, pos2(v.x, plot.bottom())], Stroke::new(1_f32, color));
                p.circle_filled(v, 5., color);
            }
            p.text(
                pos2(outer.right() - 4., outer.top() + 10.),
                Align2::RIGHT_CENTER,
                format!(
                    "{}{date}   ·   {}  {}",
                    if bars { "Seen " } else { "" },
                    stat(*s, metric),
                    if metric == 4 { "USD" } else { "tokens" }
                ),
                FontId::proportional(15.),
                color,
            );
        }
        if j % n.div_ceil(tick) == 0 {
            p.text(
                pos2(
                    v.x.min(outer.right() - if hourly { 47. } else { 35. }),
                    plot.bottom() + 15.,
                ),
                Align2::CENTER_CENTER,
                if hourly {
                    date.get(5..16).unwrap_or(date)
                } else {
                    date
                },
                FontId::proportional(12.),
                dim(d),
            );
        }
    }
}

impl App {
    fn show_export_notice(&mut self, ui: &mut Ui, now: std::time::Instant) {
        match self.export_notice {
            Some(crate::ExportNotice::Saved { format, until }) if now < until => {
                ui.ctx().request_repaint_after(until - now);
                Area::new(Id::new("export-saved"))
                    .order(Order::Foreground)
                    .anchor(Align2::RIGHT_BOTTOM, vec2(-22., -20.))
                    .interactable(false)
                    .show(ui.ctx(), |ui| {
                        Frame::popup(ui.style())
                            .fill(card(self.dark))
                            .inner_margin(12)
                            .show(ui, |ui| {
                                ui.colored_label(
                                    highlight(self.dark, 2),
                                    format!("{format} report saved."),
                                );
                            });
                    });
            }
            Some(crate::ExportNotice::Failed) => {
                ui.colored_label(
                    highlight(self.dark, 1),
                    "Could not write the report. Choose another location.",
                );
            }
            _ => self.export_notice = None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ExportNotice;
    use std::time::{Duration, Instant};

    #[test]
    fn chart_headers_keep_observation_time_with_live_values() {
        let ctx = Context::default();
        for live in [false, true] {
            let mut index = 0;
            let date = if live { "12:34:56" } else { "2026-12-22" };
            let points = [(date.to_owned(), Stats::default())];
            let output = ctx.run(RawInput::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    chart(ui, false, &points, 0, &mut index, live);
                });
            });
            let labels: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    epaint::Shape::Text(t) => Some(t.galley.text()),
                    _ => None,
                })
                .collect();
            assert!(labels.contains(&if live {
                "Total tokens per update"
            } else {
                "Total tokens"
            }));
            assert_eq!(labels.iter().any(|s| s.starts_with("Seen 12:34:56")), live);
        }
    }

    #[test]
    fn success_expires_without_refresh_and_errors_stay_visible() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let now = Instant::now();
        let render = |app: &mut App, seconds| {
            let _ = ctx.run(Default::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    app.show_export_notice(ui, now + Duration::from_secs(seconds))
                });
            });
        };
        app.status = "Unrelated error".into();
        for format in ["CSV", "JSON"] {
            app.export_notice = Some(ExportNotice::new(format, Ok(()), now));
            render(&mut app, 2);
            assert!(matches!(
                app.export_notice,
                Some(ExportNotice::Saved { .. })
            ));
            render(&mut app, 3);
            assert!(app.export_notice.is_none());
            assert_eq!(app.status, "Unrelated error");
        }
        app.export_notice = Some(ExportNotice::new(
            "CSV",
            Err(std::io::Error::other("test")),
            now,
        ));
        render(&mut app, 10);
        assert!(matches!(app.export_notice, Some(ExportNotice::Failed)));
    }
}
