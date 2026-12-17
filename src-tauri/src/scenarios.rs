use serde::{Deserialize, Serialize};
use std::time::Instant;

/// 30-minute (half hour) sliding window for multi-set vertical scenarios (#2, #9, #10).
pub const SET_WINDOW_SECS: u64 = 1800;

/// Metadata definition for each scenario rule.
/// To add a future scenario (e.g. fill ID 1 or add ID 17+), register it here
/// and add its evaluation rule inside `ScenarioEngine::evaluate`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioDef {
    pub id: i32,
    pub code: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub triggers_alert: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedEvent {
    pub scenario_id: i32,
    pub title: String,
    pub details: String,
    pub triggers_alert: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineSnapshot {
    pub vertical_streak: usize,
    pub vertical_type: String,
    pub vert2_sets: usize,
    pub vert2_remaining_secs: u64,
    pub vert3_sets: usize,
    pub vert3_remaining_secs: u64,
    pub horizontal_chop: usize,
    pub after_t_armed: bool,
    pub roadmap_valid: bool,
    pub last_cell: String,
    pub events: Vec<DetectedEvent>,
}

pub fn all_definitions() -> Vec<ScenarioDef> {
    vec![
        ScenarioDef {
            id: 1,
            code: "RESERVED_1".into(),
            title: "Reserved Slot (Empty)".into(),
            description: "Reserved empty scenario ID for future rules.".into(),
            category: "Reserved".into(),
            triggers_alert: false,
            is_active: false,
        },
        ScenarioDef {
            id: 2,
            code: "VERT2_SETS_3".into(),
            title: "3 Sets of 2-Verticals (30m)".into(),
            description: "3 consecutive alternating 2-vertical columns (BB-SS-BB or SS-BB-SS) within 30 min gap.".into(),
            category: "Double Verticals".into(),
            triggers_alert: true,
            is_active: true,
        },
        ScenarioDef {
            id: 3,
            code: "HORIZ_CHOP_4".into(),
            title: "Horizontal Chop 4".into(),
            description: "Strict alternating single-token horizontal chop reaches 4 (B-S-B-S / S-B-S-B).".into(),
            category: "Horizontal Chop".into(),
            triggers_alert: true,
            is_active: true,
        },
        ScenarioDef {
            id: 4,
            code: "HORIZ_CHOP_5_PLUS".into(),
            title: "Horizontal Chop 5+ Continuation".into(),
            description: "Active horizontal chop continues to 5, 6 or more single tokens.".into(),
            category: "Horizontal Chop".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 5,
            code: "CHOP_BREAK_2".into(),
            title: "Chop Break with 2 Down".into(),
            description: "Horizontal chop (4+) breaks downward with exactly 2 vertical cells.".into(),
            category: "Chop Break".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 6,
            code: "CHOP_BREAK_3".into(),
            title: "Chop Break with 3 Down".into(),
            description: "Horizontal chop (4+) breaks downward with exactly 3 vertical cells.".into(),
            category: "Chop Break".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 7,
            code: "POST_BREAK_NEXT_1".into(),
            title: "Post-Break Next Column = 1".into(),
            description: "Column immediately following a chop break ends with height 1.".into(),
            category: "Post-Break".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 8,
            code: "POST_BREAK_NEXT_2".into(),
            title: "Post-Break Next Column = 2".into(),
            description: "Column immediately following a chop break ends with height 2.".into(),
            category: "Post-Break".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 9,
            code: "VERT3_SETS_3".into(),
            title: "3 Sets of 3-Verticals (30m)".into(),
            description: "3 sets of 3-vertical streaks detected within 30 min gap.".into(),
            category: "Triple Verticals".into(),
            triggers_alert: true,
            is_active: true,
        },
        ScenarioDef {
            id: 10,
            code: "VERT3_SETS_4".into(),
            title: "4 Sets of 3-Verticals (30m)".into(),
            description: "4th set of 3-vertical streak continues within 30 min gap.".into(),
            category: "Triple Verticals".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 11,
            code: "VERT_STREAK_4".into(),
            title: "4 Vertical Streak".into(),
            description: "4 consecutive vertical BIG or SMALL cells in a single column.".into(),
            category: "Vertical Streak".into(),
            triggers_alert: true,
            is_active: true,
        },
        ScenarioDef {
            id: 12,
            code: "VERT_STREAK_5_PLUS".into(),
            title: "Vertical Streak 5+ Continuation".into(),
            description: "Vertical streak continues past 4 (5 or 6 vertical cells).".into(),
            category: "Vertical Streak".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 13,
            code: "AFTER_T_VERT_3".into(),
            title: "After Triple (T) -> 3 Verticals".into(),
            description: "After a Triple (T) lands, the next B or S vertical run hits 3.".into(),
            category: "After Triple (T)".into(),
            triggers_alert: true,
            is_active: true,
        },
        ScenarioDef {
            id: 14,
            code: "AFTER_T_VERT_4".into(),
            title: "After Triple (T) -> 4 Verticals".into(),
            description: "After a Triple (T) lands, the next B or S vertical run hits 4.".into(),
            category: "After Triple (T)".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 15,
            code: "AFTER_T_VERT_5".into(),
            title: "After Triple (T) -> 5 Verticals".into(),
            description: "After a Triple (T) lands, the next B or S vertical run hits 5.".into(),
            category: "After Triple (T)".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 16,
            code: "AFTER_T_VERT_6".into(),
            title: "After Triple (T) -> 6 Verticals".into(),
            description: "After a Triple (T) lands, the next B or S vertical run hits 6.".into(),
            category: "After Triple (T)".into(),
            triggers_alert: false,
            is_active: true,
        },
        ScenarioDef {
            id: 17,
            code: "DOUBLE_TRIPLE".into(),
            title: "Double Triple (T -> T)".into(),
            description: "Two consecutive Triples (T) land back-to-back.".into(),
            category: "After Triple (T)".into(),
            triggers_alert: true,
            is_active: true,
        },
        ScenarioDef {
            id: 18,
            code: "SINGLE_4_BETWEEN_SETS".into(),
            title: "4 Single Tokens Between Sets".into(),
            description: "4 single S columns (no SS+) between B sets, or 4 single B columns (no BB+) between S sets.".into(),
            category: "Single Tokens".into(),
            triggers_alert: true,
            is_active: true,
        },
        ScenarioDef {
            id: 19,
            code: "VERT_PATTERN_4_3_2".into(),
            title: "4 → 3 → 2 Vertical Pattern".into(),
            description: "Consecutive columns of exact heights 4, then 3, then 2 with no gaps in between.".into(),
            category: "4-3-2 / 3-4-2 Patterns".into(),
            triggers_alert: true,
            is_active: true,
        },
        ScenarioDef {
            id: 20,
            code: "VERT_PATTERN_3_4_2".into(),
            title: "3 → 4 → 2 Vertical Pattern".into(),
            description: "Consecutive columns of exact heights 3, then 4, then 2 with no gaps in between.".into(),
            category: "4-3-2 / 3-4-2 Patterns".into(),
            triggers_alert: true,
            is_active: true,
        },
        ScenarioDef {
            id: 21,
            code: "VERT_STREAK_3".into(),
            title: "3x Vertical Streak".into(),
            description: "3 consecutive identical cells vertically in the same column (separate alarm).".into(),
            category: "Vertical Streak".into(),
            triggers_alert: true,
            is_active: true,
        },
    ]
}

pub fn scenario_meta(id: i32) -> Option<ScenarioDef> {
    all_definitions().into_iter().find(|s| s.id == id)
}

#[derive(Debug, Clone)]
enum ChopState {
    Idle,
    ActiveChop {
        max_len: usize,
    },
    BreakingCol {
        chop_len: usize,
        break_depth: usize,
        break_char: char,
    },
    PostBreakCol {
        break_depth: usize,
        next_depth: usize,
        next_char: char,
    },
}

#[derive(Debug, Clone)]
enum AfterTState {
    Idle,
    Armed,
    Tracking { side: char, logged_depth: usize },
}

pub struct ScenarioEngine {
    initialized: bool,
    prev_grid: Vec<[char; 6]>,
    empty_frames_streak: usize,

    // Scenario 2: 3 sets of 2-verticals within 50s
    vert2_sets: usize,
    vert2_last_time: Option<Instant>,
    vert2_counted_this_col: bool,
    vert2_last_type: Option<char>,

    // Scenarios 3..8: Horizontal chop & break tracking
    chop_state: ChopState,

    // Scenarios 9..10: 3-vertical sets within 50s
    vert3_sets: usize,
    vert3_last_time: Option<Instant>,
    vert3_counted_this_col: bool,

    // Scenarios 11..12: Vertical streak 4 & continuation
    vert_logged_depth: usize,

    // Scenarios 13..16: After T -> 3, 4, 5, 6 verticals
    after_t: AfterTState,

    // Scenarios 19..20: Consecutive 4-3-2 and 3-4-2 vertical patterns
    pattern_432_logged_this_col: bool,
}

impl ScenarioEngine {
    pub fn new(cols: usize) -> Self {
        Self {
            initialized: false,
            prev_grid: vec![['E'; 6]; cols],
            empty_frames_streak: 0,
            vert2_sets: 0,
            vert2_last_time: None,
            vert2_counted_this_col: false,
            vert2_last_type: None,
            chop_state: ChopState::Idle,
            vert3_sets: 0,
            vert3_last_time: None,
            vert3_counted_this_col: false,
            vert_logged_depth: 0,
            after_t: AfterTState::Idle,
            pattern_432_logged_this_col: false,
        }
    }

    pub fn expire_timers(&mut self, now: Instant) {
        if let Some(t) = self.vert2_last_time {
            if now.saturating_duration_since(t).as_secs() > SET_WINDOW_SECS {
                self.vert2_sets = 0;
                self.vert2_last_time = None;
                self.vert2_last_type = None;
            }
        }
        if let Some(t) = self.vert3_last_time {
            if now.saturating_duration_since(t).as_secs() > SET_WINDOW_SECS {
                self.vert3_sets = 0;
                self.vert3_last_time = None;
            }
        }
    }

    pub fn vert2_remaining(&self, now: Instant) -> u64 {
        match self.vert2_last_time {
            Some(t) => SET_WINDOW_SECS.saturating_sub(now.saturating_duration_since(t).as_secs()),
            None => 0,
        }
    }

    pub fn vert3_remaining(&self, now: Instant) -> u64 {
        match self.vert3_last_time {
            Some(t) => SET_WINDOW_SECS.saturating_sub(now.saturating_duration_since(t).as_secs()),
            None => 0,
        }
    }

    pub fn evaluate(&mut self, grid: &[[char; 6]], now: Instant) -> EngineSnapshot {
        self.expire_timers(now);

        let lc = last_non_empty_col(grid);

        // First capture when completely empty establishes an empty baseline
        if !self.initialized && lc.is_none() {
            self.initialized = true;
            self.prev_grid = grid.to_vec();
            return self.current_status(grid, now, Vec::new(), false);
        }

        // Guard against occluded / non-roadmap frames (e.g., white popup, login page,
        // lobby screen, or dragged window turning multiple columns solid white/'S').
        if !is_valid_roadmap(grid) {
            self.empty_frames_streak += 1;
            if lc.is_none() && self.empty_frames_streak >= 10 && last_non_empty_col(&self.prev_grid).is_some() {
                // Genuine table clear / shoe reset after sustained empty board
                self.reset_trackers();
                self.prev_grid = grid.to_vec();
            }
            return self.current_status(&self.prev_grid, now, Vec::new(), false);
        }

        self.empty_frames_streak = 0;

        // First valid capture establishes baseline without emitting historical alerts
        if !self.initialized {
            self.initialized = true;
            self.prev_grid = grid.to_vec();
            return self.current_status(grid, now, Vec::new(), true);
        }

        if grid == self.prev_grid.as_slice() {
            return self.current_status(grid, now, Vec::new(), true);
        }

        let prev_lc = last_non_empty_col(&self.prev_grid);
        let mut events: Vec<DetectedEvent> = Vec::new();

        if let Some(curr_lc) = lc {
            let (curr_total_depth, last_cell_char) = col_depth_and_last(&grid[curr_lc]);
            let (curr_v_streak, curr_top_char) = col_bs_streak(&grid[curr_lc]);
            let h_chop = compute_horizontal_chop(grid, curr_lc);

            let (prev_total_depth, prev_top_char) = match prev_lc {
                Some(plc) => {
                    let (d, _) = col_depth_and_last(&self.prev_grid[plc]);
                    (d, self.prev_grid[plc][0])
                }
                None => (0, 'E'),
            };

            let is_shifted_left = prev_lc == Some(grid.len() - 1)
                && curr_lc == grid.len() - 1
                && grid.len() >= 2
                && grid[curr_lc - 1] == self.prev_grid[curr_lc]
                && (grid[curr_lc] != self.prev_grid[curr_lc]);

            let new_column_started = match prev_lc {
                None => true,
                Some(plc) => {
                    curr_lc > plc
                        || is_shifted_left
                        || (curr_lc == plc
                            && (grid[curr_lc][0] != prev_top_char
                                || curr_total_depth < prev_total_depth))
                }
            };

            let same_column_grew = !new_column_started
                && prev_lc == Some(curr_lc)
                && curr_total_depth > prev_total_depth;

            // Sanity guard: a single 500ms tick cannot legitimately jump a column by >= 3 cells
            // (happens when a popup/white element momentarily overlaps the rightmost column).
            let suspicious_jump = if same_column_grew {
                curr_total_depth.saturating_sub(prev_total_depth) >= 3
            } else if new_column_started {
                curr_total_depth >= 3
            } else {
                false
            };

            if suspicious_jump {
                return self.current_status(&self.prev_grid, now, Vec::new(), false);
            }

            if new_column_started || same_column_grew {
                // Determine finished previous column stats when a new column starts
                let finished_prev_col: Option<[char; 6]> = if new_column_started {
                    if is_shifted_left && curr_lc >= 1 {
                        Some(grid[curr_lc - 1])
                    } else if let Some(plc) = prev_lc {
                        if curr_lc > plc {
                            Some(grid[plc])
                        } else {
                            Some(self.prev_grid[plc])
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };

                // ----------------------------------------------------------
                // 1. Handle New Column Transition Cleanup / Finalizations
                // ----------------------------------------------------------
                if new_column_started {
                    self.vert2_counted_this_col = false;
                    self.vert3_counted_this_col = false;
                    self.vert_logged_depth = 0;
                    self.pattern_432_logged_this_col = false;

                    // Scenario 2 chain check: previous column must have ended at exact depth 2
                    if self.vert2_sets > 0 {
                        if let Some(fcol) = finished_prev_col {
                            let (fd, _) = col_bs_streak(&fcol);
                            if fd != 2 {
                                self.vert2_sets = 0;
                                self.vert2_last_time = None;
                                self.vert2_last_type = None;
                            }
                        }
                    }

                    // Finalize Chop BreakingCol (Scenarios 5 & 6) or PostBreakCol (Scenarios 7 & 8)
                    let prev_chop_state = std::mem::replace(&mut self.chop_state, ChopState::Idle);
                    match prev_chop_state {
                        ChopState::BreakingCol {
                            chop_len,
                            break_depth,
                            break_char,
                        } => {
                            // Confirm final break depth from the finished column if available
                            let final_depth = finished_prev_col
                                .map(|c| col_bs_streak(&c).0)
                                .unwrap_or(break_depth)
                                .max(break_depth);

                            if final_depth == 2 {
                                push_event(
                                    &mut events,
                                    5,
                                    format!(
                                        "Chop ({}) broke with 2 down ({}{})",
                                        chop_len, break_char, break_char
                                    ),
                                );
                            } else if final_depth == 3 {
                                push_event(
                                    &mut events,
                                    6,
                                    format!(
                                        "Chop ({}) broke with 3 down ({}{}{})",
                                        chop_len, break_char, break_char, break_char
                                    ),
                                );
                            }

                            if curr_top_char == 'B' || curr_top_char == 'S' {
                                self.chop_state = ChopState::PostBreakCol {
                                    break_depth: final_depth,
                                    next_depth: curr_v_streak.max(1),
                                    next_char: curr_top_char,
                                };
                            }
                        }
                        ChopState::PostBreakCol {
                            break_depth,
                            next_depth,
                            next_char,
                        } => {
                            let final_next = finished_prev_col
                                .map(|c| col_bs_streak(&c).0)
                                .unwrap_or(next_depth)
                                .max(next_depth);

                            if final_next == 1 {
                                push_event(
                                    &mut events,
                                    7,
                                    format!(
                                        "Post-break next col = 1 ({}) after {}-down break",
                                        next_char, break_depth
                                    ),
                                );
                            } else if final_next == 2 {
                                push_event(
                                    &mut events,
                                    8,
                                    format!(
                                        "Post-break next col = 2 ({}{}) after {}-down break",
                                        next_char, next_char, break_depth
                                    ),
                                );
                            }
                            self.chop_state = ChopState::Idle;
                        }
                        ChopState::ActiveChop { max_len } => {
                            // Still in active chop if h_chop stayed >= 4 (handled below)
                            self.chop_state = ChopState::ActiveChop { max_len };
                        }
                        ChopState::Idle => {}
                    }

                    // If After-T was already tracking a column, starting a new column ends it
                    if matches!(self.after_t, AfterTState::Tracking { .. }) {
                        self.after_t = AfterTState::Idle;
                    }
                }

                // ----------------------------------------------------------
                // 2. Scenario 2: 3 Sets of 2-Verticals (30m gap)
                // ----------------------------------------------------------
                if (curr_top_char == 'B' || curr_top_char == 'S')
                    && curr_v_streak == 2
                    && !self.vert2_counted_this_col
                {
                    self.vert2_counted_this_col = true;
                    let within_window = self
                        .vert2_last_time
                        .map(|t| now.saturating_duration_since(t).as_secs() <= SET_WINDOW_SECS)
                        .unwrap_or(false);
                    let alternating = self
                        .vert2_last_type
                        .map(|prev_t| prev_t != curr_top_char)
                        .unwrap_or(true);

                    if within_window && alternating {
                        self.vert2_sets += 1;
                    } else {
                        self.vert2_sets = 1;
                    }

                    self.vert2_last_type = Some(curr_top_char);
                    self.vert2_last_time = Some(now);

                    if self.vert2_sets >= 3 {
                        let label = side_label(curr_top_char);
                        push_event(
                            &mut events,
                            2,
                            format!("3x Double-Vertical Sets (30m) — ended on {}x2", label),
                        );
                        self.vert2_sets = 0;
                        self.vert2_last_time = None;
                        self.vert2_last_type = None;
                    }
                } else if curr_v_streak >= 3 {
                    // 3rd vertical drop invalidates double-vertical chain
                    self.vert2_sets = 0;
                    self.vert2_last_time = None;
                    self.vert2_last_type = None;
                }

                // ----------------------------------------------------------
                // 3. Scenarios 3 & 4 & Chop Break Detection
                // ----------------------------------------------------------
                if h_chop >= 4 {
                    match &mut self.chop_state {
                        ChopState::ActiveChop { max_len } => {
                            if h_chop > *max_len {
                                *max_len = h_chop;
                                push_event(
                                    &mut events,
                                    4,
                                    format!(
                                        "{}x Horizontal Chop Continuation (last: {})",
                                        h_chop,
                                        side_label(curr_top_char)
                                    ),
                                );
                            }
                        }
                        _ => {
                            push_event(
                                &mut events,
                                3,
                                format!(
                                    "{}x Strict Horizontal Chop (last: {})",
                                    h_chop,
                                    side_label(curr_top_char)
                                ),
                            );
                            self.chop_state = ChopState::ActiveChop { max_len: h_chop };
                        }
                    }
                } else {
                    match &mut self.chop_state {
                        ChopState::ActiveChop { max_len } => {
                            if !new_column_started
                                && curr_v_streak >= 2
                                && (curr_top_char == 'B' || curr_top_char == 'S')
                            {
                                // Chop broke vertically downward in the current column!
                                let cl = *max_len;
                                self.chop_state = ChopState::BreakingCol {
                                    chop_len: cl,
                                    break_depth: curr_v_streak,
                                    break_char: curr_top_char,
                                };
                            } else {
                                // Broke via Triple or non-vertical interruption
                                self.chop_state = ChopState::Idle;
                            }
                        }
                        ChopState::BreakingCol { break_depth, .. } => {
                            if curr_v_streak > *break_depth {
                                *break_depth = curr_v_streak;
                            }
                        }
                        ChopState::PostBreakCol { next_depth, .. } => {
                            if curr_v_streak > *next_depth {
                                *next_depth = curr_v_streak;
                            }
                        }
                        ChopState::Idle => {}
                    }
                }

                // ----------------------------------------------------------
                // 4. Scenarios 9 & 10: 3-Vertical Sets (3 sets alert, 4th history, 30m gap)
                // ----------------------------------------------------------
                if (curr_top_char == 'B' || curr_top_char == 'S')
                    && curr_v_streak == 3
                    && !self.vert3_counted_this_col
                {
                    self.vert3_counted_this_col = true;
                    let within_window = self
                        .vert3_last_time
                        .map(|t| now.saturating_duration_since(t).as_secs() <= SET_WINDOW_SECS)
                        .unwrap_or(false);

                    if within_window {
                        self.vert3_sets += 1;
                    } else {
                        self.vert3_sets = 1;
                    }
                    self.vert3_last_time = Some(now);

                    if self.vert3_sets == 3 {
                        push_event(
                            &mut events,
                            9,
                            format!(
                                "3x Vertical-3 Sets (30m) — ended on {}x3",
                                side_label(curr_top_char)
                            ),
                        );
                    } else if self.vert3_sets >= 4 {
                        push_event(
                            &mut events,
                            10,
                            format!(
                                "4x Vertical-3 Sets (30m) — ended on {}x3",
                                side_label(curr_top_char)
                            ),
                        );
                        self.vert3_sets = 0;
                        self.vert3_last_time = None;
                    }
                } else if curr_v_streak >= 4 {
                    self.vert3_sets = 0;
                    self.vert3_last_time = None;
                }

                // ----------------------------------------------------------
                // 5. Scenarios 21, 11 & 12: Vertical 3 Streak, 4 Streak & 5+ Continuation
                // ----------------------------------------------------------
                if (curr_top_char == 'B' || curr_top_char == 'S') && curr_v_streak >= 3 {
                    if curr_v_streak == 3 && self.vert_logged_depth < 3 {
                        self.vert_logged_depth = 3;
                        push_event(
                            &mut events,
                            21,
                            format!("3x Vertical {} Streak!", side_label(curr_top_char)),
                        );
                    } else if curr_v_streak == 4 && self.vert_logged_depth < 4 {
                        self.vert_logged_depth = 4;
                        push_event(
                            &mut events,
                            11,
                            format!("4x Vertical {} Streak!", side_label(curr_top_char)),
                        );
                    } else if curr_v_streak >= 5
                        && self.vert_logged_depth >= 4
                        && curr_v_streak > self.vert_logged_depth
                    {
                        self.vert_logged_depth = curr_v_streak;
                        push_event(
                            &mut events,
                            12,
                            format!(
                                "{}x Vertical {} Continuation",
                                curr_v_streak,
                                side_label(curr_top_char)
                            ),
                        );
                    }
                }

                // ----------------------------------------------------------
                // 6. Scenarios 13–17: After Triple (T) -> 3..6 Verticals & Double Triple (T -> T)
                // ----------------------------------------------------------
                if last_cell_char == 'T' {
                    if matches!(self.after_t, AfterTState::Armed) {
                        push_event(
                            &mut events,
                            17,
                            "Double Triple (T -> T) Back-to-Back!".into(),
                        );
                    }
                    self.after_t = AfterTState::Armed;
                } else if last_cell_char == 'B' || last_cell_char == 'S' {
                    if matches!(self.after_t, AfterTState::Armed) {
                        self.after_t = AfterTState::Tracking {
                            side: last_cell_char,
                            logged_depth: 0,
                        };
                    }

                    if let AfterTState::Tracking {
                        side,
                        ref mut logged_depth,
                    } = self.after_t
                    {
                        if last_cell_char != side {
                            self.after_t = AfterTState::Idle;
                        } else {
                            let run_len = trailing_vertical_run(&grid[curr_lc], side);
                            if run_len >= 3 && *logged_depth < 3 {
                                *logged_depth = 3;
                                push_event(
                                    &mut events,
                                    13,
                                    format!("After Triple (T) -> 3x Vertical {}!", side_label(side)),
                                );
                            }
                            if run_len >= 4 && *logged_depth < 4 {
                                *logged_depth = 4;
                                push_event(
                                    &mut events,
                                    14,
                                    format!("After Triple (T) -> 4x Vertical {}", side_label(side)),
                                );
                            }
                            if run_len >= 5 && *logged_depth < 5 {
                                *logged_depth = 5;
                                push_event(
                                    &mut events,
                                    15,
                                    format!("After Triple (T) -> 5x Vertical {}", side_label(side)),
                                );
                            }
                            if run_len >= 6 && *logged_depth < 6 {
                                *logged_depth = 6;
                                push_event(
                                    &mut events,
                                    16,
                                    format!("After Triple (T) -> 6x Vertical {}", side_label(side)),
                                );
                            }
                        }
                    }
                }

                // ----------------------------------------------------------
                // 7. Scenario 18: 4 Single Tokens Between Opposite Sets
                //    e.g., S -> BB -> S -> BBB -> S -> BB -> S (or mirror with B singles)
                // ----------------------------------------------------------
                if new_column_started
                    && curr_v_streak == 1
                    && (curr_top_char == 'B' || curr_top_char == 'S')
                {
                    let (single_count, saw_other_set) =
                        count_singles_between_sets(grid, curr_lc, curr_top_char);
                    if single_count == 4 && saw_other_set {
                        let other_ch = if curr_top_char == 'B' { 'S' } else { 'B' };
                        push_event(
                            &mut events,
                            18,
                            format!(
                                "4 Single {}s between {} sets!",
                                side_label(curr_top_char),
                                side_label(other_ch)
                            ),
                        );
                    }
                }

                // ----------------------------------------------------------
                // 8. Scenarios 19 & 20: Consecutive 4-3-2 and 3-4-2 Vertical Patterns
                //    Strict consecutive B/S columns with zero interruptions in between.
                // ----------------------------------------------------------
                if (curr_top_char == 'B' || curr_top_char == 'S')
                    && curr_v_streak == 2
                    && curr_total_depth == 2
                    && !self.pattern_432_logged_this_col
                    && curr_lc >= 2
                {
                    let (d_m2, top_m2) = col_bs_streak(&grid[curr_lc - 2]);
                    let (tot_m2, _) = col_depth_and_last(&grid[curr_lc - 2]);
                    let (d_m1, top_m1) = col_bs_streak(&grid[curr_lc - 1]);
                    let (tot_m1, _) = col_depth_and_last(&grid[curr_lc - 1]);

                    let pure_alternating = (top_m2 == 'B' || top_m2 == 'S')
                        && (top_m1 == 'B' || top_m1 == 'S')
                        && top_m2 != top_m1
                        && top_m1 != curr_top_char
                        && d_m2 == tot_m2
                        && d_m1 == tot_m1;

                    if pure_alternating {
                        if d_m2 == 4 && d_m1 == 3 {
                            self.pattern_432_logged_this_col = true;
                            push_event(
                                &mut events,
                                19,
                                format!(
                                    "4-3-2 Pattern! ({}×4 → {}×3 → {}×2)",
                                    top_m2, top_m1, curr_top_char
                                ),
                            );
                        } else if d_m2 == 3 && d_m1 == 4 {
                            self.pattern_432_logged_this_col = true;
                            push_event(
                                &mut events,
                                20,
                                format!(
                                    "3-4-2 Pattern! ({}×3 → {}×4 → {}×2)",
                                    top_m2, top_m1, curr_top_char
                                ),
                            );
                        }
                    }
                }
            }
        }

        self.prev_grid = grid.to_vec();
        self.current_status(grid, now, events, lc.is_some())
    }

    fn reset_trackers(&mut self) {
        self.vert2_sets = 0;
        self.vert2_last_time = None;
        self.vert2_counted_this_col = false;
        self.vert2_last_type = None;
        self.chop_state = ChopState::Idle;
        self.vert3_sets = 0;
        self.vert3_last_time = None;
        self.vert3_counted_this_col = false;
        self.vert_logged_depth = 0;
        self.after_t = AfterTState::Idle;
        self.pattern_432_logged_this_col = false;
    }

    fn current_status(
        &self,
        grid: &[[char; 6]],
        now: Instant,
        events: Vec<DetectedEvent>,
        roadmap_valid: bool,
    ) -> EngineSnapshot {
        let mut vertical_streak = 0;
        let mut vertical_type = String::from("-");
        let mut horizontal_chop = 0;
        let mut last_cell = String::from("-");

        if let Some(lc) = last_non_empty_col(grid) {
            let (_, last_ch) = col_depth_and_last(&grid[lc]);
            last_cell = last_ch.to_string();
            let (vs, top_ch) = col_bs_streak(&grid[lc]);
            vertical_streak = vs;
            if top_ch == 'B' || top_ch == 'S' {
                vertical_type = top_ch.to_string();
            }
            horizontal_chop = compute_horizontal_chop(grid, lc);
        }

        EngineSnapshot {
            vertical_streak,
            vertical_type,
            vert2_sets: self.vert2_sets,
            vert2_remaining_secs: self.vert2_remaining(now),
            vert3_sets: self.vert3_sets,
            vert3_remaining_secs: self.vert3_remaining(now),
            horizontal_chop,
            after_t_armed: !matches!(self.after_t, AfterTState::Idle),
            roadmap_valid,
            last_cell,
            events,
        }
    }
}

/// Validates that the sampled matrix actually looks like a real Sic Bo roadmap
/// rather than a white screen, login modal, lobby page, or occluded window.
/// In Sic Bo, adjacent columns strictly alternate between B and S at row 0
/// (except where T appears); multiple adjacent identical B/S columns or
/// widespread solid-white (all-'S') columns indicate non-roadmap pixels.
pub fn is_valid_roadmap(grid: &[[char; 6]]) -> bool {
    let mut non_empty_cols = 0usize;
    let mut same_top_adjacent = 0usize;
    let mut full_white_cols = 0usize;
    let mut prev_top: Option<char> = None;

    for col in grid {
        let top = col[0];
        if top != 'E' {
            non_empty_cols += 1;
            if let Some(pt) = prev_top {
                if (top == 'B' || top == 'S') && top == pt {
                    same_top_adjacent += 1;
                }
            }
            prev_top = Some(top);

            if col.iter().all(|&c| c == 'S') {
                full_white_cols += 1;
            }
        } else {
            prev_top = None;
        }
    }

    if non_empty_cols == 0 {
        return false;
    }

    // 2+ adjacent columns with the exact same top B/S color is impossible on a live roadmap
    if same_top_adjacent >= 2 {
        return false;
    }

    // 2+ columns completely solid white ('S' x 6) means a white overlay/page is covering the grid
    if full_white_cols >= 2 {
        return false;
    }

    true
}

fn push_event(events: &mut Vec<DetectedEvent>, id: i32, details: String) {
    if let Some(def) = scenario_meta(id) {
        events.push(DetectedEvent {
            scenario_id: def.id,
            title: def.title,
            details,
            triggers_alert: def.triggers_alert,
        });
    }
}

fn side_label(ch: char) -> &'static str {
    match ch {
        'B' => "BIG",
        'S' => "SMALL",
        'T' => "TRIPLE",
        _ => "-",
    }
}

fn last_non_empty_col(grid: &[[char; 6]]) -> Option<usize> {
    for c in (0..grid.len()).rev() {
        if grid[c][0] != 'E' {
            return Some(c);
        }
    }
    None
}

fn col_depth_and_last(col: &[char; 6]) -> (usize, char) {
    let mut depth = 0;
    let mut last = 'E';
    for r in 0..6 {
        if col[r] != 'E' {
            depth = r + 1;
            last = col[r];
        }
    }
    (depth, last)
}

fn col_bs_streak(col: &[char; 6]) -> (usize, char) {
    let top = col[0];
    if top != 'B' && top != 'S' {
        return (0, top);
    }
    let mut count = 0;
    for r in 0..6 {
        if col[r] == top {
            count += 1;
        } else {
            break;
        }
    }
    (count, top)
}

fn trailing_vertical_run(col: &[char; 6], target: char) -> usize {
    let mut bottom = None;
    for r in (0..6).rev() {
        if col[r] != 'E' {
            bottom = Some(r);
            break;
        }
    }
    let Some(mut idx) = bottom else {
        return 0;
    };
    let mut count = 0;
    loop {
        if col[idx] == target {
            count += 1;
        } else {
            break;
        }
        if idx == 0 {
            break;
        }
        idx -= 1;
    }
    count
}

fn compute_horizontal_chop(grid: &[[char; 6]], lc: usize) -> usize {
    let mut chop_count = 0;
    let mut expected: Option<char> = None;

    for c in (0..=lc).rev() {
        let r0 = grid[c][0];
        let r1 = grid[c][1];
        if (r0 != 'B' && r0 != 'S') || r1 != 'E' {
            break;
        }
        if let Some(exp) = expected {
            if r0 == exp {
                chop_count += 1;
                expected = Some(if r0 == 'B' { 'S' } else { 'B' });
            } else {
                break;
            }
        } else {
            chop_count = 1;
            expected = Some(if r0 == 'B' { 'S' } else { 'B' });
        }
    }
    chop_count
}

/// Counts consecutive single-token columns (exact depth 1) of `target` walking
/// right-to-left from `lc`, separated by opposite-side columns.
/// Returns `(single_count, saw_opposite_multi_set)` where `saw_opposite_multi_set`
/// is true when at least one separating opposite column has depth >= 2.
fn count_singles_between_sets(grid: &[[char; 6]], lc: usize, target: char) -> (usize, bool) {
    let other = if target == 'B' { 'S' } else { 'B' };
    let mut single_count = 0usize;
    let mut saw_other_set = false;
    let mut c = lc;

    loop {
        let (depth, top) = col_bs_streak(&grid[c]);
        if top == target {
            if depth == 1 {
                single_count += 1;
            } else {
                break;
            }
        } else if top == other {
            if depth >= 2 {
                saw_other_set = true;
            }
        } else {
            break;
        }

        if c == 0 {
            break;
        }
        c -= 1;
    }

    (single_count, saw_other_set)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn empty_grid(cols: usize) -> Vec<[char; 6]> {
        vec![['E'; 6]; cols]
    }

    #[test]
    fn scenario_2_three_double_vertical_sets_within_50s() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        engine.evaluate(&g, t0); // init empty

        // Col 0: B, B
        g[0][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(1));
        g[0][1] = 'B';
        let s = engine.evaluate(&g, t0 + Duration::from_secs(2));
        assert_eq!(s.vert2_sets, 1);
        assert!(s.events.is_empty());

        // Col 1: S, S (within 50s)
        g[1][0] = 'S';
        engine.evaluate(&g, t0 + Duration::from_secs(10));
        g[1][1] = 'S';
        let s = engine.evaluate(&g, t0 + Duration::from_secs(12));
        assert_eq!(s.vert2_sets, 2);
        assert!(s.events.is_empty());

        // Col 2: B, B (within 50s -> triggers Scenario 2!)
        g[2][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(20));
        g[2][1] = 'B';
        let s = engine.evaluate(&g, t0 + Duration::from_secs(22));
        assert!(s.events.iter().any(|e| e.scenario_id == 2 && e.triggers_alert));
    }

    #[test]
    fn scenarios_3_4_5_7_chop_continuation_break2_next1() {
        let mut engine = ScenarioEngine::new(18);
        let t0 = Instant::now();
        let mut g = empty_grid(18);
        engine.evaluate(&g, t0);

        // B, S, B, S -> Scenario 3 (Alert)
        g[0][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(1));
        g[1][0] = 'S';
        engine.evaluate(&g, t0 + Duration::from_secs(2));
        g[2][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(3));
        g[3][0] = 'S';
        let s3 = engine.evaluate(&g, t0 + Duration::from_secs(4));
        assert!(s3.events.iter().any(|e| e.scenario_id == 3 && e.triggers_alert));

        // 5th chop -> Scenario 4 (History only)
        g[4][0] = 'B';
        let s4 = engine.evaluate(&g, t0 + Duration::from_secs(5));
        assert!(s4.events.iter().any(|e| e.scenario_id == 4 && !e.triggers_alert));

        // Break with 2 down on col 4 (B, B)
        g[4][1] = 'B';
        let sb = engine.evaluate(&g, t0 + Duration::from_secs(6));
        assert!(sb.events.is_empty()); // waits to confirm it's 2 and not 3

        // Next col 5 starts with S -> confirms Scenario 5 (break 2)
        g[5][0] = 'S';
        let s5 = engine.evaluate(&g, t0 + Duration::from_secs(7));
        assert!(s5.events.iter().any(|e| e.scenario_id == 5 && !e.triggers_alert));

        // Col 6 starts with B -> confirms Col 5 had depth 1 -> Scenario 7!
        g[6][0] = 'B';
        let s7 = engine.evaluate(&g, t0 + Duration::from_secs(8));
        assert!(s7.events.iter().any(|e| e.scenario_id == 7 && !e.triggers_alert));
    }

    #[test]
    fn scenarios_6_and_8_chop_break3_and_next2() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        engine.evaluate(&g, t0);

        for (i, ch) in ['S', 'B', 'S', 'B'].iter().enumerate() {
            g[i][0] = *ch;
            engine.evaluate(&g, t0 + Duration::from_secs(i as u64 + 1));
        }

        // Break with 3 down on col 3 (B, B, B)
        g[3][1] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(5));
        g[3][2] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(6));

        // Col 4 starts with S -> confirms Scenario 6 (break 3, NOT 5!)
        g[4][0] = 'S';
        let s6 = engine.evaluate(&g, t0 + Duration::from_secs(7));
        assert!(s6.events.iter().any(|e| e.scenario_id == 6 && !e.triggers_alert));
        assert!(!s6.events.iter().any(|e| e.scenario_id == 5));

        // Col 4 gets second S
        g[4][1] = 'S';
        engine.evaluate(&g, t0 + Duration::from_secs(8));

        // Col 5 starts with B -> confirms Col 4 had depth 2 -> Scenario 8!
        g[5][0] = 'B';
        let s8 = engine.evaluate(&g, t0 + Duration::from_secs(9));
        assert!(s8.events.iter().any(|e| e.scenario_id == 8 && !e.triggers_alert));
    }

    #[test]
    fn scenarios_9_and_10_vert3_sets() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        engine.evaluate(&g, t0);

        let sides = ['B', 'S', 'B', 'S'];
        for (col_idx, side) in sides.iter().enumerate() {
            for r in 0..3 {
                g[col_idx][r] = *side;
                let s = engine.evaluate(&g, t0 + Duration::from_secs((col_idx * 10 + r) as u64 + 1));
                if col_idx == 2 && r == 2 {
                    assert!(s.events.iter().any(|e| e.scenario_id == 9 && e.triggers_alert));
                }
                if col_idx == 3 && r == 2 {
                    assert!(s.events.iter().any(|e| e.scenario_id == 10 && !e.triggers_alert));
                }
            }
        }
    }

    #[test]
    fn scenarios_11_and_12_vertical_4_and_continuation() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        engine.evaluate(&g, t0);

        for r in 0..6 {
            g[0][r] = 'S';
            let s = engine.evaluate(&g, t0 + Duration::from_secs(r as u64 + 1));
            if r == 3 {
                assert!(s.events.iter().any(|e| e.scenario_id == 11 && e.triggers_alert));
            } else if r == 4 || r == 5 {
                assert!(s.events.iter().any(|e| e.scenario_id == 12 && !e.triggers_alert));
            }
        }
    }

    #[test]
    fn scenarios_13_14_15_16_after_triple() {
        let mut engine = ScenarioEngine::new(18);
        let t0 = Instant::now();
        let mut g = empty_grid(18);
        engine.evaluate(&g, t0);

        // Triple lands in col 0 -> should NOT alert on T alone!
        g[0][0] = 'T';
        let st = engine.evaluate(&g, t0 + Duration::from_secs(1));
        assert!(st.events.is_empty());
        assert!(st.after_t_armed);

        // Next col 1 drops 6 vertical B's
        for r in 0..6 {
            g[1][r] = 'B';
            let s = engine.evaluate(&g, t0 + Duration::from_secs(r as u64 + 2));
            match r {
                2 => assert!(s.events.iter().any(|e| e.scenario_id == 13 && e.triggers_alert)),
                3 => assert!(s.events.iter().any(|e| e.scenario_id == 14 && !e.triggers_alert)),
                4 => assert!(s.events.iter().any(|e| e.scenario_id == 15 && !e.triggers_alert)),
                5 => assert!(s.events.iter().any(|e| e.scenario_id == 16 && !e.triggers_alert)),
                _ => {}
            }
        }
    }

    #[test]
    fn full_grid_left_shift_still_triggers_chop_and_break() {
        let mut engine = ScenarioEngine::new(18);
        let t0 = Instant::now();
        let mut g = empty_grid(18);
        // Fill columns 0..17 with alternating B/S/B/S... ending at col 17 = B (depth 2 so chop=0 initially)
        for c in 0..18 {
            g[c][0] = if c % 2 == 0 { 'B' } else { 'S' };
            g[c][1] = g[c][0];
        }
        engine.evaluate(&g, t0); // baseline

        // Shift left 4 times with single-token alternating drops -> should trigger Scenario 3!
        let shifts = ['S', 'B', 'S', 'B'];
        let mut triggered_s3 = false;
        for (i, ch) in shifts.iter().enumerate() {
            g.remove(0);
            let mut new_col = ['E'; 6];
            new_col[0] = *ch;
            g.push(new_col);
            let s = engine.evaluate(&g, t0 + Duration::from_secs(i as u64 + 1));
            if s.events.iter().any(|e| e.scenario_id == 3 && e.triggers_alert) {
                triggered_s3 = true;
            }
        }
        assert!(triggered_s3);
    }

    #[test]
    fn white_screen_occlusion_never_triggers_false_scenario_12() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        // Normal alternating roadmap
        g[0][0] = 'B';
        g[1][0] = 'S';
        g[2][0] = 'B';
        engine.evaluate(&g, t0);

        // Simulate white popup / login screen covering the entire roadmap (all 'S')
        let white_screen = vec![['S'; 6]; 19];
        let snap = engine.evaluate(&white_screen, t0 + Duration::from_secs(1));
        assert!(!snap.roadmap_valid);
        assert!(snap.events.is_empty());

        // Simulate partial white tooltip covering just rightmost column (jumping depth 1 -> 6)
        let mut g_jump = g.clone();
        g_jump[2] = ['S'; 6];
        let snap2 = engine.evaluate(&g_jump, t0 + Duration::from_secs(2));
        assert!(!snap2.roadmap_valid);
        assert!(snap2.events.is_empty());
    }

    #[test]
    fn scenario_17_double_triple_back_to_back() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        engine.evaluate(&g, t0);

        // First Triple
        g[0][0] = 'T';
        let s1 = engine.evaluate(&g, t0 + Duration::from_secs(1));
        assert!(s1.events.is_empty());

        // Back-to-back second Triple in next column -> fires #17 (Alert + History)!
        g[1][0] = 'T';
        let s2 = engine.evaluate(&g, t0 + Duration::from_secs(2));
        assert!(s2.events.iter().any(|e| e.scenario_id == 17 && e.triggers_alert));

        // B lands, then another T lands -> NOT consecutive -> must NOT fire #17!
        g[2][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(3));
        g[3][0] = 'T';
        let s3 = engine.evaluate(&g, t0 + Duration::from_secs(4));
        assert!(!s3.events.iter().any(|e| e.scenario_id == 17));

        // Stacked second T directly under T -> fires #17!
        g[3][1] = 'T';
        let s4 = engine.evaluate(&g, t0 + Duration::from_secs(5));
        assert!(s4.events.iter().any(|e| e.scenario_id == 17 && e.triggers_alert));
    }

    #[test]
    fn scenario_18_four_singles_between_sets() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        engine.evaluate(&g, t0);

        // S -> BB -> S -> BBB -> S -> BB -> S (4th single S fires #18!)
        g[0][0] = 'S';
        engine.evaluate(&g, t0 + Duration::from_secs(1));
        g[1][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(2));
        g[1][1] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(3));
        g[2][0] = 'S';
        engine.evaluate(&g, t0 + Duration::from_secs(4));
        g[3][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(5));
        g[3][1] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(6));
        g[3][2] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(7));
        g[4][0] = 'S';
        engine.evaluate(&g, t0 + Duration::from_secs(8));
        g[5][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(9));
        g[5][1] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(10));
        g[6][0] = 'S';
        let s = engine.evaluate(&g, t0 + Duration::from_secs(11));
        assert!(s.events.iter().any(|e| e.scenario_id == 18 && e.triggers_alert));

        // 5th single S should NOT re-fire #18
        g[7][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(12));
        g[7][1] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(13));
        g[8][0] = 'S';
        let s5 = engine.evaluate(&g, t0 + Duration::from_secs(14));
        assert!(!s5.events.iter().any(|e| e.scenario_id == 18));
    }

    #[test]
    fn scenario_18_rejects_pure_chop_and_double_target() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        engine.evaluate(&g, t0);

        // Pure chop S-B-S-B-S-B-S (no multi-cell B set) -> must NOT fire #18
        for (i, ch) in ['S', 'B', 'S', 'B', 'S', 'B', 'S'].iter().enumerate() {
            g[i][0] = *ch;
            let s = engine.evaluate(&g, t0 + Duration::from_secs(i as u64 + 1));
            assert!(!s.events.iter().any(|e| e.scenario_id == 18));
        }
    }

    #[test]
    fn thirty_minute_window_allows_sets_10_minutes_apart() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        engine.evaluate(&g, t0);

        // 3 sets of 2-verticals spaced 10 minutes (600s) apart -> within 30m (1800s) -> fires #2!
        g[0][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(1));
        g[0][1] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(2));

        g[1][0] = 'S';
        engine.evaluate(&g, t0 + Duration::from_secs(600));
        g[1][1] = 'S';
        engine.evaluate(&g, t0 + Duration::from_secs(601));

        g[2][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(1200));
        g[2][1] = 'B';
        let s = engine.evaluate(&g, t0 + Duration::from_secs(1201));
        assert!(s.events.iter().any(|e| e.scenario_id == 2 && e.triggers_alert));
    }

    #[test]
    fn scenario_19_vertical_4_3_2_pattern() {
        let mut engine = ScenarioEngine::new(19);
        let t0 = Instant::now();
        let mut g = empty_grid(19);
        engine.evaluate(&g, t0);

        // Col 0: 4x B
        for r in 0..4 {
            g[0][r] = 'B';
            engine.evaluate(&g, t0 + Duration::from_secs(r as u64 + 1));
        }
        // Col 1: 3x S
        for r in 0..3 {
            g[1][r] = 'S';
            engine.evaluate(&g, t0 + Duration::from_secs(10 + r as u64));
        }
        // Col 2: 2x B -> triggers #19 (Alert + History)!
        g[2][0] = 'B';
        let s1 = engine.evaluate(&g, t0 + Duration::from_secs(20));
        assert!(!s1.events.iter().any(|e| e.scenario_id == 19));
        g[2][1] = 'B';
        let s2 = engine.evaluate(&g, t0 + Duration::from_secs(21));
        assert!(s2.events.iter().any(|e| e.scenario_id == 19 && e.triggers_alert));
        assert!(!s2.events.iter().any(|e| e.scenario_id == 20));
    }

    #[test]
    fn scenario_20_vertical_3_4_2_pattern_and_no_gap_rule() {
        let mut engine = ScenarioEngine::new(18);
        let t0 = Instant::now();
        let mut g = empty_grid(18);
        engine.evaluate(&g, t0);

        // Col 0: 3x S
        for r in 0..3 {
            g[0][r] = 'S';
            engine.evaluate(&g, t0 + Duration::from_secs(r as u64 + 1));
        }
        // Col 1: 4x B
        for r in 0..4 {
            g[1][r] = 'B';
            engine.evaluate(&g, t0 + Duration::from_secs(10 + r as u64));
        }
        // Col 2: 2x S -> triggers #20 (Alert + History)!
        g[2][0] = 'S';
        engine.evaluate(&g, t0 + Duration::from_secs(20));
        g[2][1] = 'S';
        let s = engine.evaluate(&g, t0 + Duration::from_secs(21));
        assert!(s.events.iter().any(|e| e.scenario_id == 20 && e.triggers_alert));
        assert!(!s.events.iter().any(|e| e.scenario_id == 19));

        // Col 3: 5x B, Col 4: 3x S, Col 5: 2x B -> 5-3-2 must NOT trigger #19!
        for r in 0..5 {
            g[3][r] = 'B';
            engine.evaluate(&g, t0 + Duration::from_secs(30 + r as u64));
        }
        for r in 0..3 {
            g[4][r] = 'S';
            engine.evaluate(&g, t0 + Duration::from_secs(40 + r as u64));
        }
        g[5][0] = 'B';
        engine.evaluate(&g, t0 + Duration::from_secs(50));
        g[5][1] = 'B';
        let s_no = engine.evaluate(&g, t0 + Duration::from_secs(51));
        assert!(!s_no.events.iter().any(|e| e.scenario_id == 19 || e.scenario_id == 20));
    }
}
