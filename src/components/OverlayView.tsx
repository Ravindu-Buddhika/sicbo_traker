import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  BetPromptPayload,
  CalibrationConfig,
  PLATFORMS,
  PlatformCode,
  Point,
  ScanStatus,
  SessionWarningPayload,
  formatChip,
  formatCountdown,
} from "../types/tracker";

interface OverlayProps {
  platform: PlatformCode;
}

interface CalStep {
  key: string;
  label: string;
  isChip?: boolean;
}

function buildCalibrationSteps(platform: PlatformCode): CalStep[] {
  const meta = PLATFORMS[platform];
  const steps: CalStep[] = [
    { key: "grid_top_left", label: "1. Roadmap Top-Left Circle (Col 1, Row 1)" },
    {
      key: "grid_bottom_right",
      label: `2. Roadmap Bottom-Right Circle (Col ${meta.gridCols}, Row 6)`,
    },
    { key: "btn_small", label: "3. SMALL Bet Box" },
    { key: "btn_big", label: "4. BIG Bet Box" },
    { key: "btn_any_triple", label: "5. ANY TRIPLE Bet Box" },
  ];

  meta.chips.forEach((chip, idx) => {
    steps.push({
      key: String(chip),
      label: `${idx + 6}. Chip [${formatChip(chip)}]`,
      isChip: true,
    });
  });

  return steps;
}

function defaultCalibration(platform: PlatformCode): CalibrationConfig {
  const chips: Record<string, Point> = {};
  for (const c of PLATFORMS[platform].chips) {
    chips[String(c)] = { x: 0, y: 0 };
  }
  return {
    grid_top_left: { x: 0, y: 0 },
    grid_bottom_right: { x: 0, y: 0 },
    btn_big: { x: 0, y: 0 },
    btn_small: { x: 0, y: 0 },
    btn_any_triple: { x: 0, y: 0 },
    chips,
  };
}

export default function OverlayView({ platform }: OverlayProps) {
  const meta = PLATFORMS[platform];
  const calStorageKey = `sicbo_cal_${platform}`;
  const userStorageKey = `sicbo_user_${platform}`;
  const passStorageKey = `sicbo_pass_${platform}`;

  const calSteps = useMemo(() => buildCalibrationSteps(platform), [platform]);

  const [isRunning, setIsRunning] = useState(false);
  const [selectedChip, setSelectedChip] = useState<number>(meta.defaultChip);
  const [selectedTripleChip, setSelectedTripleChip] = useState<number>(meta.defaultChip);
  const [showLoginModal, setShowLoginModal] = useState(false);
  const [calibratingStep, setCalibratingStep] = useState<number | null>(null);
  const [isRinging, setIsRinging] = useState(false);
  const [alertReason, setAlertReason] = useState("");
  const [sessionWarning, setSessionWarning] = useState<string>("");
  const [betPrompt, setBetPrompt] = useState<BetPromptPayload | null>(null);

  const [status, setStatus] = useState<ScanStatus>({
    platform,
    vertical_streak: 0,
    vertical_type: "-",
    vert2_sets: 0,
    vert2_remaining_secs: 0,
    vert3_sets: 0,
    vert3_remaining_secs: 0,
    horizontal_chop: 0,
    after_t_armed: false,
    alert_triggered: false,
    alert_reason: "",
    alert_scenario_id: null,
    alert_record_id: null,
    last_cell: "-",
  });

  const [config, setConfig] = useState<CalibrationConfig>(() => {
    try {
      const saved = localStorage.getItem(calStorageKey);
      if (saved) return JSON.parse(saved);
    } catch {
      // fall through
    }
    return defaultCalibration(platform);
  });

  const [username, setUsername] = useState(() => localStorage.getItem(userStorageKey) || "");
  const [password, setPassword] = useState(() => localStorage.getItem(passStorageKey) || "");
  const ringIntervalRef = useRef<number | null>(null);
  const sessionIntervalRef = useRef<number | null>(null);

  useEffect(() => {
    invoke("save_calibration", { platform, config }).catch(console.error);
  }, [platform, config]);

  useEffect(() => {
    invoke("set_selected_chip", { chip: selectedChip }).catch(console.error);
  }, [selectedChip]);

  useEffect(() => {
    invoke("set_selected_triple_chip", { chip: selectedTripleChip }).catch(console.error);
  }, [selectedTripleChip]);

  const playRingBurst = () => {
    try {
      const ctx = new AudioContext();
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "square";
      osc.frequency.setValueAtTime(880, ctx.currentTime);
      osc.frequency.setValueAtTime(1100, ctx.currentTime + 0.15);
      gain.gain.setValueAtTime(0.32, ctx.currentTime);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start();
      osc.stop(ctx.currentTime + 0.35);
    } catch (e) {
      console.error(e);
    }
  };

  // Separate alarm sound for 3-vertical streak (Scenario #21)
  const playVert3Burst = () => {
    try {
      const ctx = new AudioContext();
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(660, ctx.currentTime);
      osc.frequency.setValueAtTime(990, ctx.currentTime + 0.12);
      osc.frequency.setValueAtTime(1320, ctx.currentTime + 0.24);
      gain.gain.setValueAtTime(0.35, ctx.currentTime);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start();
      osc.stop(ctx.currentTime + 0.42);
    } catch (e) {
      console.error(e);
    }
  };

  const startRinging = (scenarioId?: number | null) => {
    if (ringIntervalRef.current) return;
    setIsRinging(true);
    const burst = scenarioId === 21 ? playVert3Burst : playRingBurst;
    burst();
    ringIntervalRef.current = window.setInterval(burst, 650);
  };

  const stopRinging = () => {
    if (ringIntervalRef.current) {
      clearInterval(ringIntervalRef.current);
      ringIntervalRef.current = null;
    }
    setIsRinging(false);
    setAlertReason("");
    invoke("dismiss_alert").catch(console.error);
  };

  // Distinct softer two-tone descending chime for Session Lost / No Roadmap warning
  const playSessionWarningBurst = () => {
    try {
      const ctx = new AudioContext();
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(520, ctx.currentTime);
      osc.frequency.setValueAtTime(380, ctx.currentTime + 0.22);
      gain.gain.setValueAtTime(0.28, ctx.currentTime);
      gain.gain.exponentialRampToValueAtTime(0.01, ctx.currentTime + 0.55);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start();
      osc.stop(ctx.currentTime + 0.56);
    } catch (e) {
      console.error(e);
    }
  };

  const startSessionWarningSound = (reason: string) => {
    setSessionWarning(reason);
    if (sessionIntervalRef.current) return;
    playSessionWarningBurst();
    sessionIntervalRef.current = window.setInterval(playSessionWarningBurst, 1500);
  };

  const stopSessionWarningSound = (syncBackend = false) => {
    if (sessionIntervalRef.current) {
      clearInterval(sessionIntervalRef.current);
      sessionIntervalRef.current = null;
    }
    setSessionWarning("");
    if (syncBackend) {
      invoke("dismiss_alert").catch(console.error);
    }
  };

  useEffect(() => {
    const unlistenScan = listen<ScanStatus>("scan-update", (event) => {
      if (event.payload.platform !== platform) return;
      setStatus(event.payload);
      if (event.payload.alert_triggered) {
        setAlertReason(event.payload.alert_reason);
        startRinging(event.payload.alert_scenario_id);
      }
    });

    const unlistenStop = listen("stop-ringing", () => {
      stopRinging();
      stopSessionWarningSound();
    });

    const unlistenBet = listen<string>("bet-placed", (event) => {
      stopRinging();
      setAlertReason(`✅ ${event.payload} BET PLACED!`);
      setTimeout(() => setAlertReason(""), 2800);
    });

    const unlistenBetErr = listen<string>("bet-error", (event) => {
      setAlertReason(`⚠️ ${event.payload}`);
      setTimeout(() => setAlertReason(""), 4000);
    });

    const unlistenPrompt = listen<BetPromptPayload>("bet-result-prompt", (event) => {
      stopRinging();
      setBetPrompt(event.payload);
    });

    const unlistenSession = listen<SessionWarningPayload>("session-warning", (event) => {
      if (event.payload.platform !== platform) return;
      if (event.payload.active) {
        startSessionWarningSound(event.payload.reason);
      } else {
        stopSessionWarningSound();
      }
    });

    return () => {
      unlistenScan.then((f) => f());
      unlistenStop.then((f) => f());
      unlistenBet.then((f) => f());
      unlistenBetErr.then((f) => f());
      unlistenPrompt.then((f) => f());
      unlistenSession.then((f) => f());
    };
  }, [platform]);

  // Prevent Space bar from triggering focused buttons (e.g. closing/navigating) when stopping alarms
  useEffect(() => {
    const preventSpaceButtonClick = (e: KeyboardEvent) => {
      if (e.code !== "Space") return;
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA") return;
      e.preventDefault();
      if (document.activeElement instanceof HTMLElement) {
        document.activeElement.blur();
      }
    };
    window.addEventListener("keydown", preventSpaceButtonClick, true);
    return () => window.removeEventListener("keydown", preventSpaceButtonClick, true);
  }, []);

  useEffect(() => {
    if (calibratingStep === null) return;

    const handleKeyDown = async (e: KeyboardEvent) => {
      if (e.key.toLowerCase() === "c") {
        const pt = await invoke<Point>("get_mouse_position");
        const step = calSteps[calibratingStep];
        let updated: CalibrationConfig;

        if (step.isChip) {
          updated = {
            ...config,
            chips: { ...config.chips, [step.key]: pt },
          };
        } else {
          updated = {
            ...config,
            [step.key]: pt,
          };
        }

        setConfig(updated);
        localStorage.setItem(calStorageKey, JSON.stringify(updated));

        if (calibratingStep + 1 < calSteps.length) {
          setCalibratingStep(calibratingStep + 1);
        } else {
          setCalibratingStep(null);
        }
      } else if (e.key === "Escape") {
        setCalibratingStep(null);
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [calibratingStep, calSteps, config, calStorageKey]);

  const handleToggleScan = async () => {
    const nextState = !isRunning;
    await invoke("toggle_scanning", { platform, start: nextState }).catch(console.error);
    setIsRunning(nextState);
    if (!nextState) {
      stopRinging();
      stopSessionWarningSound();
    }
  };

  const handleNav = async (action: "back" | "forward" | "reload" | "home") => {
    try {
      await invoke("browser_nav", { action });
    } catch (err) {
      console.error("Nav error:", err);
    }
  };

  const handleSaveAndFillLogin = async () => {
    localStorage.setItem(userStorageKey, username);
    localStorage.setItem(passStorageKey, password);
    try {
      await invoke("auto_fill_login", { username, password });
      setShowLoginModal(false);
    } catch (err) {
      console.error("Login fill failed:", err);
    }
  };

  const handleSubmitBetOutcome = async (outcome: "WIN" | "LOSS" | "MISS") => {
    if (!betPrompt) return;
    try {
      await invoke("update_bet_result", {
        recordId: betPrompt.record_id,
        betStatus: outcome,
        betSide: betPrompt.bet_side,
        chipAmount: betPrompt.chip_amount,
      });
      setBetPrompt(null);
    } catch (err) {
      console.error("Failed saving bet outcome:", err);
    }
  };

  const handleOpenHistory = async () => {
    try {
      await invoke("open_history_window");
    } catch (err) {
      console.error(err);
    }
  };

  return (
    <div className={`overlay-shell ${isRinging ? "ringing" : ""}`}>
      {/* Header & Navigation */}
      <div>
        <div className="overlay-header">
          <div className="overlay-brand">
            <span className="overlay-brand-dot" style={{ background: meta.brandAccent }} />
            <span>{meta.shortName} TRACKER</span>
          </div>
          <div className="overlay-top-actions">
            <button
              className="ov-small-btn"
              onClick={() => setCalibratingStep(calibratingStep === null ? 0 : null)}
              title="Calibrate grid & bet positions"
            >
              ⚙ Setup
            </button>
            <button
              className="ov-small-btn"
              onClick={() => setShowLoginModal(!showLoginModal)}
              title="Auto-fill login credentials"
            >
              🔑 Login
            </button>
            <button
              className="ov-small-btn"
              onClick={handleOpenHistory}
              title="Open Live History window"
            >
              📜 History
            </button>
          </div>
        </div>

        {/* Browser Nav — Refresh reloads the direct configured game URL */}
        <div className="ov-nav-row">
          <button className="ov-nav-btn" onClick={() => handleNav("back")} title="Back">
            ←
          </button>
          <button className="ov-nav-btn" onClick={() => handleNav("forward")} title="Forward">
            →
          </button>
          <button
            className="ov-nav-btn primary"
            onClick={() => handleNav("reload")}
            title="Reload direct Sic Bo game link"
          >
            ↻ Reload Game Link
          </button>
        </div>
      </div>

      {/* Session Lost / No Roadmap Warning Banner (Separate Sound, Not Saved to DB) */}
      {sessionWarning && (
        <div className="ov-session-banner">
          <div style={{ fontWeight: 700, marginBottom: "4px" }}>⚠️ SESSION / ROADMAP LOST</div>
          <div style={{ fontSize: "11px", lineHeight: 1.35, marginBottom: "8px" }}>
            {sessionWarning}
          </div>
          <div style={{ display: "flex", gap: "6px" }}>
            <button
              className="ov-stop-ring-btn"
              style={{ marginTop: 0, color: "#92400e", flex: 1 }}
              onClick={() => stopSessionWarningSound(true)}
            >
              🔇 Dismiss (Space)
            </button>
            <button
              className="ov-stop-ring-btn"
              style={{ marginTop: 0, background: "#0f172a", color: "#fff", flex: 1 }}
              onClick={() => {
                stopSessionWarningSound(true);
                handleNav("reload");
              }}
            >
              ↻ Reload Game
            </button>
          </div>
        </div>
      )}

      {/* Alert Banner */}
      {alertReason && (
        <div className={`ov-alert-banner ${isRinging ? "" : "ok"}`}>
          <div>{isRinging ? `🔔 ${alertReason}` : alertReason}</div>
          {isRinging && (
            <button className="ov-stop-ring-btn" onClick={stopRinging}>
              🔇 STOP RINGING (Space)
            </button>
          )}
        </div>
      )}

      {/* Win / Loss Bet Outcome Prompt */}
      {betPrompt && (
        <div className="ov-bet-prompt">
          <div className="ov-bet-prompt-title">
            🎲 Bet Detected ({betPrompt.bet_side} • {betPrompt.chip_amount})
          </div>
          <div className="ov-bet-prompt-sub">
            Scenario #{betPrompt.scenario_id}: {betPrompt.scenario_title} — Did you win or lose?
          </div>
          <div className="ov-bet-prompt-actions">
            <button className="btn-win" onClick={() => handleSubmitBetOutcome("WIN")}>
              ✓ WIN
            </button>
            <button className="btn-loss" onClick={() => handleSubmitBetOutcome("LOSS")}>
              ✕ LOSS
            </button>
            <button className="btn-skip" onClick={() => handleSubmitBetOutcome("MISS")}>
              Miss
            </button>
          </div>
        </div>
      )}

      {/* Body: Calibration / Login / Live Stats */}
      {calibratingStep !== null ? (
        <div className="ov-card">
          <div style={{ fontWeight: 700, color: "#b45309", marginBottom: "6px" }}>
            CALIBRATION ({calibratingStep + 1} / {calSteps.length})
          </div>
          <div style={{ marginBottom: "8px", lineHeight: 1.45 }}>
            Hover mouse over:
            <br />
            <strong style={{ color: meta.brandDark }}>{calSteps[calibratingStep].label}</strong>
          </div>
          <div style={{ fontSize: "11px", color: "#475569" }}>
            Keep this window focused & press <strong>[C]</strong> to capture. Press <strong>[ESC]</strong> to cancel.
          </div>
        </div>
      ) : showLoginModal ? (
        <div className="ov-card" style={{ display: "flex", flexDirection: "column", gap: "8px" }}>
          <div style={{ fontWeight: 700, fontSize: "12px" }}>{meta.shortName} Auto-Fill Login</div>
          <input
            className="ov-input"
            type="text"
            placeholder={`${meta.shortName} ID / Email`}
            value={username}
            onChange={(e) => setUsername(e.target.value)}
          />
          <input
            className="ov-input"
            type="password"
            placeholder="Password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
          />
          <button
            className="ov-start-btn"
            style={{ background: meta.brandAccent, padding: "8px" }}
            onClick={handleSaveAndFillLogin}
          >
            Save & Auto-Fill
          </button>
        </div>
      ) : (
        <>
          <div className="ov-card">
            <div className="ov-stat-row">
              <span className="ov-stat-label">Status</span>
              <span
                className="ov-stat-val"
                style={{ color: isRunning ? "#15803d" : "#dc2626" }}
              >
                {isRunning ? "● SCANNING" : "■ IDLE"}
              </span>
            </div>
            <div className="ov-stat-row">
              <span className="ov-stat-label">Last Drop</span>
              <span className="ov-stat-val" style={{ color: meta.brandDark }}>
                {status.last_cell}
              </span>
            </div>
            <div className="ov-stat-row">
              <span className="ov-stat-label">Vertical Streak (4)</span>
              <span className="ov-stat-val">
                {status.vertical_streak} / 4 ({status.vertical_type})
              </span>
            </div>
            <div className="ov-stat-row">
              <span className="ov-stat-label">2-Vert Sets (#2 • 30m)</span>
              <span className="ov-stat-val">
                {status.vert2_sets} / 3
                {status.vert2_sets > 0 && status.vert2_remaining_secs > 0
                  ? ` (${formatCountdown(status.vert2_remaining_secs)})`
                  : ""}
              </span>
            </div>
            <div className="ov-stat-row">
              <span className="ov-stat-label">3-Vert Sets (#9 • 30m)</span>
              <span className="ov-stat-val">
                {status.vert3_sets} / 3
                {status.vert3_sets > 0 && status.vert3_remaining_secs > 0
                  ? ` (${formatCountdown(status.vert3_remaining_secs)})`
                  : ""}
              </span>
            </div>
            <div className="ov-stat-row">
              <span className="ov-stat-label">Horiz Chop (#3)</span>
              <span className="ov-stat-val">{status.horizontal_chop} / 4</span>
            </div>
            <div className="ov-stat-row">
              <span className="ov-stat-label">After Triple (T)</span>
              <span
                className="ov-stat-val"
                style={{ color: status.after_t_armed ? "#b45309" : "#64748b" }}
              >
                {status.after_t_armed ? "● ARMED" : "IDLE"}
              </span>
            </div>
          </div>

          {/* Chip Selector (SMALL / BIG) */}
          <div>
            <div style={{ fontSize: "11px", color: "#64748b", marginBottom: "6px", fontWeight: 600 }}>
              Small / Big Chip (LKR):
            </div>
            <div
              className="ov-chip-grid"
              style={{ gridTemplateColumns: `repeat(${meta.chips.length}, 1fr)` }}
            >
              {meta.chips.map((chip) => {
                const isSelected = selectedChip === chip;
                return (
                  <button
                    key={chip}
                    className={`ov-chip-btn ${isSelected ? "selected" : ""}`}
                    style={isSelected ? { background: meta.brandAccent } : undefined}
                    onClick={() => setSelectedChip(chip)}
                  >
                    {formatChip(chip)}
                  </button>
                );
              })}
            </div>
          </div>

          {/* Chip Selector (ANY TRIPLE) */}
          <div>
            <div style={{ fontSize: "11px", color: "#64748b", marginBottom: "6px", fontWeight: 600 }}>
              Any Triple Chip (LKR):
            </div>
            <div
              className="ov-chip-grid"
              style={{ gridTemplateColumns: `repeat(${meta.chips.length}, 1fr)` }}
            >
              {meta.chips.map((chip) => {
                const isSelected = selectedTripleChip === chip;
                return (
                  <button
                    key={chip}
                    className={`ov-chip-btn ${isSelected ? "selected" : ""}`}
                    style={isSelected ? { background: "#b45309" } : undefined}
                    onClick={() => setSelectedTripleChip(chip)}
                  >
                    {formatChip(chip)}
                  </button>
                );
              })}
            </div>
          </div>

          <div style={{ fontSize: "11px", color: "#64748b", textAlign: "center" }}>
            Hotkeys: <strong style={{ color: "#0f172a" }}>[+] BIG</strong> •{" "}
            <strong style={{ color: "#0f172a" }}>[-] SMALL</strong> •{" "}
            <strong style={{ color: "#0f172a" }}>[*] TRIPLE</strong> •{" "}
            <strong style={{ color: "#0f172a" }}>[Space] Mute</strong>
          </div>
        </>
      )}

      {/* Start / Stop Button */}
      <button
        className="ov-start-btn"
        style={{ background: isRunning ? "#dc2626" : meta.brandAccent }}
        onClick={handleToggleScan}
      >
        {isRunning ? "⏹ STOP SCANNING" : "▶ START SCANNING"}
      </button>
    </div>
  );
}
