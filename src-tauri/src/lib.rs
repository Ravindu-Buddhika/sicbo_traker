mod db;
mod platform;
mod scenarios;

use db::{Database, DbStatus, HistoryRecord, ScenarioStatSummary};
use enigo::{Button, Coordinate, Direction, Enigo, Mouse, Settings};
use platform::{sample_grid, CalibrationConfig, Platform, Point};
use scenarios::{all_definitions, ScenarioEngine};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tokio::time::sleep;
use url::Url;
use xcap::Monitor;

const CHROME_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[cfg(target_os = "windows")]
#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(vKey: i32) -> i16;
}

#[cfg(target_os = "windows")]
fn is_vk_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

#[cfg(not(target_os = "windows"))]
fn is_vk_down(_vk: i32) -> bool {
    false
}

fn is_left_mouse_down() -> bool {
    is_vk_down(0x01)
}

const VK_SPACE: i32 = 0x20;
const VK_ADD: i32 = 0x6B;
const VK_SUBTRACT: i32 = 0x6D;
const VK_OEM_PLUS: i32 = 0xBB;
const VK_OEM_MINUS: i32 = 0xBD;

#[derive(Debug, Clone, Serialize)]
pub struct ScanStatus {
    pub platform: String,
    pub vertical_streak: usize,
    pub vertical_type: String,
    pub vert2_sets: usize,
    pub vert2_remaining_secs: u64,
    pub vert3_sets: usize,
    pub vert3_remaining_secs: u64,
    pub horizontal_chop: usize,
    pub after_t_armed: bool,
    pub alert_triggered: bool,
    pub alert_reason: String,
    pub alert_scenario_id: Option<i32>,
    pub alert_record_id: Option<i64>,
    pub last_cell: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BetPromptPayload {
    pub record_id: i64,
    pub scenario_id: i32,
    pub scenario_title: String,
    pub bet_side: String,
    pub chip_amount: i32,
    pub source: String, // "hotkey" or "manual"
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionWarningPayload {
    pub platform: String,
    pub active: bool,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct ActiveAlertContext {
    pub record_id: i64,
    pub scenario_id: i32,
    pub scenario_title: String,
    pub detected_at: Instant,
    pub bet_prompted: bool,
}

pub struct AppState {
    pub active_platform: Arc<Mutex<Platform>>,
    pub is_scanning: Arc<Mutex<bool>>,
    pub alert_active: Arc<Mutex<bool>>,
    pub session_warning_active: Arc<Mutex<bool>>,
    pub selected_chip: Arc<Mutex<i32>>,
    pub configs: Arc<Mutex<HashMap<Platform, CalibrationConfig>>>,
    pub db: Arc<Mutex<Option<Database>>>,
    pub db_error: Arc<Mutex<String>>,
    pub last_alert: Arc<Mutex<Option<ActiveAlertContext>>>,
    pub suppress_mouse_until: Arc<Mutex<Instant>>,
}

fn ensure_history_window(app: &AppHandle, platform: Platform) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("history") {
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(());
    }

    let url_path = format!("index.html?view=history&platform={}", platform.code());
    WebviewWindowBuilder::new(app, "history", WebviewUrl::App(url_path.into()))
        .title(format!("Live Detection History — {}", platform.display_name()))
        .inner_size(440.0, 540.0)
        .position(500.0, 60.0)
        .always_on_top(true)
        .decorations(true)
        .resizable(true)
        .build()
        .map_err(|e| format!("Failed creating history window: {}", e))?;

    Ok(())
}

#[tauri::command]
async fn open_play_session(
    app: AppHandle,
    state: State<'_, AppState>,
    platform: String,
) -> Result<(), String> {
    let target = Platform::from_str(&platform)?;
    let prev_platform = {
        let mut p = state.active_platform.lock().unwrap();
        let old = *p;
        *p = target;
        old
    };

    // Update default chip when switching platform
    {
        let mut chip = state.selected_chip.lock().unwrap();
        if !target.chips().contains(&*chip) {
            *chip = target.default_chip();
        }
    }

    // Stop active scan & cleanly close existing session windows if switching platforms
    if prev_platform != target {
        *state.is_scanning.lock().unwrap() = false;
        *state.alert_active.lock().unwrap() = false;
        let mut closed_any = false;
        for label in ["game", "overlay", "history"] {
            if let Some(w) = app.get_webview_window(label) {
                let _ = w.destroy();
                closed_any = true;
            }
        }
        if closed_any {
            sleep(Duration::from_millis(150)).await;
        }
    }

    // 1. Open / focus Game Browser window
    if let Some(game_win) = app.get_webview_window("game") {
        let _ = game_win.show();
        let _ = game_win.set_focus();
    } else {
        let parsed = Url::parse(target.game_url()).map_err(|e| e.to_string())?;
        let mut builder = WebviewWindowBuilder::new(&app, "game", WebviewUrl::External(parsed))
            .title(format!("{} — Live Game", target.display_name()))
            .user_agent(CHROME_UA)
            .inner_size(1280.0, 760.0)
            .position(20.0, 20.0)
            .decorations(true)
            .resizable(false);

        if let Ok(mut data_dir) = app.path().app_local_data_dir() {
            data_dir.push(format!("webview_{}", target.code()));
            if std::fs::create_dir_all(&data_dir).is_ok() {
                builder = builder.data_directory(data_dir);
            }
        }

        builder
            .build()
            .map_err(|e| format!("Failed creating game window: {}", e))?;
    }

    // 2. Open / focus Always-On-Top Tracker Controls window (with standard desktop title bar)
    if let Some(ov_win) = app.get_webview_window("overlay") {
        let _ = ov_win.show();
        let _ = ov_win.set_focus();
    } else {
        let overlay_url = format!("index.html?view=overlay&platform={}", target.code());
        let ov = WebviewWindowBuilder::new(&app, "overlay", WebviewUrl::App(overlay_url.into()))
            .title(format!("Tracker Controls — {}", target.display_name()))
            .inner_size(345.0, 580.0)
            .position(955.0, 45.0)
            .always_on_top(true)
            .decorations(true)
            .resizable(true)
            .build()
            .map_err(|e| format!("Failed creating overlay window: {}", e))?;

        let scanning_flag = state.is_scanning.clone();
        let alert_flag = state.alert_active.clone();
        ov.on_window_event(move |event| {
            if let WindowEvent::Destroyed = event {
                *scanning_flag.lock().unwrap() = false;
                *alert_flag.lock().unwrap() = false;
            }
        });
    }

    // 3. Open / focus Live Detection History window (latest on top, standard desktop title bar)
    ensure_history_window(&app, target)?;

    Ok(())
}

#[tauri::command]
async fn open_history_window(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let platform = *state.active_platform.lock().unwrap();
    ensure_history_window(&app, platform)
}

#[tauri::command]
fn get_mouse_position() -> Result<Point, String> {
    let enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    let (x, y) = enigo.location().map_err(|e| e.to_string())?;
    Ok(Point { x, y })
}

#[tauri::command]
fn save_calibration(
    state: State<'_, AppState>,
    platform: String,
    config: CalibrationConfig,
) -> Result<(), String> {
    let p = Platform::from_str(&platform)?;
    let mut map = state.configs.lock().unwrap();
    map.insert(p, config);
    Ok(())
}

#[tauri::command]
fn set_selected_chip(state: State<'_, AppState>, chip: i32) {
    let mut c = state.selected_chip.lock().unwrap();
    *c = chip;
}

#[tauri::command]
fn dismiss_alert(state: State<'_, AppState>) {
    *state.alert_active.lock().unwrap() = false;
    *state.session_warning_active.lock().unwrap() = false;
}

/// Browser navigation controls.
/// IMPORTANT: "reload" navigates directly to the configured platform game URL so
/// after re-logging in on a home screen, clicking Refresh returns straight to the game.
#[tauri::command]
fn browser_nav(app: AppHandle, state: State<'_, AppState>, action: String) -> Result<(), String> {
    let platform = *state.active_platform.lock().unwrap();
    if let Some(game_win) = app.get_webview_window("game") {
        match action.as_str() {
            "back" => {
                game_win
                    .eval("window.history.back();")
                    .map_err(|e| e.to_string())?;
            }
            "forward" => {
                game_win
                    .eval("window.history.forward();")
                    .map_err(|e| e.to_string())?;
            }
            "reload" | "home" => {
                let target_url = Url::parse(platform.game_url()).map_err(|e| e.to_string())?;
                game_win
                    .navigate(target_url)
                    .map_err(|e| e.to_string())?;
            }
            _ => return Err("Unknown browser action".into()),
        }
        Ok(())
    } else {
        Err("Game browser window is closed. Click Play on the Dashboard to reopen it.".into())
    }
}

#[tauri::command]
fn auto_fill_login(app: AppHandle, username: String, password: String) -> Result<String, String> {
    if let Some(game_win) = app.get_webview_window("game") {
        let js_code = format!(
            r#"
            (function() {{
                const inputs = document.querySelectorAll('input');
                let userFilled = false;
                let passFilled = false;
                inputs.forEach(input => {{
                    if ((input.type === 'text' || input.type === 'email' || input.type === 'tel') && !userFilled && input.offsetParent !== null) {{
                        input.value = "{}";
                        input.dispatchEvent(new Event('input', {{ bubbles: true }}));
                        userFilled = true;
                    }}
                    if (input.type === 'password' && !passFilled && input.offsetParent !== null) {{
                        input.value = "{}";
                        input.dispatchEvent(new Event('input', {{ bubbles: true }}));
                        passFilled = true;
                    }}
                }});
            }})();
            "#,
            username.replace('"', "\\\""),
            password.replace('"', "\\\"")
        );
        game_win.eval(&js_code).map_err(|e| e.to_string())?;
        Ok("Credentials injected".into())
    } else {
        Err("Game window not found".into())
    }
}

#[tauri::command]
fn get_db_status(state: State<'_, AppState>) -> DbStatus {
    let guard = state.db.lock().unwrap();
    let err = state.db_error.lock().unwrap().clone();
    DbStatus {
        connected: guard.is_some(),
        database: "sicbo_tracker".into(),
        message: if guard.is_some() {
            "Connected to MySQL (127.0.0.1:3306)".into()
        } else if err.is_empty() {
            "Not connected".into()
        } else {
            err
        },
    }
}

#[tauri::command]
fn reconnect_db(app: AppHandle, state: State<'_, AppState>) -> DbStatus {
    match Database::connect_and_init() {
        Ok(database) => {
            *state.db.lock().unwrap() = Some(database);
            *state.db_error.lock().unwrap() = String::new();
            let _ = app.emit("history-updated", ());
            DbStatus {
                connected: true,
                database: "sicbo_tracker".into(),
                message: "Connected to MySQL (127.0.0.1:3306)".into(),
            }
        }
        Err(e) => {
            *state.db.lock().unwrap() = None;
            *state.db_error.lock().unwrap() = e.clone();
            DbStatus {
                connected: false,
                database: "sicbo_tracker".into(),
                message: e,
            }
        }
    }
}

#[tauri::command]
fn get_scenario_stats(
    state: State<'_, AppState>,
    platform: String,
) -> Result<Vec<ScenarioStatSummary>, String> {
    let p = Platform::from_str(&platform)?;
    let guard = state.db.lock().unwrap();
    if let Some(database) = guard.as_ref() {
        database.get_scenario_stats(p.code())
    } else {
        // Offline fallback showing scenario schema cleanly
        Ok(all_definitions()
            .into_iter()
            .map(|d| ScenarioStatSummary {
                scenario_id: d.id,
                code: d.code,
                title: d.title,
                description: d.description,
                category: d.category,
                triggers_alert: d.triggers_alert,
                is_active: d.is_active,
                total_count: 0,
                win_count: 0,
                loss_count: 0,
                miss_count: 0,
            })
            .collect())
    }
}

#[tauri::command]
fn get_history(
    state: State<'_, AppState>,
    platform: String,
    scenario_id: Option<i32>,
    limit: Option<usize>,
) -> Result<Vec<HistoryRecord>, String> {
    let p = Platform::from_str(&platform)?;
    let guard = state.db.lock().unwrap();
    if let Some(database) = guard.as_ref() {
        database.get_history(p.code(), scenario_id, limit.unwrap_or(200))
    } else {
        Ok(Vec::new())
    }
}

#[tauri::command]
fn update_bet_result(
    app: AppHandle,
    state: State<'_, AppState>,
    record_id: i64,
    bet_status: String,
    bet_side: Option<String>,
    chip_amount: Option<i32>,
) -> Result<HistoryRecord, String> {
    let updated = {
        let guard = state.db.lock().unwrap();
        let database = guard
            .as_ref()
            .ok_or_else(|| "MySQL is not connected".to_string())?;
        database.update_bet_result(record_id, &bet_status, bet_side, chip_amount)?
    };
    let _ = app.emit("history-updated", &updated);
    Ok(updated)
}

#[tauri::command]
fn clear_history(
    app: AppHandle,
    state: State<'_, AppState>,
    platform: Option<String>,
) -> Result<u64, String> {
    let plat_code = match platform {
        Some(ref s) if !s.is_empty() => Some(Platform::from_str(s)?.code().to_string()),
        _ => None,
    };

    let deleted = {
        let guard = state.db.lock().unwrap();
        let database = guard
            .as_ref()
            .ok_or_else(|| "MySQL is not connected".to_string())?;
        database.clear_history(plat_code.as_deref())?
    };

    let _ = app.emit("history-updated", ());
    Ok(deleted)
}

fn execute_bet_click(platform: Platform, cfg: &CalibrationConfig, is_big: bool, chip_val: i32) {
    let target_box = if is_big { &cfg.btn_big } else { &cfg.btn_small };
    let Some(target_chip) = cfg.chip_point(chip_val) else {
        return;
    };

    if target_box.x == 0 && target_box.y == 0 {
        return;
    }

    if let Ok(mut enigo) = Enigo::new(&Settings::default()) {
        if platform.click_chip_first() {
            // LS Bet: select chip first, then click BIG / SMALL spot
            let _ = enigo.move_mouse(target_chip.x, target_chip.y, Coordinate::Abs);
            std::thread::sleep(Duration::from_millis(40));
            let _ = enigo.button(Button::Left, Direction::Click);

            std::thread::sleep(Duration::from_millis(150));
            let _ = enigo.move_mouse(target_box.x, target_box.y, Coordinate::Abs);
            std::thread::sleep(Duration::from_millis(40));
            let _ = enigo.button(Button::Left, Direction::Click);
        } else {
            // 1xBet: click BIG / SMALL box first, then click chip
            let _ = enigo.move_mouse(target_box.x, target_box.y, Coordinate::Abs);
            std::thread::sleep(Duration::from_millis(40));
            let _ = enigo.button(Button::Left, Direction::Click);

            std::thread::sleep(Duration::from_millis(150));
            let _ = enigo.move_mouse(target_chip.x, target_chip.y, Coordinate::Abs);
            std::thread::sleep(Duration::from_millis(40));
            let _ = enigo.button(Button::Left, Direction::Click);
        }
    }
}

fn trigger_bet_prompt(
    app: &AppHandle,
    db_arc: &Arc<Mutex<Option<Database>>>,
    last_alert_arc: &Arc<Mutex<Option<ActiveAlertContext>>>,
    side: &str,
    chip: i32,
    source: &str,
) {
    let maybe_ctx = {
        let mut guard = last_alert_arc.lock().unwrap();
        if let Some(ref mut ctx) = *guard {
            if !ctx.bet_prompted && ctx.detected_at.elapsed().as_secs() <= 90 {
                ctx.bet_prompted = true;
                Some(ctx.clone())
            } else {
                None
            }
        } else {
            None
        }
    };

    if let Some(ctx) = maybe_ctx {
        if let Some(database) = db_arc.lock().unwrap().as_ref() {
            let _ = database.mark_bet_placed(ctx.record_id, side, chip);
        }
        let payload = BetPromptPayload {
            record_id: ctx.record_id,
            scenario_id: ctx.scenario_id,
            scenario_title: ctx.scenario_title,
            bet_side: side.to_string(),
            chip_amount: chip,
            source: source.to_string(),
        };
        let _ = app.emit("bet-result-prompt", payload);
        let _ = app.emit("history-updated", ());
    }
}

#[tauri::command]
async fn toggle_scanning(
    app: AppHandle,
    state: State<'_, AppState>,
    platform: String,
    start: bool,
) -> Result<bool, String> {
    let target = Platform::from_str(&platform)?;
    *state.active_platform.lock().unwrap() = target;

    {
        let mut scanning = state.is_scanning.lock().unwrap();
        *scanning = start;
    }

    if start {
        let is_scanning = state.is_scanning.clone();
        let alert_active = state.alert_active.clone();
        let session_warn_flag = state.session_warning_active.clone();
        let configs = state.configs.clone();
        let db_arc = state.db.clone();
        let last_alert_arc = state.last_alert.clone();

        tokio::spawn(async move {
            let mut engine = ScenarioEngine::new(target.grid_cols());
            let mut last_emitted_v2_rem: u64 = 0;
            let mut last_emitted_v3_rem: u64 = 0;
            let mut last_snapshot: Vec<[char; 6]> = Vec::new();
            let mut invalid_ticks: usize = 0;
            let mut session_warning_active = false;
            let mut last_valid_change_at = Instant::now();

            while *is_scanning.lock().unwrap() {
                let cfg = configs
                    .lock()
                    .unwrap()
                    .get(&target)
                    .cloned()
                    .unwrap_or_default();

                let now = Instant::now();
                engine.expire_timers(now);

                if cfg.grid_bottom_right.x > cfg.grid_top_left.x
                    && cfg.grid_bottom_right.y > cfg.grid_top_left.y
                {
                    if let Ok(monitors) = Monitor::all() {
                        if let Some(primary) = monitors.into_iter().next() {
                            if let Ok(img) = primary.capture_image() {
                                let grid = sample_grid(target, &img, &cfg);
                                let roadmap_ok = scenarios::is_valid_roadmap(&grid);

                                // Session-lost / kicked-to-login / no-roadmap detection (NOT saved to DB)
                                if !roadmap_ok {
                                    invalid_ticks += 1;
                                    if invalid_ticks == 10 && !session_warning_active {
                                        session_warning_active = true;
                                        *session_warn_flag.lock().unwrap() = true;
                                        let _ = app.emit(
                                            "session-warning",
                                            SessionWarningPayload {
                                                platform: target.code().to_string(),
                                                active: true,
                                                reason: "Game roadmap not detected (session expired or logged out). Please re-login & click Reload Game Link.".into(),
                                            },
                                        );
                                    }
                                } else {
                                    invalid_ticks = 0;
                                    if grid != last_snapshot {
                                        last_valid_change_at = now;
                                        if session_warning_active {
                                            session_warning_active = false;
                                            *session_warn_flag.lock().unwrap() = false;
                                            let _ = app.emit(
                                                "session-warning",
                                                SessionWarningPayload {
                                                    platform: target.code().to_string(),
                                                    active: false,
                                                    reason: String::new(),
                                                },
                                            );
                                        }
                                    } else if now.saturating_duration_since(last_valid_change_at).as_secs() >= 180
                                        && !session_warning_active
                                    {
                                        session_warning_active = true;
                                        *session_warn_flag.lock().unwrap() = true;
                                        let _ = app.emit(
                                            "session-warning",
                                            SessionWarningPayload {
                                                platform: target.code().to_string(),
                                                active: true,
                                                reason: "No roadmap updates for 3 minutes — session may have disconnected.".into(),
                                            },
                                        );
                                    }
                                }

                                let v2_rem = engine.vert2_remaining(now);
                                let v3_rem = engine.vert3_remaining(now);

                                let grid_changed = grid != last_snapshot;
                                let timer_ticked = v2_rem != last_emitted_v2_rem
                                    || v3_rem != last_emitted_v3_rem;

                                if (grid_changed && roadmap_ok) || timer_ticked {
                                    if roadmap_ok {
                                        last_snapshot = grid.clone();
                                    }
                                    let snap = engine.evaluate(&grid, now);
                                    last_emitted_v2_rem = snap.vert2_remaining_secs;
                                    last_emitted_v3_rem = snap.vert3_remaining_secs;

                                    let mut alert_triggered = false;
                                    let mut alert_reason = String::new();
                                    let mut alert_scenario_id: Option<i32> = None;
                                    let mut alert_record_id: Option<i64> = None;

                                    for ev in &snap.events {
                                        let saved_record = {
                                            let db_guard = db_arc.lock().unwrap();
                                            if let Some(database) = db_guard.as_ref() {
                                                database
                                                    .insert_detection(
                                                        target.code(),
                                                        ev.scenario_id,
                                                        &ev.details,
                                                    )
                                                    .ok()
                                            } else {
                                                None
                                            }
                                        };

                                        let rec_id = saved_record.as_ref().map(|r| r.id);

                                        if let Some(ref rec) = saved_record {
                                            let _ = app.emit("detection-recorded", rec);
                                            let _ = app.emit("history-updated", rec);
                                        }

                                        if ev.triggers_alert {
                                            alert_triggered = true;
                                            alert_reason =
                                                format!("#{} {}", ev.scenario_id, ev.details);
                                            alert_scenario_id = Some(ev.scenario_id);
                                            alert_record_id = rec_id;

                                            *alert_active.lock().unwrap() = true;
                                            if let Some(rid) = rec_id {
                                                *last_alert_arc.lock().unwrap() =
                                                    Some(ActiveAlertContext {
                                                        record_id: rid,
                                                        scenario_id: ev.scenario_id,
                                                        scenario_title: ev.title.clone(),
                                                        detected_at: Instant::now(),
                                                        bet_prompted: false,
                                                    });
                                            }
                                            // Ensure Live History window is visible when an alert hits
                                            let _ = ensure_history_window(&app, target);
                                        }
                                    }

                                    let status = ScanStatus {
                                        platform: target.code().to_string(),
                                        vertical_streak: snap.vertical_streak,
                                        vertical_type: snap.vertical_type,
                                        vert2_sets: snap.vert2_sets,
                                        vert2_remaining_secs: snap.vert2_remaining_secs,
                                        vert3_sets: snap.vert3_sets,
                                        vert3_remaining_secs: snap.vert3_remaining_secs,
                                        horizontal_chop: snap.horizontal_chop,
                                        after_t_armed: snap.after_t_armed,
                                        alert_triggered,
                                        alert_reason,
                                        alert_scenario_id,
                                        alert_record_id,
                                        last_cell: snap.last_cell,
                                    };
                                    let _ = app.emit("scan-update", status);
                                }
                            }
                        }
                    }
                }
                sleep(Duration::from_millis(500)).await;
            }
        });
    } else {
        *state.alert_active.lock().unwrap() = false;
        *state.session_warning_active.lock().unwrap() = false;
    }

    Ok(start)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let (initial_db, initial_db_err) = match Database::connect_and_init() {
        Ok(database) => (Some(database), String::new()),
        Err(err) => (None, err),
    };

    let active_platform = Arc::new(Mutex::new(Platform::OneXBet));
    let is_scanning = Arc::new(Mutex::new(false));
    let alert_active = Arc::new(Mutex::new(false));
    let session_warning_active = Arc::new(Mutex::new(false));
    let selected_chip = Arc::new(Mutex::new(50));
    let configs: Arc<Mutex<HashMap<Platform, CalibrationConfig>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let db_arc = Arc::new(Mutex::new(initial_db));
    let db_error = Arc::new(Mutex::new(initial_db_err));
    let last_alert = Arc::new(Mutex::new(None));
    let suppress_mouse_until = Arc::new(Mutex::new(Instant::now()));

    // Clones for non-intercepting alert hotkey monitor thread
    let hk_platform = active_platform.clone();
    let hk_alert = alert_active.clone();
    let hk_session_warn = session_warning_active.clone();
    let hk_chip = selected_chip.clone();
    let hk_configs = configs.clone();
    let hk_db = db_arc.clone();
    let hk_last_alert = last_alert.clone();
    let hk_suppress = suppress_mouse_until.clone();

    // Clones for manual mouse-click bet detection thread
    let mc_platform = active_platform.clone();
    let mc_scanning = is_scanning.clone();
    let mc_alert = alert_active.clone();
    let mc_configs = configs.clone();
    let mc_db = db_arc.clone();
    let mc_last_alert = last_alert.clone();
    let mc_suppress = suppress_mouse_until.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            active_platform,
            is_scanning,
            alert_active,
            session_warning_active,
            selected_chip,
            configs,
            db: db_arc,
            db_error,
            last_alert,
            suppress_mouse_until,
        })
        .setup(move |app| {
            let hk_app = app.handle().clone();
            let mc_app = app.handle().clone();

            // 1. Non-Intercepting Hotkey Listener (+ BIG, - SMALL, Space MUTE)
            // Uses GetAsyncKeyState ONLY while an alert or session warning is active so
            // Spacebar, +, - never get hijacked or blocked in Windows or other apps.
            std::thread::spawn(move || {
                let mut was_monitoring = false;
                let mut was_space = false;
                let mut was_big = false;
                let mut was_small = false;

                loop {
                    let is_alert = *hk_alert.lock().unwrap();
                    let is_sess = *hk_session_warn.lock().unwrap();

                    if !is_alert && !is_sess {
                        was_monitoring = false;
                        std::thread::sleep(Duration::from_millis(120));
                        continue;
                    }

                    let space_down = is_vk_down(VK_SPACE);
                    let big_down = is_vk_down(VK_ADD) || is_vk_down(VK_OEM_PLUS);
                    let small_down = is_vk_down(VK_SUBTRACT) || is_vk_down(VK_OEM_MINUS);

                    if !was_monitoring {
                        // Snapshot initial key state when alert begins to avoid held-key triggers
                        was_monitoring = true;
                        was_space = space_down;
                        was_big = big_down;
                        was_small = small_down;
                        std::thread::sleep(Duration::from_millis(30));
                        continue;
                    }

                    if space_down && !was_space {
                        *hk_alert.lock().unwrap() = false;
                        *hk_session_warn.lock().unwrap() = false;
                        let _ = hk_app.emit("stop-ringing", ());
                    } else if is_alert && big_down && !was_big {
                        *hk_alert.lock().unwrap() = false;
                        *hk_suppress.lock().unwrap() =
                            Instant::now() + Duration::from_millis(1500);
                        let plat = *hk_platform.lock().unwrap();
                        let cfg = hk_configs
                            .lock()
                            .unwrap()
                            .get(&plat)
                            .cloned()
                            .unwrap_or_default();
                        let chip = *hk_chip.lock().unwrap();

                        let _ = hk_app.emit("bet-placed", "BIG");
                        execute_bet_click(plat, &cfg, true, chip);
                        trigger_bet_prompt(
                            &hk_app,
                            &hk_db,
                            &hk_last_alert,
                            "BIG",
                            chip,
                            "hotkey",
                        );
                    } else if is_alert && small_down && !was_small {
                        *hk_alert.lock().unwrap() = false;
                        *hk_suppress.lock().unwrap() =
                            Instant::now() + Duration::from_millis(1500);
                        let plat = *hk_platform.lock().unwrap();
                        let cfg = hk_configs
                            .lock()
                            .unwrap()
                            .get(&plat)
                            .cloned()
                            .unwrap_or_default();
                        let chip = *hk_chip.lock().unwrap();

                        let _ = hk_app.emit("bet-placed", "SMALL");
                        execute_bet_click(plat, &cfg, false, chip);
                        trigger_bet_prompt(
                            &hk_app,
                            &hk_db,
                            &hk_last_alert,
                            "SMALL",
                            chip,
                            "hotkey",
                        );
                    }

                    was_space = space_down;
                    was_big = big_down;
                    was_small = small_down;
                    std::thread::sleep(Duration::from_millis(30));
                }
            });

            // 2. Manual Mouse Click Bet Detector (detects clicking BIG/SMALL + calibrated chip)
            std::thread::spawn(move || {
                let mut was_down = false;
                let mut pending_side: Option<(&'static str, Instant)> = None;
                let mut pending_chip: Option<(i32, Instant)> = None;

                loop {
                    if !*mc_scanning.lock().unwrap() {
                        was_down = false;
                        pending_side = None;
                        pending_chip = None;
                        std::thread::sleep(Duration::from_millis(200));
                        continue;
                    }

                    let down = is_left_mouse_down();
                    if down && !was_down {
                        let now = Instant::now();
                        let suppressed = now < *mc_suppress.lock().unwrap();
                        if !suppressed {
                            if let Ok(enigo) = Enigo::new(&Settings::default()) {
                                if let Ok((mx, my)) = enigo.location() {
                                    let plat = *mc_platform.lock().unwrap();
                                    let cfg = mc_configs
                                        .lock()
                                        .unwrap()
                                        .get(&plat)
                                        .cloned()
                                        .unwrap_or_default();

                                    if let Some(side) = cfg.find_clicked_side(mx, my, 48) {
                                        pending_side = Some((side, now));
                                    } else if let Some(chip) = cfg.find_clicked_chip(mx, my, 36) {
                                        pending_chip = Some((chip, now));
                                    }

                                    // Check if both side + chip were clicked within 8 seconds
                                    if let (Some((side, ts)), Some((chip, tc))) =
                                        (pending_side, pending_chip)
                                    {
                                        let diff = if ts > tc {
                                            ts.duration_since(tc)
                                        } else {
                                            tc.duration_since(ts)
                                        };
                                        if diff.as_secs() <= 8 {
                                            pending_side = None;
                                            pending_chip = None;
                                            *mc_alert.lock().unwrap() = false;
                                            let _ = mc_app.emit("stop-ringing", ());
                                            trigger_bet_prompt(
                                                &mc_app,
                                                &mc_db,
                                                &mc_last_alert,
                                                side,
                                                chip,
                                                "manual",
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    was_down = down;

                    // Expire stale half-clicks after 8s
                    let now = Instant::now();
                    if let Some((_, ts)) = pending_side {
                        if now.saturating_duration_since(ts).as_secs() > 8 {
                            pending_side = None;
                        }
                    }
                    if let Some((_, tc)) = pending_chip {
                        if now.saturating_duration_since(tc).as_secs() > 8 {
                            pending_chip = None;
                        }
                    }

                    std::thread::sleep(Duration::from_millis(35));
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_play_session,
            open_history_window,
            auto_fill_login,
            browser_nav,
            get_mouse_position,
            save_calibration,
            set_selected_chip,
            dismiss_alert,
            toggle_scanning,
            get_db_status,
            reconnect_db,
            get_scenario_stats,
            get_history,
            update_bet_result,
            clear_history
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
