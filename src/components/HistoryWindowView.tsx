import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  HistoryRecord,
  PLATFORMS,
  PlatformCode,
  ScenarioStatSummary,
} from "../types/tracker";

interface HistoryWindowProps {
  platform: PlatformCode;
}

export default function HistoryWindowView({ platform }: HistoryWindowProps) {
  const meta = PLATFORMS[platform];
  const [records, setRecords] = useState<HistoryRecord[]>([]);
  const [scenarios, setScenarios] = useState<ScenarioStatSummary[]>([]);
  const [filterMode, setFilterMode] = useState<"all" | "alerts">("all");
  const [selectedScenarioId, setSelectedScenarioId] = useState<number | null>(null);

  const loadScenarios = useCallback(async () => {
    try {
      const list = await invoke<ScenarioStatSummary[]>("get_scenario_stats", { platform });
      setScenarios(list.filter((s) => s.is_active));
    } catch (err) {
      console.error("Failed loading scenario list:", err);
    }
  }, [platform]);

  const loadHistory = useCallback(async () => {
    try {
      const list = await invoke<HistoryRecord[]>("get_history", {
        platform,
        scenarioId: selectedScenarioId,
        limit: selectedScenarioId !== null ? 1000 : 150,
      });
      setRecords(list);
    } catch (err) {
      console.error("Failed loading live history:", err);
    }
  }, [platform, selectedScenarioId]);

  useEffect(() => {
    loadScenarios();
  }, [loadScenarios]);

  useEffect(() => {
    loadHistory();

    const unlistenDet = listen<HistoryRecord>("detection-recorded", (event) => {
      if (event.payload.platform !== platform) return;
      loadScenarios();
      if (selectedScenarioId !== null && event.payload.scenario_id !== selectedScenarioId) {
        return;
      }
      // Prepend newest detection at the TOP (latest on top)
      setRecords((prev) => [event.payload, ...prev.filter((r) => r.id !== event.payload.id)]);
    });

    const unlistenUpd = listen("history-updated", () => {
      loadHistory();
      loadScenarios();
    });

    return () => {
      unlistenDet.then((f) => f());
      unlistenUpd.then((f) => f());
    };
  }, [platform, selectedScenarioId, loadHistory, loadScenarios]);

  const handleUpdateStatus = async (recordId: number, status: "WIN" | "LOSS" | "MISS") => {
    try {
      await invoke("update_bet_result", {
        recordId,
        betStatus: status,
        betSide: null,
        chipAmount: null,
      });
      setRecords((prev) =>
        prev.map((r) => (r.id === recordId ? { ...r, bet_status: status } : r))
      );
      loadScenarios();
    } catch (err) {
      console.error("Failed updating status:", err);
    }
  };

  const activeScenarioMeta =
    selectedScenarioId !== null
      ? scenarios.find((s) => s.scenario_id === selectedScenarioId) ?? null
      : null;

  const visible =
    selectedScenarioId !== null
      ? records
      : filterMode === "alerts"
        ? records.filter((r) => r.triggers_alert)
        : records;

  return (
    <div className="history-shell">
      <div className="history-header">
        <div>
          <div style={{ fontWeight: 700, fontSize: "13.5px" }}>
            {meta.shortName} Live History
          </div>
          <div style={{ fontSize: "11px", color: "#64748b" }}>
            {selectedScenarioId !== null
              ? `Full history for Scenario #${selectedScenarioId} (${visible.length})`
              : `Newest detections on top (${visible.length}) • Click any ID for full history`}
          </div>
        </div>
        {selectedScenarioId === null ? (
          <div className="history-tabs">
            <button
              className={`history-tab ${filterMode === "all" ? "active" : ""}`}
              onClick={() => setFilterMode("all")}
            >
              All
            </button>
            <button
              className={`history-tab ${filterMode === "alerts" ? "active" : ""}`}
              onClick={() => setFilterMode("alerts")}
            >
              Alerts Only
            </button>
          </div>
        ) : (
          <button
            className="btn-secondary"
            style={{ padding: "5px 10px", fontSize: "11.5px" }}
            onClick={() => setSelectedScenarioId(null)}
          >
            ← All History
          </button>
        )}
      </div>

      {/* Quick Scenario ID Filter Bar */}
      <div className="history-id-strip">
        <button
          className={`id-filter-pill ${selectedScenarioId === null ? "active" : ""}`}
          onClick={() => setSelectedScenarioId(null)}
        >
          All
        </button>
        {scenarios.map((sc) => (
          <button
            key={sc.scenario_id}
            className={`id-filter-pill ${selectedScenarioId === sc.scenario_id ? "active" : ""}`}
            onClick={() => setSelectedScenarioId(sc.scenario_id)}
            title={`${sc.title} (${sc.total_count} hits)`}
          >
            #{sc.scenario_id}
            {sc.total_count > 0 && <span className="id-pill-count">{sc.total_count}</span>}
          </button>
        ))}
      </div>

      {/* Selected Scenario Detail Banner */}
      {activeScenarioMeta && (
        <div className="history-selected-banner">
          <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
            <span className="history-id-badge static">#{activeScenarioMeta.scenario_id}</span>
            <div>
              <div style={{ fontWeight: 700, fontSize: "13px" }}>{activeScenarioMeta.title}</div>
              <div style={{ fontSize: "11px", color: "#475569" }}>
                Total: <strong>{activeScenarioMeta.total_count}</strong> • Win:{" "}
                <strong style={{ color: "#15803d" }}>{activeScenarioMeta.win_count}</strong> • Loss:{" "}
                <strong style={{ color: "#b91c1c" }}>{activeScenarioMeta.loss_count}</strong> • Miss:{" "}
                <strong>{activeScenarioMeta.miss_count}</strong>
              </div>
            </div>
          </div>
        </div>
      )}

      <div className="history-list">
        {visible.length === 0 ? (
          <div className="empty-table-msg" style={{ marginTop: "40px" }}>
            {selectedScenarioId !== null
              ? `No detections recorded for Scenario #${selectedScenarioId} yet.`
              : "Waiting for pattern detections...\nNew alerts and scenario hits will appear here automatically."}
          </div>
        ) : (
          visible.map((rec) => (
            <div
              key={rec.id}
              className={`history-item ${rec.triggers_alert ? "is-alert" : ""}`}
            >
              <div className="history-item-top">
                <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
                  <button
                    type="button"
                    className="history-id-badge"
                    onClick={() =>
                      setSelectedScenarioId(
                        selectedScenarioId === rec.scenario_id ? null : rec.scenario_id
                      )
                    }
                    title={`View full history for Scenario #${rec.scenario_id}`}
                  >
                    #{rec.scenario_id}
                  </button>
                  <div>
                    <div style={{ display: "flex", alignItems: "center", gap: "6px", flexWrap: "wrap" }}>
                      <strong style={{ fontSize: "13px" }}>{rec.scenario_title}</strong>
                      {rec.triggers_alert ? (
                        <span className="tag-alert">ALERT</span>
                      ) : (
                        <span className="tag-history">HISTORY</span>
                      )}
                    </div>
                  </div>
                </div>
                <span className="history-item-time">
                  {rec.detected_date} {rec.detected_time}
                </span>
              </div>

              <div className="history-item-details">{rec.details}</div>

              <div className="history-item-bottom">
                <span style={{ fontSize: "11.5px", color: "#475569", fontWeight: 600 }}>
                  {rec.bet_side
                    ? `Bet: ${rec.bet_side}${rec.chip_amount ? ` (${rec.chip_amount})` : ""}`
                    : "No bet placed"}
                </span>
                <div className="status-select">
                  {(["WIN", "LOSS", "MISS"] as const).map((st) => (
                    <button
                      key={st}
                      className={`status-btn ${
                        rec.bet_status === st ? `active-${st.toLowerCase()}` : ""
                      }`}
                      onClick={() => handleUpdateStatus(rec.id, st)}
                    >
                      {st}
                    </button>
                  ))}
                </div>
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
