export type PlatformCode = "1x" | "ls";

export interface Point {
  x: number;
  y: number;
}

export interface CalibrationConfig {
  grid_top_left: Point;
  grid_bottom_right: Point;
  btn_big: Point;
  btn_small: Point;
  btn_any_triple?: Point;
  chips: Record<string, Point>;
}

export interface ScanStatus {
  platform: string;
  vertical_streak: number;
  vertical_type: string;
  vert2_sets: number;
  vert2_remaining_secs: number;
  vert3_sets: number;
  vert3_remaining_secs: number;
  horizontal_chop: number;
  after_t_armed: boolean;
  alert_triggered: boolean;
  alert_reason: string;
  alert_scenario_id: number | null;
  alert_record_id: number | null;
  last_cell: string;
}

export interface HistoryRecord {
  id: number;
  platform: string;
  scenario_id: number;
  scenario_title: string;
  triggers_alert: boolean;
  detected_date: string;
  detected_time: string;
  details: string;
  bet_side: string | null;
  chip_amount: number | null;
  bet_status: "WIN" | "LOSS" | "MISS";
}

export interface ScenarioStatSummary {
  scenario_id: number;
  code: string;
  title: string;
  description: string;
  category: string;
  triggers_alert: boolean;
  is_active: boolean;
  total_count: number;
  win_count: number;
  loss_count: number;
  miss_count: number;
}

export interface DbStatus {
  connected: boolean;
  database: string;
  message: string;
}

export interface BetPromptPayload {
  record_id: number;
  scenario_id: number;
  scenario_title: string;
  bet_side: string;
  chip_amount: number;
  source: string;
}

export interface SessionWarningPayload {
  platform: string;
  active: boolean;
  reason: string;
}

export interface ScenarioGroupConfig {
  id: string;
  title: string;
  subtitle: string;
  scenarioIds: number[];
}

export const DASHBOARD_SCENARIO_GROUPS: ScenarioGroupConfig[] = [
  {
    id: "double-and-chop-alert",
    title: "Double Verticals & Horizontal Chop Alert",
    subtitle: "Scenarios #2 – #3",
    scenarioIds: [2, 3],
  },
  {
    id: "chop-continuation-breaks",
    title: "Horizontal Chop Continuation & Breaks",
    subtitle: "Scenarios #4 – #8",
    scenarioIds: [4, 5, 6, 7, 8],
  },
  {
    id: "vertical-sets-and-streaks",
    title: "3-Vertical Sets & Vertical Streaks",
    subtitle: "Scenarios #9 – #12, #21",
    scenarioIds: [21, 9, 10, 11, 12],
  },
  {
    id: "after-triple",
    title: "After Triple (T) & Double Triple Scenarios",
    subtitle: "Scenarios #13 – #17",
    scenarioIds: [13, 14, 15, 16, 17],
  },
  {
    id: "single-tokens-between-sets",
    title: "Single Tokens Between Sets",
    subtitle: "Scenario #18",
    scenarioIds: [18],
  },
  {
    id: "vertical-432-342",
    title: "4 → 3 → 2 & 3 → 4 → 2 Vertical Patterns",
    subtitle: "Scenarios #19 – #20",
    scenarioIds: [19, 20],
  },
];

export interface PlatformMeta {
  code: PlatformCode;
  name: string;
  shortName: string;
  logo: string;
  brandDark: string;
  brandAccent: string;
  brandAccentSoft: string;
  playLabel: string;
  gridCols: number;
  chips: number[];
  defaultChip: number;
  clickHint: string;
}

export const PLATFORMS: Record<PlatformCode, PlatformMeta> = {
  "1x": {
    code: "1x",
    name: "1xBet Mega Sic Bo",
    shortName: "1XBET",
    logo: "/logos/1x.png",
    brandDark: "#002b6b",
    brandAccent: "#0095ff",
    brandAccentSoft: "#e0f2fe",
    playLabel: "Play Sic bo game in 1xbet",
    gridCols: 19,
    chips: [50, 250, 500, 2500],
    defaultChip: 50,
    clickHint: "Clicks BIG/SMALL box -> Chip",
  },
  ls: {
    code: "ls",
    name: "LS Bet Sic Bo",
    shortName: "LS.BET",
    logo: "/logos/ls.jpg",
    brandDark: "#064e2e",
    brandAccent: "#16a34a",
    brandAccentSoft: "#dcfce7",
    playLabel: "Play Sic bo game in LS Bet",
    gridCols: 18,
    chips: [25, 100, 250, 500, 1000],
    defaultChip: 25,
    clickHint: "Clicks Chip -> BIG/SMALL box",
  },
};

export const WHAT_WE_CHECK_ITEMS: string[] = [
  "3 sets of Double Verticals within 30 min (ID #2)",
  "4 → 3 → 2 and 3 → 4 → 2 Consecutive Vertical Patterns (ID #19, #20)",
  "Horizontal Chop 4 Alert, 5+ Continuations & Breaks (ID #3–#8)",
  "3 & 4 Sets of Triple Verticals within 30 min (ID #9, #10)",
  "4 Vertical Streak Alert & 5+ Continuations (ID #11, #12)",
  "After Triple (T) -> 3–6 Verticals & Double Triple T->T (ID #13–#17)",
  "4 Single Tokens (S or B) Between Opposite Sets (ID #18)",
];

export function formatChip(val: number): string {
  return val >= 1000 ? `${val / 1000}K` : `${val}`;
}

export function formatCountdown(secs: number): string {
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  return `${m}:${String(s).padStart(2, "0")}`;
}
