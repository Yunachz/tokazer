// Named catalogs shared by the bundled snapshot and manual updates.
pub(crate) fn source(provider: &str) -> Option<&'static str> {
    match provider {
        "opencode" | "opencode-go" => Some("opencode"),
        "github-copilot" | "github_copilot" => Some("copilot"),
        "kilo" => Some("kilo"),
        "cline-pass" => Some("cline"),
        _ => None,
    }
}
