# Changelog

## [0.1.3](https://github.com/Yunachz/tokazer/releases/tag/v0.1.3) · 2026-12-31

- Settings → About now shows “MIT · © 2026 Yunachz” and omits the usage engine row. Read MIT license still opens the full license and credits.

## [0.1.2](https://github.com/Yunachz/tokazer/releases/tag/v0.1.2) · 2026-12-24

- Live Monitoring follows the applied selection across all 20 agents. Recent activity shows source and model. Windows file notifications trigger debounced updates for affected sources.
- Hourly charts and CSV/JSON exports combine 17 timestamp-capable adapters. The interface identifies excluded data. Droid, Goose and Hermes contribute session counters to Live and retain their historical reports.
- Overview reuses one in-memory snapshot across intervals. Source and model totals remain distinct when agents share a model. Partial reads preserve healthy reports.
- Claude and OpenCode now use the manually updated pricing catalog for desktop reports alongside other sources. Joint loads keep ccusage mirror deduplication.
- Added [synthetic regression tests](rust/crates/tokazer/src/live/tests.rs) and [coverage notes](AUDIT.md#coverage-and-limits).

## [0.1.1](https://github.com/Yunachz/tokazer/releases/tag/v0.1.1)

- Added manual pricing updates and catalog browsing for all 20 agents.
