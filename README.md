# Sic Bo Pattern Tracker (1xBet + LS Bet)

A lightweight Windows desktop application built with **Tauri v2 (Rust + React/TypeScript)** and **local MySQL** that combines live pattern monitoring, alerting, one-key betting, and scenario-wise statistical history tracking for both **1xBet Mega Sic Bo** and **LS Bet Sic Bo**.

---

## Key Features

- **Unified Dual-Platform Launcher (White Theme)**
  - Opens directly into a clean **Dashboard** where you choose **1xBet** or **LS.Bet**.
  - Selecting a platform displays its overview banner, tracked rules, **Play** launcher, **Clear History** control, overall win/loss summary, and **scenario-wise MySQL history tables** below.
- **Multi-Window Desktop Architecture (Individual Title Bars & Close Controls)**
  - Clicking **Play** launches three independent windows, each with a normal desktop title bar and close button:
    1. **Game Browser (`game`)** — Opens the selected platform's Sic Bo URL with isolated persistent WebView2 profiles (`webview_1x` / `webview_ls`).
    2. **Always-On-Top Tracker Controls (`overlay`)** — Compact white-theme controller with calibration wizard, auto-fill login, chip selector, live counters, and a **↻ Reload Game Link** button that reloads the configured game URL directly (helpful after session re-login).
    3. **Live Detection History (`history`)** — Displays detected alerts and pattern events with the **newest hit on top**.
- **Local MySQL Persistence (`sicbo_tracker`)**
  - Automatically creates the `sicbo_tracker` database, `scenarios` table, and `detection_history` table on startup.
  - Records date, time, platform (`1x` / `ls`), scenario ID, detection details, bet side/chip, and outcome (`WIN`, `LOSS`, or `MISS`).
- **Automatic Bet Detection & Outcome Logging**
  - Detects bets placed via global hotkeys (`+` BIG, `-` SMALL, `Space` Mute) **or** manual mouse clicks on calibrated BIG/SMALL + Chip positions.
  - Prompts immediately for **WIN / LOSS** when a bet is placed; unbet detections are automatically stored as **MISS**.

---

## Supported Platforms

| Platform | Game URL | Roadmap Grid | Chips (LKR) | Click Sequence |
| :--- | :--- | :--- | :--- | :--- |
| **1xBet Mega Sic Bo** (`1x`) | `lk.1x-bet.mobi/en/casino-search?game=56264` | `19 × 6` | `50`, `250`, `500`, `2.5K` | BIG/SMALL box → Chip |
| **LS Bet Sic Bo** (`ls`) | `ls.bet/casino/games/tim-sic-bo-wf` | `18 × 6` | `25`, `100`, `250`, `500`, `1K` | Chip → BIG/SMALL box |

---

## Tracked Scenarios (IDs 1–20)

| ID | Rule | Alert | History |
| :---: | :--- | :---: | :---: |
| **1** | Reserved (Empty slot for future rules) | — | — |
| **2** | **3 Sets of 2-Verticals** (`BB → SS → BB` or `SS → BB → SS`) within 30 min gap | Yes | Yes |
| **3** | **Horizontal Chop 4** (`B-S-B-S` / `S-B-S-B`) | Yes | Yes |
| **4** | **Horizontal Chop 5+ Continuation** (5, 6, 7+ chop) | No | Yes |
| **5** | **Chop Break — 2 Down** (4+ chop breaks with exact 2 vertical cells) | No | Yes |
| **6** | **Chop Break — 3 Down** (4+ chop breaks with exact 3 vertical cells) | No | Yes |
| **7** | **Post-Break Next Column = 1** (column immediately after chop break has height 1) | No | Yes |
| **8** | **Post-Break Next Column = 2** (column immediately after chop break has height 2) | No | Yes |
| **9** | **3 Sets of 3-Verticals** within 30 min gap | Yes | Yes |
| **10** | **4 Sets of 3-Verticals** within 30 min gap | No | Yes |
| **11** | **4 Vertical Streak** (`BBBB` or `SSSS`) | Yes | Yes |
| **12** | **Vertical Streak 5+ Continuation** (5 or 6 vertical cells) | No | Yes |
| **13** | **After Triple (`T`) → 3 Verticals** | Yes | Yes |
| **14** | **After Triple (`T`) → 4 Verticals** | No | Yes |
| **15** | **After Triple (`T`) → 5 Verticals** | No | Yes |
| **16** | **After Triple (`T`) → 6 Verticals** | No | Yes |
| **17** | **Double Triple (`T → T`) Back-to-Back** | Yes | Yes |
| **18** | **4 Single Tokens Between Sets** (`S` singles between `B` sets, or `B` singles between `S` sets) | Yes | Yes |
| **19** | **4 → 3 → 2 Vertical Pattern** (consecutive heights 4, 3, 2 with no gaps) | Yes | Yes |
| **20** | **3 → 4 → 2 Vertical Pattern** (consecutive heights 3, 4, 2 with no gaps) | Yes | Yes |

> **Session / Roadmap Lost Warning**: When scanning is active and the game roadmap disappears (e.g., kicked out to login/home screen) for 5 seconds or receives no updates for 3 minutes, a distinct warning chime plays in the Overlay with a quick **Reload Game** button (not saved to MySQL).

---

## Project Structure

```text
sicbo traker/
├── database/
│   └── schema.sql                  # Reference MySQL schema
├── public/logos/
│   ├── 1x.png                      # 1xBet platform logo
│   └── ls.jpg                      # LS.Bet platform logo
├── src/
│   ├── App.tsx                     # Multi-window view router (dashboard / overlay / history)
│   ├── App.css                     # Clean white-theme styles
│   ├── types/tracker.ts            # Shared TypeScript interfaces & platform metadata
│   └── components/
│       ├── DashboardView.tsx       # Platform picker, hero banner, stats & scenario tables
│       ├── OverlayView.tsx         # Always-on-top controls, calibration & Win/Loss prompt
│       └── HistoryWindowView.tsx   # Live reverse-chronological detection history
└── src-tauri/
    ├── tauri.conf.json             # Tauri v2 window & bundle configuration
    └── src/
        ├── platform.rs             # Platform configs & pixel RGB classifiers (1xBet + LS Bet)
        ├── scenarios.rs            # Modular 16-scenario detection engine + unit tests
        ├── db.rs                   # Local MySQL connection pool, auto-migration & queries
        └── lib.rs                  # Multi-window commands, hotkeys, scanner & bet detector
```

---

## Setup & Usage

### Prerequisites
- **Node.js** (v18+) & **Rust** toolchain (`cargo`)
- **MySQL Server** running locally on `127.0.0.1:3306` with credentials `root` / `1234`

### Run in Development
```bash
npm install
npm run tauri dev
```

### Build Desktop Application
```bash
npm run tauri build
```

### Run Backend Unit Tests
```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

### Global Hotkeys (During Active Alert)
- `+` (`NumpadAdd` or `=`) — Place **BIG** bet & prompt for Win/Loss
- `-` (`NumpadSubtract` or `-`) — Place **SMALL** bet & prompt for Win/Loss
- `Space` — Stop / mute ringing alert

---

## Adding Future Scenarios

The scenario engine is designed for easy expansion:
1. Register the new scenario ID and metadata in `all_definitions()` inside `src-tauri/src/scenarios.rs`.
2. Add the detection check in `ScenarioEngine::evaluate(...)`.
3. Add a unit test in `src-tauri/src/scenarios.rs`.
4. Launch the app — `db.rs` automatically upserts the new scenario into MySQL, and the Dashboard automatically renders its stats table.
