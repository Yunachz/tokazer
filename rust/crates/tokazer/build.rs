#[path = "src/providers.rs"]
mod providers;

fn main() {
    use std::{env, fs, path::PathBuf};
    println!("cargo:rerun-if-changed=src/providers.rs");
    let mut groups = std::collections::BTreeMap::<_, std::collections::BTreeSet<_>>::new();
    let mut keys = std::collections::BTreeSet::new();
    let models = "../ccusage-pricing-snapshots/src/models-dev-pricing.json";
    println!("cargo:rerun-if-env-changed=CCUSAGE_PRICING_JSON_PATH");
    for path in [
        Some(models.to_owned()),
        env::var("CCUSAGE_PRICING_JSON_PATH").ok(),
    ]
    .into_iter()
    .flatten()
    {
        println!("cargo:rerun-if-changed={path}");
        let data: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        for (id, row) in data.as_object().unwrap() {
            if row.get("cost").is_some() || row.get("input_cost_per_token").is_some() {
                keys.insert(id.to_owned());
                let provider = row
                    .get("provider")
                    .or_else(|| row.get("litellm_provider"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if let Some(source) =
                    providers::source(provider).or_else(|| providers::source(id.split('/').next()?))
                {
                    groups
                        .entry(source)
                        .or_default()
                        .insert(id.to_ascii_lowercase());
                }
            }
        }
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("sources.json"),
        serde_json::to_vec(&groups).unwrap(),
    )
    .unwrap();
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("models.txt"),
        keys.into_iter().collect::<Vec<_>>().join("\n"),
    )
    .unwrap();
    if cfg!(windows) {
        println!("cargo:rerun-if-changed=Tokazer.ico");
        winresource::WindowsResource::new()
            .set_icon("Tokazer.ico")
            .set("ProductName", "Tokazer")
            .set("FileDescription", "Tokazer • Token analytics")
            .compile()
            .expect("compile Windows application resources");
    }
}
