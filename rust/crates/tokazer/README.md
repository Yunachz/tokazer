# Tokazer 0.1.2 for Windows x64

Explore coding agent usage and estimate API costs from local logs. Tokazer is a portable desktop app built on [ccusage](https://github.com/ccusage/ccusage).

## Start here

1. Extract the ZIP. Open **Tokazer.exe** on 64-bit Windows with a working OpenGL graphics driver. You do not need an installer, a separate DLL pack, Rust or Node.js.
2. Click **Refresh** to read the last 14 days of Codex activity. If the report is empty, choose **All time** and check for JSONL or ZST session files under `CODEX_HOME` or the default `%USERPROFILE%\.codex` folder.
3. Select **Today** and **Hourly** to inspect today’s activity. Select a metric above the chart to switch between tokens and estimated cost. Hover over a point or focus the chart and use the arrow keys.

To move Tokazer, close the app and copy the extracted folder. The app reads logs available on the destination computer. Settings and rate overrides expire when you close the window.

## Explore a report

- **Overview** lets you filter by model, date range and time zone. The chart shows only periods with reported activity. Weeks start on Monday. Hourly combines timestamped usage across sources. Droid, Goose and Hermes store session totals, so these appear only at daily or coarser intervals and in Sessions. Other records without event times are also excluded from Hourly. Switch intervals in memory and click **Refresh** to load new data.
- **Sessions** lets you search and sort by activity, tokens, cost or model. Select a row for details. **Copy ID** copies the full identifier. Click outside the dialog, press Escape or choose **Close** to dismiss it.
- **Sources** controls which logs Tokazer reads. Change the selection and click **Apply & refresh**. All 20 adapters were tested with synthetic data. Check each source for skipped or unavailable data.
- **Export** saves filtered records as CSV or JSON. Hourly exports contain hourly rows. Weekly and monthly views export daily rows. Session exports include identifiers and activity times. Review them before sharing.

## Monitor new activity

Open **Live Monitoring** and select **Allow and start**. Tokazer establishes a baseline for the applied sources and listens for local changes. The chart shows when Tokazer observed a change. Activity lists the agent and model. Logs dated before the start are excluded from event counts. The first reading of each session counter is a baseline. Only subsequent increases count. After a counter reset, activity can be understated until the previous value is exceeded.

Restart monitoring after a missing folder becomes available. A partial source resumes after a clean read. Use Refresh to reconcile historical totals. [Coverage and limits](https://github.com/Yunachz/tokazer/blob/v0.1.2/AUDIT.md#coverage-and-limits)

Monitoring continues across tabs. Turn off the **Monitor** switch, change the applied report sources or model filter, or exit Tokazer to stop. Closing the window ends the process.

## Understand cost estimates

Cached input and uncached input are separate. Reasoning tokens are included in output. The app uses bundled LiteLLM and models.dev pricing with no automatic downloads. USD estimates may differ from your bill. Missing rates can produce **N/A** or partial totals. Check the `missing` flag in JSON.

In **Model pricing**, choose a source or search the **Full catalog**. Enter USD per million tokens and select **Apply rates**. Blank fields inherit catalog rates. Overrides apply across sources for the same model ID. A running monitor keeps its original rates. Context tiers and cache writes can affect the final estimate.

## Browse model prices

**Model pricing** lists all 20 agents independently of the sources selected for reports. Choosing an agent here reads no logs. Models with token counts come from the loaded report. **Catalog** entries are suggestions based on provider listings or model families. They do not guarantee agent compatibility. Multi-provider agents without a known family use the shared catalog. **Full catalog** shows every ID immediately and supports search.

## Update pricing

Open **Settings** and click **Update pricing** to fetch [LiteLLM](https://raw.githubusercontent.com/BerriAI/litellm/main/model_prices_and_context_window.json) and [models.dev](https://models.dev/api.json) once. There are no automatic update checks. The hosts can see your IP address. Requests contain no session data, model selection, custom rates or account credentials.

Tokazer uses LiteLLM as the primary catalog and models.dev for fallback prices and missing context tiers. Each model ID appears once in catalog search. Provider-specific IDs can have different prices. Custom rates take priority. Running monitors retain their starting rates until restarted.

The app replaces `tokazer-pricing.json` beside the executable only after both catalogs pass validation. Keep the folder writable and copy this file with the EXE to carry updated prices. A failed update keeps the previous rates. Close Tokazer and remove the file to restore bundled pricing. Startup reads the file locally and falls back to bundled rates if it is invalid.

## Privacy and license

Tokazer processes reports locally and sends no telemetry. The GitHub link in **Settings** opens the project in your browser.

[Project and updates](https://github.com/Yunachz/tokazer/releases) · [Source code](https://github.com/Yunachz/tokazer)

MIT. Copyright (c) 2025 ryoppippi for ccusage and (c) 2026 Yunachz for Tokazer contributions. Keep LICENSE and THIRD-PARTY.txt with the application when sharing it.
