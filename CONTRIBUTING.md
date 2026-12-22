# Contributing to Tokazer

Fork the repository, create a branch from main and open a pull request against Yunachz/tokazer. Include the problem, the change and how you checked it. For UI changes, include screenshots with synthetic data and check both Light and Mocha at a compact window size.

## Local development

Follow the [build instructions](README.md#build-from-source) first. The project uses Rust Stable. From the repository root, run the desktop tests after the initial build.

```powershell
$env:CCUSAGE_PRICING_JSON_PATH = (Resolve-Path .cache/litellm.json).Path
$env:CARGO_PROFILE_RELEASE_LTO = 'off'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '12'
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '2'
./tokazer-cargo.ps1 test --locked --offline --release -p tokazer --bin Tokazer --target x86_64-pc-windows-msvc
rustfmt +stable --edition 2024 --check rust/crates/tokazer/src/main.rs
```

- Keep UI behavior in [the desktop crate](rust/crates/tokazer/src), source parsing in [the adapters](rust/adapters) and shared accounting in [the core](rust/crates/ccusage-core).
- Keep analytics local, read-only and free of telemetry. Avoid reading unselected sources. Require explicit consent for monitoring and user action for exports.
- Add a regression test with synthetic inputs. Keep credential files, real usage logs, personal paths, compiled outputs and Cargo caches out of commits.
- Document changes to token accounting, price estimates and export schemas. Update [the audit guide](AUDIT.md) when data handling changes.
- Keep MIT notices and third-party attributions with redistributed code and assets.

Contributions are covered by the [MIT license](LICENSE).
