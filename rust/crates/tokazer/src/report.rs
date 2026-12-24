use ccusage_adapter_common::source::LoadKind;
use ccusage_cli::{DateBound, PricingOverride, SharedArgs};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) type Rates = BTreeMap<String, [Option<f64>; 3]>;
#[derive(Clone, Default)]
pub(crate) struct Query {
    pub(crate) pricing: Option<std::sync::Arc<ccusage_core::PricingMap>>,
    pub(crate) ids: Vec<&'static str>,
    pub(crate) start: String,
    pub(crate) end: String,
    pub(crate) zone: String,
    pub(crate) rates: Rates,
    pub(crate) sessions: bool,
    pub(crate) collect_hours: bool,
    pub(crate) live_start: Option<i64>,
}

#[derive(Default, Debug, Clone, Copy, Serialize, PartialEq)]
pub(crate) struct Stats {
    pub(crate) total: u64,
    pub(crate) input: u64,
    pub(crate) cached: u64,
    pub(crate) written: u64,
    pub(crate) output: u64,
    pub(crate) usd: f64,
    pub(crate) missing: bool,
    pub(crate) approximate: bool,
}
impl Stats {
    pub(crate) fn add(&mut self, v: Self) {
        self.total += v.total;
        self.input += v.input;
        self.cached += v.cached;
        self.written += v.written;
        self.output += v.output;
        self.usd += v.usd;
        self.missing |= v.missing;
        self.approximate |= v.approximate;
    }
    pub(crate) fn delta(self, old: Self) -> Option<Self> {
        Some(Self {
            total: self.total.checked_sub(old.total)?,
            input: self.input.checked_sub(old.input)?,
            cached: self.cached.checked_sub(old.cached)?,
            written: self.written.checked_sub(old.written)?,
            output: self.output.checked_sub(old.output)?,
            usd: (self.usd - old.usd).max(0.),
            ..self
        })
    }
    pub(crate) fn value(self, i: usize) -> f64 {
        [
            self.total as f64,
            self.input as f64,
            self.cached as f64,
            self.output as f64,
            self.usd,
        ][i]
    }
    pub(crate) fn available(self, metric: usize) -> bool {
        metric != 4 || !self.missing || self.usd > 0.
    }
    pub(crate) fn cost(self) -> String {
        if self.missing && self.usd == 0.0 {
            return "N/A".into();
        }
        let prefix = if self.missing {
            "Partial "
        } else if self.approximate {
            "~"
        } else {
            ""
        };
        format!("{prefix}${:.4}", self.usd)
    }
}
#[derive(Default, Debug)]
pub(crate) struct Row {
    pub(crate) source: &'static str,
    pub(crate) key: String,
    pub(crate) last: Option<String>,
    pub(crate) reasoning: Option<u64>,
    pub(crate) stats: Stats,
    pub(crate) models: BTreeMap<String, Stats>,
}

#[derive(Default)]
pub(crate) struct Report {
    pub(crate) rows: Vec<Row>,
    hours: Vec<Row>,
    pub(crate) untimed: Vec<&'static str>,
    pub(crate) coverage: BTreeMap<&'static str, &'static str>,
}

pub(crate) fn snapshots() {
    use ccusage_pricing_snapshots as p;
    ccusage_core::pricing::set_embedded_snapshots(ccusage_core::pricing::EmbeddedSnapshots {
        litellm_sources: p::LITELLM_SOURCES,
        models_dev_catalog_rules: p::MODELS_DEV_CATALOG_RULES,
        pricing_table: p::PRICING_TABLE,
        models_dev_table: p::MODELS_DEV_TABLE,
    });
}

impl Query {
    pub(crate) fn args(&self) -> Result<SharedArgs, String> {
        let bound = |s: &str| {
            if s.is_empty() {
                Ok(None)
            } else {
                DateBound::parse(s)
                    .map(Some)
                    .ok_or("Use dates like 2026-12-22.")
            }
        };
        let since = bound(&self.start)?;
        let until = bound(&self.end)?;
        if matches!((since,until),(Some(a),Some(b)) if a>b) {
            return Err("Start date must be before or equal to end date.".into());
        }
        let mut args = SharedArgs {
            since,
            until,
            json: true,
            offline: true,
            offline_selected: true,
            single_thread: true,
            timezone: Some(
                self.zone
                    .parse()
                    .map_err(|_| "Use local, UTC or an IANA time zone.")?,
            ),
            ..SharedArgs::with_defaults()
        };
        for (name, entry) in &self.rates {
            let [a, b, c] = entry.map(|v| v.map(|x| x / 1e6));
            args.pricing_overrides.insert(
                name.clone(),
                PricingOverride {
                    input_cost_per_token: a,
                    cache_read_input_token_cost: b,
                    output_cost_per_token: c,
                    ..Default::default()
                },
            );
        }
        Ok(args)
    }
    pub(crate) fn load(&self) -> Result<Report, String> {
        let args = self.args()?;
        let kind = if let Some(start) = self.live_start {
            LoadKind::Live(start)
        } else if self.sessions {
            LoadKind::Session
        } else if self.collect_hours {
            LoadKind::Hour
        } else {
            LoadKind::Day
        };
        let mut report = Report::default();
        let groups = ccusage_adapter_all::selected_rows(
            &args,
            &self.ids,
            kind,
            self.pricing.as_ref(),
        )
        .map_err(
            |_| "Could not read the selection. Check file permissions or try a single source.",
        )?;
        for (id, loaded) in groups {
            let Ok(loaded) = loaded else {
                report.coverage.insert(id, "Partial · read failed");
                continue;
            };
            if kind == LoadKind::Hour && loaded.rows.iter().any(|r| r.period.len() == 10) {
                report.untimed.push(id);
            }
            let status = if !loaded.diagnostics.warnings(&args).is_empty() {
                "Partial · skipped data"
            } else if !loaded.detected {
                "No data detected"
            } else if loaded.rows.is_empty() {
                "No matching data"
            } else if report.untimed.contains(&id) {
                "Read · hourly incomplete"
            } else {
                "Read"
            };
            report.coverage.insert(id, status);
            for raw in loaded.rows {
                let mut row = Row {
                    source: id,
                    key: raw.period.clone(),
                    last: raw
                        .metadata
                        .as_ref()
                        .and_then(|m| m.last_activity.clone().flatten()),
                    reasoning: raw
                        .metadata
                        .as_ref()
                        .and_then(|m| m.reasoning_output_tokens),
                    stats: Stats {
                        total: raw.total_tokens,
                        input: raw.input_tokens,
                        output: raw.output_tokens,
                        cached: raw.cache_read_tokens,
                        written: raw.cache_creation_tokens,
                        usd: raw.total_cost,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                for m in &raw.model_breakdowns {
                    row.models
                        .entry(m.model_name.clone())
                        .or_default()
                        .add(Stats {
                            total: m.total_tokens(),
                            input: m.input_tokens,
                            output: m.output_tokens,
                            cached: m.cache_read_tokens,
                            written: m.cache_creation_tokens,
                            usd: m.cost,
                            missing: m.missing_pricing,
                            approximate: m.estimated_pricing,
                        });
                    row.stats.missing |= m.missing_pricing;
                    row.stats.approximate |= m.estimated_pricing;
                }
                if row.models.is_empty() && row.stats.total > 0 {
                    row.models.insert("Unknown".into(), row.stats);
                }
                report.rows.push(row);
            }
        }
        if kind == LoadKind::Hour {
            report.index_hours();
        }
        Ok(report)
    }
}

#[derive(Serialize)]
pub(crate) struct Record {
    pub(crate) source: &'static str,
    pub(crate) period_or_session: String,
    pub(crate) model: String,
    pub(crate) last_activity: Option<String>,
    pub(crate) reasoning: Option<u64>,
    #[serde(flatten)]
    pub(crate) stats: Stats,
}
#[derive(Default)]
pub(crate) struct View {
    hourly: bool,
    pub(crate) records: Vec<Record>,
    pub(crate) total: Stats,
    pub(crate) models: BTreeMap<String, Stats>,
    pub(crate) sources: BTreeMap<String, Stats>,
    pub(crate) trend: BTreeMap<String, Stats>,
}
impl Report {
    // Group by source and local date. The hour already includes
    // the report-zone date, even during a repeated daylight-saving hour.
    fn index_hours(&mut self) {
        self.hours = std::mem::take(&mut self.rows);
        let mut days = BTreeMap::new();
        for hour in &self.hours {
            let key = hour
                .key
                .split_once(' ')
                .map_or(hour.key.as_str(), |(date, _)| date);
            let day = days.entry((hour.source, key)).or_insert_with(|| Row {
                source: hour.source,
                key: key.into(),
                ..Default::default()
            });
            day.stats.add(hour.stats);
            for (model, stats) in &hour.models {
                day.models.entry(model.clone()).or_default().add(*stats);
            }
        }
        self.rows = days.into_values().collect();
        self.hours.retain(|r| r.key.len() > 10);
    }

    pub(crate) fn view(&self, model: &str, search: &str, bucket: usize, sessions: bool) -> View {
        let hourly = bucket == 3 && !sessions;
        let mut out = View {
            hourly,
            ..Default::default()
        };
        let needle = search.to_lowercase();
        for row in if hourly { &self.hours } else { &self.rows } {
            let models = if model.is_empty() {
                row.models.keys().cloned().collect::<Vec<_>>().join(", ")
            } else {
                model.into()
            };
            if sessions
                && !needle.is_empty()
                && !format!("{} {} {}", row.key, row.source, models)
                    .to_lowercase()
                    .contains(&needle)
            {
                continue;
            }
            let stats = if model.is_empty() {
                row.stats
            } else if let Some(s) = row.models.get(model) {
                *s
            } else {
                continue;
            };
            out.total.add(stats);
            out.sources.entry(row.source.into()).or_default().add(stats);
            for (m, s) in &row.models {
                if model.is_empty() || model == m {
                    out.models.entry(m.clone()).or_default().add(*s)
                }
            }
            if !sessions {
                let key = match bucket {
                    1 => row
                        .key
                        .parse::<jiff::civil::Date>()
                        .ok()
                        .map(|d| {
                            let week = d.iso_week_date();
                            format!("{}-W{:02}", week.year(), week.week())
                        })
                        .unwrap_or_else(|| row.key.clone()),
                    2 => row.key.get(..7).unwrap_or(&row.key).to_owned(),
                    _ => row.key.clone(),
                };
                out.trend.entry(key).or_default().add(stats);
            }
            out.records.push(Record {
                source: row.source,
                period_or_session: row.key.clone(),
                model: models,
                stats,
                last_activity: row.last.clone(),
                reasoning: if model.is_empty() || row.models.len() == 1 {
                    row.reasoning
                } else {
                    None
                },
            });
        }
        out
    }
}

fn csv(s: &str) -> String {
    let guard = if s.trim_start().starts_with(['=', '+', '-', '@']) {
        "'"
    } else {
        ""
    };
    format!("\"{guard}{}\"", s.replace('"', "\"\""))
}
pub(crate) fn export(
    path: &Path,
    json: bool,
    query: &Query,
    report: &Report,
    view: &View,
) -> std::io::Result<()> {
    use std::io::{BufWriter, Write};
    let mut file = BufWriter::new(std::fs::File::create(path)?);
    if json {
        // Borrow the records so large exports never build a second JSON tree.
        #[derive(Serialize)]
        struct JsonReport<'a> {
            coverage: &'a BTreeMap<&'static str, &'static str>,
            records: &'a [Record],
            since: &'a str,
            timezone: &'a str,
            totals: Stats,
            #[serde(rename = "type")]
            kind: &'static str,
            until: &'a str,
        }
        serde_json::to_writer_pretty(
            &mut file,
            &JsonReport {
                coverage: &report.coverage,
                records: &view.records,
                since: &query.start,
                timezone: &query.zone,
                totals: view.total,
                kind: if query.sessions {
                    "sessions"
                } else if view.hourly {
                    "hourly"
                } else {
                    "daily"
                },
                until: &query.end,
            },
        )?;
    } else {
        writeln!(
            file,
            "source,period_or_session,model,last_activity,total,input,cache_read,cache_write,output,reasoning,estimated_usd,missing_price,approximate,timezone,since,until,coverage"
        )?;
        for r in &view.records {
            let s = r.stats;
            writeln!(
                file,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                csv(r.source),
                csv(&r.period_or_session),
                csv(&r.model),
                csv(r.last_activity.as_deref().unwrap_or("")),
                s.total,
                s.input,
                s.cached,
                s.written,
                s.output,
                r.reasoning.map(|v| v.to_string()).unwrap_or_default(),
                if s.missing && s.usd == 0. {
                    String::new()
                } else {
                    s.usd.to_string()
                },
                s.missing,
                s.approximate,
                csv(&query.zone),
                csv(&query.start),
                csv(&query.end),
                csv(report.coverage[r.source])
            )?;
        }
    }
    file.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_selection_are_checked_before_loading() {
        let mut q = Query {
            zone: "UTC".into(),
            ..Default::default()
        };
        assert!(q.load().unwrap().rows.is_empty());
        q.ids.push("unknown");
        assert!(q.load().is_err());
        q.start = "2026-02-30".into();
        assert!(q.args().is_err());
        q.start = "2026-02-28".into();
        q.end = "2026-02-01".into();
        assert!(q.args().is_err());
    }
    #[test]
    fn rates_are_in_millions() {
        let mut q = Query {
            zone: "local".into(),
            ..Default::default()
        };
        q.rates.insert("demo".into(), [Some(5.), Some(0.), None]);
        let args = q.args().unwrap();
        assert!(args.offline);
        let rate = &args.pricing_overrides["demo"];
        assert_eq!(rate.input_cost_per_token, Some(0.000005));
        assert_eq!(rate.cache_read_input_token_cost, Some(0.));
        assert_eq!(rate.output_cost_per_token, None);
    }
    #[test]
    fn filtered_trends_do_not_double_count() {
        let a = Stats {
            total: 7,
            ..Default::default()
        };
        let r = Report {
            rows: ["2025-12-31", "2026-01-01"]
                .map(|key| Row {
                    key: key.into(),
                    source: "codex",
                    stats: Stats {
                        total: 14,
                        ..Default::default()
                    },
                    models: BTreeMap::from([("a".into(), a), ("b".into(), a)]),
                    ..Default::default()
                })
                .into(),
            ..Default::default()
        };
        assert_eq!(r.view("a", "", 1, false).trend["2026-W01"].total, 14);
        assert_eq!(r.view("", "", 2, false).trend.len(), 2);
        assert_eq!(r.view("", "CODEX", 0, true).total.total, 28);
        assert_eq!(r.view("", "2025", 0, true).records.len(), 1);
        assert!(r.view("c", "", 0, true).records.is_empty());
    }
    #[test]
    fn intervals_share_one_snapshot() {
        let stats = Stats {
            total: 7,
            usd: 0.5,
            ..Default::default()
        };
        let mut r = Report {
            rows: [
                "2026-11-01 01:00 -04:00",
                "2026-11-01 01:00 -05:00",
                "2026-12-01 00:00 -05:00",
            ]
            .map(|key| Row {
                source: "codex",
                key: key.into(),
                stats,
                models: BTreeMap::from([("a".into(), stats)]),
                ..Default::default()
            })
            .into(),
            ..Default::default()
        };
        r.index_hours();
        for bucket in [0, 1, 2, 3, 0, 3] {
            let v = r.view("a", "", bucket, false);
            assert_eq!(v.records.len(), if bucket == 3 { 3 } else { 2 });
            assert_eq!(v.total.total, 21);
            assert_eq!(v.total.usd, 1.5);
            assert_eq!(v.hourly, bucket == 3);
        }
        assert_eq!(r.view("", "", 0, false).trend["2026-11-01"].total, 14);
    }
    #[test]
    fn missing_price_and_decreasing_counters() {
        let old = Stats {
            total: 9,
            missing: true,
            ..Default::default()
        };
        assert_eq!(old.cost(), "N/A");
        assert_eq!(Stats::default().cost(), "$0.0000");
        assert!(Stats::default().delta(old).is_none());
        assert_eq!(old.delta(old).unwrap().total, 0);
    }
    #[test]
    fn csv_quotes_and_neutralizes_formulas() {
        assert_eq!(csv(" =1"), "\"' =1\"");
        assert_eq!(csv("a,\"b"), "\"a,\"\"b\"");
    }
}
