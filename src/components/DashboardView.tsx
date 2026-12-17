import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  DASHBOARD_SCENARIO_GROUPS,
  DbStatus,
  HistoryRecord,
  PLATFORMS,
  PlatformCode,
  ScenarioStatSummary,
  WHAT_WE_CHECK_ITEMS,
} from "../types/tracker";

export default function DashboardView() {
  const [selectedPlatform, setSelectedPlatform] = useState<PlatformCode | null>(null);
  const [dbStatus, setDbStatus] = useState<DbStatus>({
    connected: false,
    database: "sicbo_tracker",
    message: "Checking MySQL...",
  });
  const [stats, setStats] = useState<ScenarioStatSummary[]>([]);
  const [historyByScenario, setHistoryByScenario] = useState<Record<number, HistoryRecord[]>>({});
  const [confirmClear, setConfirmClear] = useState(false);
  const [loading, setLoading] = useState(false);
  const [feedback, setFeedback] = useState<string>("");
  const [mutedScenarioIds, setMutedScenarioIds] = useState<number[]>([]);

  const refreshDbStatus = useCallback(async () => {
    try {
      const status = await invoke<DbStatus>("get_db_status");
      setDbStatus(status);
    } catch (err) {
      console.error("Failed checking DB status:", err);
    }
  }, []);

  const loadPlatformData = useCallback(async (platform: PlatformCode) => {
    setLoading(true);
    try {
      const [statList, allRecords] = await Promise.all([
        invoke<ScenarioStatSummary[]>("get_scenario_stats", { platform }),
        invoke<HistoryRecord[]>("get_history", { platform, scenarioId: null, limit: 1000 }),
      ]);
      setStats(statList);

      const grouped: Record<number, HistoryRecord[]> = {};
      for (const rec of allRecords) {
        if (!grouped[rec.scenario_id]) {
          grouped[rec.scenario_id] = [];
        }
        grouped[rec.scenario_id].push(rec);
      }
      setHistoryByScenario(grouped);
    } catch (err) {
      console.error("Failed loading dashboard stats:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refreshDbStatus();
  }, [refreshDbStatus]);

  useEffect(() => {
    if (!selectedPlatform) return;
    loadPlatformData(selectedPlatform);
    setConfirmClear(false);

    // Load saved muted scenarios for this platform and sync to backend
    try {
      const saved = localStorage.getItem(`sicbo_muted_${selectedPlatform}`);
      if (saved) {
        const parsed: number[] = JSON.parse(saved);
        setMutedScenarioIds(parsed);
        parsed.forEach((id) => {
          invoke("set_scenario_muted", {
            platform: selectedPlatform,
            scenarioId: id,
            muted: true,
          }).catch(console.error);
        });
      } else {
        invoke<number[]>("get_muted_scenarios", { platform: selectedPlatform })
          .then(setMutedScenarioIds)
          .catch(console.error);
      }
    } catch {
      setMutedScenarioIds([]);
    }
  }, [selectedPlatform, loadPlatformData]);

  const handleToggleMute = async (scenarioId: number) => {
    if (!selectedPlatform) return;
    const isCurrentlyMuted = mutedScenarioIds.includes(scenarioId);
    const nextMuted = !isCurrentlyMuted;
    try {
      const updated = await invoke<number[]>("set_scenario_muted", {
        platform: selectedPlatform,
        scenarioId,
        muted: nextMuted,
      });
      setMutedScenarioIds(updated);
      localStorage.setItem(`sicbo_muted_${selectedPlatform}`, JSON.stringify(updated));
    } catch (err) {
      console.error("Failed toggling scenario mute:", err);
    }
  };

  useEffect(() => {
    const unlistenHist = listen("history-updated", () => {
      if (selectedPlatform) {
        loadPlatformData(selectedPlatform);
      }
      refreshDbStatus();
    });

    const unlistenDet = listen("detection-recorded", () => {
      if (selectedPlatform) {
        loadPlatformData(selectedPlatform);
      }
    });

    return () => {
      unlistenHist.then((f) => f());
      unlistenDet.then((f) => f());
    };
  }, [selectedPlatform, loadPlatformData, refreshDbStatus]);

  const handleReconnectDb = async () => {
    const status = await invoke<DbStatus>("reconnect_db");
    setDbStatus(status);
    if (status.connected && selectedPlatform) {
      loadPlatformData(selectedPlatform);
    }
  };

  const handlePlay = async (platform: PlatformCode) => {
    try {
      await invoke("open_play_session", { platform });
    } catch (err) {
      setFeedback(`Could not open session: ${String(err)}`);
    }
  };

  const handleClearHistory = async () => {
    if (!selectedPlatform) return;
    try {
      const deleted = await invoke<number>("clear_history", { platform: selectedPlatform });
      setConfirmClear(false);
      setFeedback(`Cleared ${deleted} history record(s) for ${PLATFORMS[selectedPlatform].shortName}.`);
      setTimeout(() => setFeedback(""), 3500);
      loadPlatformData(selectedPlatform);
    } catch (err) {
      setFeedback(`Clear failed: ${String(err)}`);
    }
  };

  const handleUpdateStatus = async (recordId: number, status: "WIN" | "LOSS" | "MISS") => {
    try {
      await invoke("update_bet_result", {
        recordId,
        betStatus: status,
        betSide: null,
        chipAmount: null,
      });
      if (selectedPlatform) {
        loadPlatformData(selectedPlatform);
      }
    } catch (err) {
      console.error("Failed updating status:", err);
    }
  };

  // ==================== SCREEN 1: PLATFORM PICKER ====================
  if (!selectedPlatform) {
    return (
      <div className="dash-shell">
        <div className="dash-topbar">
          <div className="dash-title-group">
            <div>
              <h1 className="dash-title">Sic Bo Pattern Tracker</h1>
              <p className="dash-subtitle">Select a platform to view scenario stats and launch the live tracker</p>
            </div>
          </div>

          <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
            <div className={`db-pill ${dbStatus.connected ? "ok" : "err"}`} title={dbStatus.message}>
              <span className="db-dot" />
              {dbStatus.connected ? "MySQL Connected" : "MySQL Offline"}
            </div>
            {!dbStatus.connected && (
              <button className="btn-secondary" onClick={handleReconnectDb}>
                Reconnect DB
              </button>
            )}
          </div>
        </div>

        <div className="picker-section">
          <h2 className="picker-heading">Choose Platform</h2>
          <div className="picker-grid">
            {(["1x", "ls"] as PlatformCode[]).map((code) => {
              const meta = PLATFORMS[code];
              return (
                <button
                  key={code}
                  className="platform-tile"
                  onClick={() => setSelectedPlatform(code)}
                >
                  <div className="platform-tile-img-wrap" style={{ background: meta.brandDark }}>
                    <img src={meta.logo} alt={meta.name} />
                  </div>
                  <div className="platform-tile-name">{meta.shortName}</div>
                  <div className="platform-tile-meta">
                    {meta.gridCols}×6 Grid • {meta.chips.length} Chips
                  </div>
                </button>
              );
            })}
          </div>
        </div>
      </div>
    );
  }

  // ==================== SCREEN 2: PLATFORM DASHBOARD & STATS ====================
  const meta = PLATFORMS[selectedPlatform];
  const activeScenarios = stats.filter((s) => s.is_active);
  const totalDetections = activeScenarios.reduce((sum, s) => sum + s.total_count, 0);
  const totalWins = activeScenarios.reduce((sum, s) => sum + s.win_count, 0);
  const totalLosses = activeScenarios.reduce((sum, s) => sum + s.loss_count, 0);
  const totalMisses = activeScenarios.reduce((sum, s) => sum + s.miss_count, 0);
  const totalBets = totalWins + totalLosses;
  const winRate = totalBets > 0 ? Math.round((totalWins / totalBets) * 100) : 0;

  return (
    <div className="dash-shell">
      {/* Top Bar */}
      <div className="dash-topbar">
        <div className="dash-title-group">
          <button className="btn-secondary" onClick={() => setSelectedPlatform(null)}>
            ← Platforms
          </button>
          <div>
            <h1 className="dash-title">{meta.name}</h1>
            <p className="dash-subtitle">
              {meta.gridCols}×6 Roadmap • {meta.clickHint}
            </p>
          </div>
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: "8px", flexWrap: "wrap" }}>
          <div className={`db-pill ${dbStatus.connected ? "ok" : "err"}`} title={dbStatus.message}>
            <span className="db-dot" />
            {dbStatus.connected ? "MySQL Connected" : "MySQL Offline"}
          </div>
          {!dbStatus.connected && (
            <button className="btn-secondary" onClick={handleReconnectDb}>
              Reconnect DB
            </button>
          )}
          <button
            className="btn-secondary"
            onClick={() => loadPlatformData(selectedPlatform)}
            disabled={loading}
          >
            ↻ Refresh Stats
          </button>
          {!confirmClear ? (
            <button className="btn-danger-outline" onClick={() => setConfirmClear(true)}>
              🗑 Clear History
            </button>
          ) : (
            <div style={{ display: "flex", gap: "6px" }}>
              <button className="btn-danger-solid" onClick={handleClearHistory}>
                Confirm Clear ({meta.shortName})
              </button>
              <button className="btn-secondary" onClick={() => setConfirmClear(false)}>
                Cancel
              </button>
            </div>
          )}
        </div>
      </div>

      {feedback && (
        <div
          style={{
            marginBottom: "14px",
            padding: "10px 14px",
            borderRadius: "8px",
            background: "#f0fdf4",
            border: "1px solid #bbf7d0",
            color: "#166534",
            fontSize: "13px",
            fontWeight: 600,
          }}
        >
          {feedback}
        </div>
      )}

      {/* Hero Banner (Matches Uploaded Image 2) */}
      <div className="hero-banner">
        <div className="hero-logo-pane" style={{ background: meta.brandDark }}>
          <img src={meta.logo} alt={meta.name} />
        </div>
        <div className="hero-info-pane" style={{ background: meta.brandAccent }}>
          <div>
            <h2>What do we check</h2>
            <ol className="hero-check-list">
              {WHAT_WE_CHECK_ITEMS.map((item, idx) => (
                <li key={idx}>{item}</li>
              ))}
            </ol>
          </div>
          <div className="hero-footer-row">
            <span className="hero-play-text">{meta.playLabel}</span>
            <button
              className="btn-play-main"
              style={{ background: meta.brandDark }}
              onClick={() => handlePlay(selectedPlatform)}
            >
              Play
            </button>
          </div>
        </div>
      </div>

      {/* Overall Summary Strip */}
      <div className="stats-toolbar">
        <div className="summary-strip">
          <div className="summary-chip">
            <span>Total Detections:</span>
            <strong>{totalDetections}</strong>
          </div>
          <div className="summary-chip" style={{ background: "#f0fdf4", borderColor: "#bbf7d0" }}>
            <span style={{ color: "#15803d" }}>Win:</span>
            <strong style={{ color: "#15803d" }}>{totalWins}</strong>
          </div>
          <div className="summary-chip" style={{ background: "#fef2f2", borderColor: "#fecaca" }}>
            <span style={{ color: "#b91c1c" }}>Loss:</span>
            <strong style={{ color: "#b91c1c" }}>{totalLosses}</strong>
          </div>
          <div className="summary-chip">
            <span>Miss / Skipped:</span>
            <strong>{totalMisses}</strong>
          </div>
          <div className="summary-chip">
            <span>Win Rate:</span>
            <strong>{totalBets > 0 ? `${winRate}%` : "—"}</strong>
          </div>
        </div>
        <div style={{ fontSize: "12px", color: "#64748b" }}>
          Scenario #1 is reserved (empty) • Showing Scenarios #2 – #20
        </div>
      </div>

      {/* Category-Grouped Scenario Tables Separated by Horizontal Divider Lines */}
      {(() => {
        const byId = new Map(activeScenarios.map((s) => [s.scenario_id, s]));
        const assignedIds = new Set<number>();
        const sections = DASHBOARD_SCENARIO_GROUPS.map((grp) => {
          const items = grp.scenarioIds
            .map((id) => {
              assignedIds.add(id);
              return byId.get(id);
            })
            .filter((x): x is ScenarioStatSummary => Boolean(x));
          return { ...grp, items };
        }).filter((sec) => sec.items.length > 0);

        const extraItems = activeScenarios.filter((s) => !assignedIds.has(s.scenario_id));
        if (extraItems.length > 0) {
          sections.push({
            id: "other-scenarios",
            title: "Additional Scenarios",
            subtitle: `${extraItems.length} scenario(s)`,
            scenarioIds: extraItems.map((s) => s.scenario_id),
            items: extraItems,
          });
        }

        return sections.map((section, idx) => (
          <section key={section.id} className="dashboard-category-section">
            {idx > 0 && <hr className="category-section-divider" />}
            <div className="category-section-header">
              <h3 className="category-section-title">{section.title}</h3>
              <span className="category-section-badge">{section.subtitle}</span>
            </div>

            <div className="scenario-grid">
              {section.items.map((sc) => {
                const rows = historyByScenario[sc.scenario_id] || [];
                return (
                  <div key={sc.scenario_id} className="scenario-card">
                    <div className="scenario-card-head">
                      <div>
                        <div className="scenario-title-line">
                          <span className="scenario-id-badge">#{sc.scenario_id}</span>
                          <span className="scenario-title">{sc.title}</span>
                          {sc.triggers_alert ? (
                            <>
                              <span className="tag-alert">🔔 ALERT</span>
                              <button
                                type="button"
                                onClick={() => handleToggleMute(sc.scenario_id)}
                                title={
                                  mutedScenarioIds.includes(sc.scenario_id)
                                    ? "Unmute alarm for this condition"
                                    : "Mute alarm for this condition"
                                }
                                style={{
                                  marginLeft: "6px",
                                  padding: "2px 8px",
                                  fontSize: "11px",
                                  fontWeight: 600,
                                  borderRadius: "999px",
                                  border: mutedScenarioIds.includes(sc.scenario_id)
                                    ? "1px solid #cbd5e1"
                                    : "1px solid #fca5a5",
                                  background: mutedScenarioIds.includes(sc.scenario_id)
                                    ? "#f1f5f9"
                                    : "#fef2f2",
                                  color: mutedScenarioIds.includes(sc.scenario_id)
                                    ? "#475569"
                                    : "#b91c1c",
                                  cursor: "pointer",
                                }}
                              >
                                {mutedScenarioIds.includes(sc.scenario_id)
                                  ? "🔇 Muted"
                                  : "🔊 Unmuted"}
                              </button>
                            </>
                          ) : (
                            <span className="tag-history">HISTORY</span>
                          )}
                        </div>
                        <p className="scenario-desc">{sc.description}</p>
                      </div>

                      <div className="scenario-mini-stats">
                        <span className="mini-pill" title="Total">
                          T:{sc.total_count}
                        </span>
                        <span className="mini-pill win" title="Win">
                          W:{sc.win_count}
                        </span>
                        <span className="mini-pill loss" title="Loss">
                          L:{sc.loss_count}
                        </span>
                        <span className="mini-pill" title="Miss">
                          M:{sc.miss_count}
                        </span>
                      </div>
                    </div>

                    <div className="scenario-table-wrap">
                      {rows.length === 0 ? (
                        <div className="empty-table-msg">
                          No detections recorded for Scenario #{sc.scenario_id} yet.
                        </div>
                      ) : (
                        <table className="data-table">
                          <thead>
                            <tr>
                              <th>Date</th>
                              <th>Time</th>
                              <th>Details</th>
                              <th>Bet</th>
                              <th>Status</th>
                            </tr>
                          </thead>
                          <tbody>
                            {rows.map((r) => (
                              <tr key={r.id}>
                                <td style={{ whiteSpace: "nowrap", fontFamily: "Consolas, monospace" }}>
                                  {r.detected_date}
                                </td>
                                <td style={{ whiteSpace: "nowrap", fontFamily: "Consolas, monospace" }}>
                                  {r.detected_time}
                                </td>
                                <td>{r.details}</td>
                                <td style={{ whiteSpace: "nowrap", fontWeight: 600 }}>
                                  {r.bet_side ? `${r.bet_side} ${r.chip_amount ?? ""}` : "—"}
                                </td>
                                <td>
                                  <div className="status-select">
                                    {(["WIN", "LOSS", "MISS"] as const).map((st) => (
                                      <button
                                        key={st}
                                        className={`status-btn ${
                                          r.bet_status === st ? `active-${st.toLowerCase()}` : ""
                                        }`}
                                        onClick={() => handleUpdateStatus(r.id, st)}
                                      >
                                        {st}
                                      </button>
                                    ))}
                                  </div>
                                </td>
                              </tr>
                            ))}
                          </tbody>
                        </table>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          </section>
        ));
      })()}
    </div>
  );
}
