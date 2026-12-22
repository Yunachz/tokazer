fn main() {
    use std::{env, fs, path::PathBuf};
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
            }
        }
    }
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
