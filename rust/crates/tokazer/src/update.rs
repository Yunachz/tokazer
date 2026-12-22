use ccusage_core::PricingMap;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    time::Duration,
};

const LITE: &str =
    "https://raw.githubusercontent.com/BerriAI/litellm/main/model_prices_and_context_window.json";
const MODELS: &str = "https://models.dev/api.json";
const LIMIT: u64 = 16 * 1024 * 1024;
const INVALID: &str = "Incomplete or invalid pricing data.";
const SAVE: &str = "Cannot save pricing. Move Tokazer to a writable folder.";
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    version: u8,
    updated: i64,
    lite: String,
    models: String,
}

type SourceModels = std::collections::BTreeMap<&'static str, std::collections::BTreeSet<String>>;

pub(super) fn bundled_sources() -> &'static SourceModels {
    static GROUPS: std::sync::OnceLock<SourceModels> = std::sync::OnceLock::new();
    GROUPS.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/sources.json")))
            .expect("build-generated source index")
    })
}

pub(super) struct Catalog {
    pub source_models: SourceModels,
    pub map: Arc<PricingMap>,
    pub names: String,
    pub date: String,
}

fn bounded(reader: impl Read, limit: u64) -> Result<String> {
    let mut body = String::new();
    reader
        .take(limit + 1)
        .read_to_string(&mut body)
        .map_err(|_| INVALID)?;
    if body.len() as u64 > limit {
        return Err(INVALID);
    }
    Ok(body)
}

fn path() -> Result<PathBuf> {
    let exe = std::env::current_exe().map_err(|_| SAVE)?;
    Ok(exe.with_file_name("tokazer-pricing.json"))
}

fn normalize(text: &str, lite: bool, index: &mut SourceModels) -> Result<String> {
    use serde_json::Value;
    if text.len() as u64 > LIMIT {
        return Err(INVALID);
    }
    let mut value: Value = serde_json::from_str(text).map_err(|_| INVALID)?;
    let entries = value.as_object_mut().ok_or(INVALID)?;
    if lite {
        entries.remove("sample_spec");
    }
    let mut count = 0;
    for (key, row) in entries {
        if key.len() > 512 || key.chars().any(char::is_control) {
            return Err(INVALID);
        }
        if lite {
            let fields = row.as_object_mut().ok_or(INVALID)?;
            fields.retain(|k, _| {
                k.contains("cost_per_token")
                    || k.contains("token_cost")
                    || matches!(
                        k.as_str(),
                        "max_input_tokens" | "litellm_provider" | "provider_specific_entry"
                    )
            });
            let provider = fields
                .get("litellm_provider")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if let Some(source) = crate::providers::source(provider)
                .or_else(|| crate::providers::source(key.split('/').next()?))
            {
                index
                    .entry(source)
                    .or_default()
                    .insert(key.to_ascii_lowercase());
            }
            if let Some(speed) = fields.get("provider_specific_entry") {
                for field in ["fast", "flex"] {
                    if !speed[field].is_null()
                        && !speed[field]
                            .as_f64()
                            .is_some_and(|x| (0.0..=1000.).contains(&x))
                    {
                        return Err(INVALID);
                    }
                }
            }
            count += 1;
            for (field, v) in row.as_object().ok_or(INVALID)? {
                if (field.contains("cost_per_token") || field.contains("token_cost"))
                    && !v.is_null()
                    && !v.as_f64().is_some_and(|x| (0.0..=1.0).contains(&x))
                {
                    return Err(INVALID);
                }
            }
        } else {
            if key.len() > 128 {
                return Err(INVALID);
            }
            row.as_object_mut()
                .ok_or(INVALID)?
                .retain(|k, _| matches!(k.as_str(), "models" | "id"));
            if row["id"].as_str().is_some_and(|id| id.len() > 128) {
                return Err(INVALID);
            }
            let models = row["models"].as_object_mut().ok_or(INVALID)?;
            count += models.len();
            for (id, model) in models {
                if id.len() > 512 || model["id"].as_str().is_some_and(|s| s.len() > 512) {
                    return Err(INVALID);
                }
                model.as_object_mut().ok_or(INVALID)?.retain(|k, _| {
                    matches!(
                        k.as_str(),
                        "id" | "cost" | "modalities" | "limit" | "exactOnly"
                    )
                });
                // Keep provider membership for agents with a named models.dev catalog.
                let source = crate::providers::source(key);
                if let Some(source) = source {
                    let name = model["id"].as_str().filter(|s| !s.is_empty()).unwrap_or(id);
                    index
                        .entry(source)
                        .or_default()
                        .insert(name.to_ascii_lowercase());
                }
                let cost = &model["cost"];
                for tier in
                    std::iter::once(cost).chain(cost["tiers"].as_array().into_iter().flatten())
                {
                    for field in ["input", "output", "cache_read", "cache_write"] {
                        let rate = &tier[field];
                        if !rate.is_null()
                            && !rate.as_f64().is_some_and(|x| (0.0..=1e6).contains(&x))
                        {
                            return Err(INVALID);
                        }
                    }
                }
            }
        }
        if count > 50000 {
            return Err(INVALID);
        }
    }
    serde_json::to_string(&value).map_err(|_| INVALID)
}

impl Snapshot {
    fn catalog(&mut self) -> Result<Catalog> {
        if self.version != 1 {
            return Err(INVALID);
        }
        let date = jiff::Timestamp::from_second(self.updated)
            .map_err(|_| INVALID)?
            .strftime("%Y-%m-%d %H:%M UTC")
            .to_string();
        let mut source_models = SourceModels::new();
        self.lite = normalize(&self.lite, true, &mut source_models)?;
        self.models = normalize(&self.models, false, &mut source_models)?;
        let (map, names) = PricingMap::from_catalogs(&self.lite, &self.models).ok_or(INVALID)?;
        Ok(Catalog {
            source_models,
            map: Arc::new(map),
            names,
            date,
        })
    }
}

fn read(path: &Path) -> Result<Option<Catalog>> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Ok(meta) if meta.is_file() => (),
        _ => return Err(INVALID),
    }
    let json = bounded(fs::File::open(path).map_err(|_| INVALID)?, 3 * LIMIT)?;
    let mut data: Snapshot = serde_json::from_str(&json).map_err(|_| INVALID)?;
    drop(json);
    data.catalog().map(Some)
}

fn replace(path: &Path, mut get: impl FnMut(&'static str) -> Result<String>) -> Result<Catalog> {
    let mut data = Snapshot {
        version: 1,
        lite: get(LITE)?,
        models: get(MODELS)?,
        updated: jiff::Timestamp::now().as_second(),
    };
    let catalog = data.catalog()?;
    let bytes = serde_json::to_vec(&data).map_err(|_| INVALID)?;
    if bytes.len() as u64 > 3 * LIMIT {
        return Err(INVALID);
    }
    if path.symlink_metadata().is_ok_and(|m| !m.is_file()) {
        return Err(SAVE);
    }
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or(SAVE)?).map_err(|_| SAVE)?;
    io::Write::write_all(&mut tmp, &bytes).map_err(|_| SAVE)?;
    tmp.as_file().sync_all().map_err(|_| SAVE)?;
    tmp.persist(path).map_err(|_| SAVE)?;
    Ok(catalog)
}

fn download(path: &Path) -> Result<Catalog> {
    // The portable MSVC build uses the ring backend.
    // Only public catalogs are requested. This backend lacks post-quantum key exchange.
    #[expect(
        deprecated,
        reason = "rustls 0.23 ring provider for the portable build"
    )]
    let tls = ureq::tls::TlsConfig::builder()
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    let agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .proxy(None)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .new_agent();
    replace(path, |url| {
        let error = if url == LITE {
            "Could not download LiteLLM pricing."
        } else {
            "Could not download models.dev pricing."
        };
        let response = agent
            .get(url)
            .header("Accept", "application/json")
            .call()
            .map_err(|_| error)?;
        if response.status() != 200 {
            return Err(error);
        }
        bounded(response.into_body().into_reader(), LIMIT)
    })
}

#[derive(Default)]
pub(super) struct Updates {
    pub catalog: Option<Catalog>,
    pub message: &'static str,
    pending: Option<mpsc::Receiver<Result<Catalog>>>,
}

impl Updates {
    pub(super) fn local() -> Self {
        match path().and_then(|p| read(&p)) {
            Ok(catalog) => Self {
                catalog,
                ..Self::default()
            },
            Err(_) => Self {
                message: "Saved pricing unavailable. Using bundled rates.",
                ..Self::default()
            },
        }
    }
    pub(super) fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub(super) fn start(&mut self, ctx: eframe::egui::Context) {
        if self.busy() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.message = "";
        std::thread::spawn(move || {
            let _ = tx.send(path().and_then(|p| download(&p)));
            ctx.request_repaint();
        });
    }
    pub(super) fn poll(&mut self) -> bool {
        let Some(rx) = &self.pending else {
            return false;
        };
        let result = match rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(_) => Err("Update interrupted."),
        };
        self.pending = None;
        match result {
            Ok(catalog) => {
                self.catalog = Some(catalog);
                self.message = "";
                true
            }
            Err(msg) => {
                self.message = msg;
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn feeds() -> (String, String) {
        let mut lite = serde_json::json!({});
        let mut models = serde_json::json!({"openai":{"id":"openai","models":{}}});
        for i in 0..150 {
            lite[format!("gpt-demo-{i}")] = serde_json::json!({"litellm_provider":"openai","input_cost_per_token":0.000002,"output_cost_per_token":0.000003});
            models["openai"]["models"][format!("gpt-demo-{}", i + 50)] =
                serde_json::json!({"cost":{"input":10,"output":20}});
        }
        (lite.to_string(), models.to_string())
    }

    #[test]
    fn one_pair_per_update_preserves_priority_and_last_good_file() {
        crate::report::snapshots();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("prices.json");
        assert!(read(&file).unwrap().is_none());
        let (lite, models) = feeds();
        let mut calls = Vec::new();
        let catalog = replace(&file, |url| {
            calls.push(url);
            Ok(if url == LITE {
                lite.clone()
            } else {
                models.clone()
            })
        })
        .unwrap();
        assert_eq!(calls, [LITE, MODELS]);
        let key = "gpt-demo-90";
        assert_eq!(catalog.names.lines().filter(|&s| s == key).count(), 1);
        assert_eq!(catalog.map.find(key).unwrap().input, 2e-6);
        assert!((catalog.map.find("gpt-demo-180").unwrap().input - 1e-5).abs() < 1e-12);
        let mut q = crate::report::Query {
            ids: vec!["codex"],
            zone: "UTC".into(),
            ..Default::default()
        };
        q.rates.insert(key.into(), [Some(5.), None, None]);
        let map = catalog
            .map
            .with_user_overrides(q.args().unwrap().pricing_overrides.iter());
        assert_eq!(map.find(key).unwrap().input, 5e-6);
        let old = fs::read(&file).unwrap();
        assert!(
            replace(&file, |url| if url == LITE {
                Ok(lite.clone())
            } else {
                Err("offline")
            })
            .is_err()
        );
        assert!(
            replace(&file, |url| Ok(if url == LITE {
                lite.clone()
            } else {
                "{}".into()
            }))
            .is_err()
        );
        assert_eq!(fs::read(&file).unwrap(), old);
        assert_eq!(read(&file).unwrap().unwrap().names, catalog.names);
        replace(&file, |url| {
            Ok(if url == LITE {
                lite.clone()
            } else {
                models.clone()
            })
        })
        .unwrap();
        fs::write(&file, b"bad").unwrap();
        assert!(read(&file).is_err());
    }

    #[test]
    fn limits_and_rates() {
        assert!(bounded(&b"hello"[..], 4).is_err());
        assert!(
            normalize(
                r#"{"m":{"input_cost_per_token":-1}}"#,
                true,
                &mut SourceModels::new()
            )
            .is_err()
        );
        assert!(
            normalize(
                r#"{"p":{"models":{"m":{"cost":{"input":-1}}}}}"#,
                false,
                &mut SourceModels::new()
            )
            .is_err()
        );
    }

    #[test]
    #[ignore = "requires a local tokazer-pricing.json fixture"]
    fn local_catalog_sources() {
        crate::report::snapshots();
        let mut app = crate::App::new(&eframe::egui::Context::default());
        app.updates.catalog = read(Path::new(
            &std::env::var_os("TOKAZER_TEST_CATALOG").unwrap(),
        ))
        .unwrap();
        assert!(app.updates.catalog.is_some());
        app.check_source_lists();
    }

    #[test]
    #[ignore = "manual HTTPS check only"]
    fn manual_catalog_check() {
        crate::report::snapshots();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("prices.json");
        let catalog = download(&file).unwrap();
        println!(
            "{} unique IDs, {} bytes",
            catalog.names.lines().count(),
            file.metadata().unwrap().len()
        );
        assert_eq!(catalog.names, read(&file).unwrap().unwrap().names);
    }
}
