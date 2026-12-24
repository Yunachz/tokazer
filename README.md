<p align="center"><img src=".github/tokazer/icon.svg" width="72" height="72" alt=""></p>
<h1 align="center">Tokazer</h1>
<p align="center">
  <a href="https://github.com/Yunachz/tokazer/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Yunachz/tokazer?logo=github&amp;color=5865D8"></a>
  <a href="https://github.com/Yunachz/tokazer/releases"><img alt="Total release asset downloads" src="https://img.shields.io/github/downloads/Yunachz/tokazer/total?color=138578"></a>
  <a href="#quick-start"><img alt="Windows x64 portable" src="https://img.shields.io/badge/Windows-x64%20portable-2576B9"></a>
  <a href="#build-from-source"><img alt="Rust stable" src="https://img.shields.io/badge/Rust-stable-B55335?logo=rust"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/github/license/Yunachz/tokazer?color=8356B2"></a>
</p>
<p align="center">Track coding agent tokens and estimated API costs on Windows, down to a single session.</p>
<p align="center">
  <a href="https://github.com/Yunachz/tokazer/releases/download/v0.1.2/Tokazer-v0.1.2-windows-x64.zip"><strong>Download v0.1.2 for Windows x64</strong></a> &nbsp;&middot;&nbsp;
  <a href="#quick-start">Quick start</a> &nbsp;&middot;&nbsp;
  <a href="#features">Features</a> &nbsp;&middot;&nbsp;
  <a href="#agent-sources">Sources</a> &nbsp;&middot;&nbsp;
  <a href="AUDIT.md">Verify the download</a> &nbsp;&middot;&nbsp;
  <a href="#build-from-source">Build from source</a>
</p>

![Tokazer Overview showing a 14-day token chart and estimated API cost](.github/tokazer/overview.png)

*Sample Codex data. Select any metric above the chart to see its history.*

Tokazer is a native Windows dashboard built on [ccusage](https://github.com/ccusage/ccusage). It reads local coding agent logs and estimates API costs without an account, an API key or a running server.

**New in [v0.1.2](https://github.com/Yunachz/tokazer/releases/tag/v0.1.2)** &middot; Monitor any combination of the 20 sources. Compare hourly usage and export timestamped records from multiple agents. [See what changed](CHANGELOG.md).

## Features

| Feature | What you can do |
| --- | --- |
| 📊 **Usage trends** | Compare tokens and estimated costs by model or source. Switch between hourly, daily, weekly and monthly views in memory. |
| 🔎 **Session details** | Find a session by ID or model, sort by cost and inspect cached input, output and reasoning tokens. |
| 🗂️ **[20 agent sources](#agent-sources)** | Choose which local logs to read and compare several agents in one report. |
| 📡 **Live Monitoring** | Watch selected sources across tabs and see the agent and model for each update. Start with **Allow and start** and stop with the **Monitor** switch. |
| 🏷️ **[Model pricing](#browse-model-prices)** | Browse prices by agent, search the full catalog or try your own rates per million tokens. |
| 🔄 **[Manual price updates](#update-pricing)** | Refresh LiteLLM and models.dev together from **Settings** when you choose. |
| 📥 **CSV and JSON exports** | Save a filtered report for a spreadsheet or your own analysis. |
| 🌗 **Light and Mocha themes** | Switch between light and dark views from the sidebar. |
| 🔒 **[Local processing](#privacy-and-portability)** | Run from a portable folder and analyze logs offline. Tokazer sends no telemetry. |

## Quick start

1. Download the [portable ZIP](https://github.com/Yunachz/tokazer/releases/download/v0.1.2/Tokazer-v0.1.2-windows-x64.zip). To verify it, download the [SHA-256 checksums](https://github.com/Yunachz/tokazer/releases/download/v0.1.2/Tokazer-v0.1.2-windows-x64.sha256) and follow the [verification steps](AUDIT.md#verify-a-download).
2. Extract the ZIP to a folder you can move. Run **Tokazer.exe** on 64-bit Windows with an OpenGL-capable graphics driver.
3. Click **Refresh**. Tokazer starts with Codex and the last 14 days. Choose **Today** and **Hourly** to see when usage peaked today.

No installer, separate DLL download, Node.js or Rust toolchain is needed to run the app.

### Find the cause of a spike

Select **Est. API (USD)** to locate a costly day. Narrow the date range, then compare **Usage by &rarr; Model** with the token totals. A model can account for most of the tokens but a smaller share of the cost when much of its input is cached. Open **Sessions**, sort by **Cost** and select a row to see its breakdown.

<details>
<summary>Session details in the Mocha theme</summary>

![A synthetic Codex session with total tokens, cache reads, output and estimated cost](.github/tokazer/session.png)

</details>

## Agent sources

Open **Sources**, select the agents you want to include and click **Apply & refresh**. Changing the selection stops live monitoring.

![Tokazer Sources showing 20 coding agents with individual switches, a search field and bulk selection controls](.github/tokazer/sources.png)

<details>
<summary>All 20 agents and their Rust adapters</summary>

[Amp](rust/adapters/amp) &middot; [Antigravity](rust/adapters/antigravity) &middot; [Claude Code](rust/adapters/claude) &middot; [Cline](rust/adapters/cline) &middot; [Codebuff](rust/adapters/codebuff)

[Codex](rust/adapters/codex) &middot; [DeepSeek Harness](rust/adapters/dsh) &middot; [Droid](rust/adapters/droid) &middot; [Gemini CLI](rust/adapters/gemini) &middot; [GitHub Copilot CLI](rust/adapters/copilot)

[Goose](rust/adapters/goose) &middot; [Grok](rust/adapters/grok) &middot; [Hermes](rust/adapters/hermes) &middot; [Kilo](rust/adapters/kilo) &middot; [Kimi](rust/adapters/kimi)

[OpenClaw](rust/adapters/openclaw) &middot; [OpenCode](rust/adapters/opencode) &middot; [pi-agent](rust/adapters/pi) &middot; [Qwen](rust/adapters/qwen) &middot; [ZCode](rust/adapters/zcode)

</details>

**Codex** is selected initially. All 20 sources support reports and monitoring. The [synthetic test matrix](rust/crates/tokazer/src/live/tests.rs) covers all 20 without using private logs.

### Which records have an hour?

The [17 event sources](AUDIT.md#coverage-and-limits) can contribute to the same hourly chart. Droid, Goose and Hermes provide session totals. Their totals stay in daily, weekly, monthly and session reports. Hourly excludes them and identifies sources with incomplete time data. A smaller hourly total can therefore be expected.

**Live Monitoring** starts with a baseline of existing logs. The chart shows observation time. New timestamped events must be dated at or after monitoring started. For session counters the first reading establishes a baseline, including for newly discovered sessions. Only later increases count. Check **Sources** if a folder is unavailable, then restart monitoring once it exists.

## How Tokazer counts usage

- **Tokens.** Cached input is separate from uncached input. Reasoning is included in output. Adding it again would inflate the total.
- **Time.** The chart shows periods with reported activity. Gaps in the logs do not appear as zeroes. Weeks start on Monday.
- **Cost.** USD estimates use bundled LiteLLM and models.dev pricing. They can differ from your bill. Missing rates can produce partial totals or **N/A**. Manual updates are available in Settings.
- **Exports.** Save filtered results as CSV or JSON. Hourly exports contain hourly rows. Weekly and monthly charts export the underlying daily rows. Sessions exports contain session records.

<details>
<summary>Compare catalog rates and session-only overrides</summary>

![Model pricing with a source filter, catalog rates and a report estimate](.github/tokazer/pricing.png)

Overrides apply to the same model ID across sources until you exit. A running monitor keeps the rates it started with.

</details>

## Browse model prices

In **Model pricing**, pick an agent to see the models from its report first. You can browse any agent without enabling it in **Sources**.

- **Token counts** show actual usage in the loaded report.
- **Catalog** marks suggestions from provider listings or model families. Check your agent for availability.
- **Shared models** appear for multi-provider agents when no model family is known.
- **Full catalog** lets you scroll or search every model ID without loading a report.

## Update pricing

Open **Settings** and click **Update pricing** to fetch [LiteLLM](https://raw.githubusercontent.com/BerriAI/litellm/main/model_prices_and_context_window.json) and [models.dev](https://models.dev/api.json) once. There are no automatic update checks. The hosts can see your IP address. Requests contain no session data, model selection, custom rates or account credentials.

Tokazer uses LiteLLM as the primary catalog and models.dev for fallback prices and missing context tiers. Each model ID appears once in catalog search. Provider-specific IDs can have different prices. Custom rates take priority. Running monitors retain their starting rates until restarted.

The app replaces `tokazer-pricing.json` beside the executable only after both catalogs pass validation. Keep the folder writable and copy this file with the EXE to carry updated prices. A failed update keeps the previous rates. Close Tokazer and remove the file to restore bundled pricing. Startup reads the file locally and falls back to bundled rates if it is invalid.

## Privacy and portability

The desktop app processes selected logs locally and sends no telemetry. Monitoring starts off. Once enabled, it continues across tabs until you stop it, change the report sources or model filter, or close the app. Closing the window exits Tokazer.

You can move the extracted folder to another PC. Tokazer reads the logs available there. Your history stays on the original machine unless you move it yourself. Exported reports may contain session IDs and timestamps. Review them before sharing.

**Empty report?** Check the date range and the selected source. For Codex, check `CODEX_HOME` or the default `%USERPROFILE%\.codex` folder for local session logs. Tokazer supports JSONL and compressed ZST files.

## Build from source

Use PowerShell 7, Rust Stable via rustup with the x64 MSVC target, Visual Studio C++ Build Tools and the Windows SDK. From the repository root run

```powershell
./build-tokazer.ps1
```

The first build downloads dependencies and a pinned pricing snapshot. After the cache is populated, run `./build-tokazer.ps1 -Offline`. The build keeps Cargo dependencies in `.cache/cargo-home`, intermediate files in `rust/target` and the portable package in `dist`.

See [CONTRIBUTING.md](CONTRIBUTING.md) for local tests and [AUDIT.md](AUDIT.md) for data access and network behavior.

The desktop application lives in [rust/crates/tokazer](rust/crates/tokazer). The shared Rust libraries and source adapters come from [ccusage](https://github.com/ccusage/ccusage/tree/e7c7bd150e53b876e7a13e2cecc096f0d1417e45). The desktop distribution does not include a ccusage command-line executable or telemetry service.

## Credits and license

Tokazer is based on [ccusage](https://github.com/ccusage/ccusage) by ryoppippi. The [MIT license](LICENSE) covers ccusage &copy; 2025 ryoppippi and Tokazer contributions &copy; 2026 Yunachz. The portable ZIP includes third-party notices in `THIRD-PARTY.txt`. Product and model marks belong to their respective owners.
