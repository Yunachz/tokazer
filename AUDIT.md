# Auditing Tokazer v0.1.1

This guide covers the Windows x64 desktop app. The release ZIP contains the executable, a user guide and two license files. GitHub provides the source tree separately at the release tag. You can read it and build your own executable without running the published one.

## Verify a download

Use the ZIP and matching `.sha256` file from the same build. In a new folder containing just those files, run PowerShell 7.

```powershell
$base = 'Tokazer-v0.1.1-windows-x64'
$lines = Get-Content "$base.sha256"
if ((Get-FileHash "$base.zip" -Algorithm SHA256).Hash -ne ($lines[0] -split '\s+')[0]) {
    throw 'ZIP checksum mismatch'
}
Expand-Archive -LiteralPath "$base.zip" -DestinationPath $base -ErrorAction Stop
if ((Get-FileHash "$base/Tokazer.exe" -Algorithm SHA256).Hash -ne ($lines[1] -split '\s+')[0]) {
    throw 'Executable checksum mismatch'
}
Get-AuthenticodeSignature "$base/Tokazer.exe" | Select-Object Status
```

The checksum identifies the bytes published with this release. It cannot establish that the program is safe or that a trusted party built it. This release is unsigned. You can scan the extracted folder using Windows Security and review the source before running it. Treat unexpected files or a checksum mismatch as a reason to stop.

## Follow the data

| Question | Where to look |
| --- | --- |
| What starts with the window? | [main.rs](rust/crates/tokazer/src/main.rs) creates the native window, initializes embedded prices and manages worker and watcher lifetimes. |
| What reads local history? | [report.rs](rust/crates/tokazer/src/report.rs) sets offline mode. [selected_rows](rust/crates/ccusage-adapter-all/src/loader.rs) checks selection before discovery. The Codex hourly path enters [source.rs](rust/adapters/codex/src/source.rs). |
| When does monitoring start? | [screens.rs](rust/crates/tokazer/src/screens.rs) handles consent. [live.rs](rust/crates/tokazer/src/live.rs) watches local file changes. Stop monitoring or close the window to drop the watcher. |
| When does Tokazer connect? | [update.rs](rust/crates/tokazer/src/update.rs) fetches two fixed public catalogs over HTTPS only on a Settings button press. Check the limits, redirect policy, validation and same-directory replacement. A failed first request stops the update. |
| What data can leave the app? | [report.rs](rust/crates/tokazer/src/report.rs) writes user-selected CSV and JSON exports. [screens.rs](rust/crates/tokazer/src/screens.rs) handles copying IDs to the clipboard and opening GitHub in the default browser. These actions can expose private identifiers. |
| What is built? | [Cargo.toml](rust/crates/tokazer/Cargo.toml) defines the desktop binary and dependencies. The ccusage-cli library supplies shared argument types. No ccusage CLI process, telemetry service or background installer is shipped. |

## Build and inspect the dependency graph

Review [build-tokazer.ps1](build-tokazer.ps1), [tokazer-cargo.ps1](tokazer-cargo.ps1), [Cargo.lock](rust/Cargo.lock) and the Rust build scripts before running them. Building can execute third-party code. Use a separate test account or VM without personal logs if you prefer.

Use Windows x64, PowerShell 7, Git, Rust Stable for MSVC, Visual Studio C++ Build Tools and the Windows SDK. The release builder used Rust 1.100.1. From the tagged checkout run

```powershell
./build-tokazer.ps1
./tokazer-cargo.ps1 tree --locked --offline --target x86_64-pc-windows-msvc -p tokazer --edges 'normal,build'
./build-tokazer.ps1 -Offline
```

The first build may contact the Rust distribution service, crates.io and GitHub. The [pricing URL](pricing-url.txt) pins a LiteLLM revision. The build verifies its SHA-256 before embedding the data alongside the [pricing snapshots](rust/crates/ccusage-pricing-snapshots). Runtime price lookup uses the local cache or bundled data. The source also contains optional build features and shared upstream code. Inspect the enabled dependency tree in addition to searching for network-related strings.

The build outputs are in `dist`. Compiler, linker, SDK, package timestamps and environment differences can change the hashes of local builds. We do not claim bit-for-bit reproducibility.

## Observe runtime behavior

1. In a clean Windows test environment, disconnect the network and point `CODEX_HOME` at a disposable folder with synthetic Codex sessions. Start Tokazer, choose **All time** and refresh.
2. Compare the report with your fixture, change intervals and export to a temporary folder. Turn on Live Monitoring explicitly, add a synthetic event, then stop monitoring.
3. To check for attempted connections, observe the process with a network trace throughout a separate test run. Include launch, refresh, monitoring, export and exit. Opening the repository link deliberately launches a browser.
4. Check process exit and inspect the test folders for unexpected changes. A short observation without connections cannot rule out every behavior.

The release tests covered synthetic Codex data. Other adapters have not been independently validated for this desktop release. Please report unexpected behavior with reproduction steps and sanitized evidence. Do not publish real session files, credentials or unredacted exports.


## Optional online check

Run the following from the project root after the first build. This test makes real requests and saves the result in a temporary directory. Normal tests skip it.

```powershell
$env:CCUSAGE_PRICING_JSON_PATH = (Resolve-Path .cache/litellm.json).Path
./tokazer-cargo.ps1 test --locked --offline --release -p tokazer --bin Tokazer --target x86_64-pc-windows-msvc manual_catalog_check '--' --ignored --nocapture
```
