import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { HistoryRecord, PLATFORMS, PlatformCode } from "../types/tracker";

interface HistoryWindowProps {
  platform: PlatformCode;
}

export default function HistoryWindowView({ platform }: HistoryWindowProps) {
  const meta = PLATFORMS[platform];
  const [records, setRecords] = useState<HistoryRecord[]>([]);
  const [filterMode, setFilterMode] = useState<"all" | "alerts">("all");

  const loadHistory = useCallback(async () => {
    try {
      const list = await invoke<HistoryRecord[]>("get_history", {
        platform,
        scenarioId: null,
        limit: 150,
      });
      setRecords(list);
    } catch (err) {
      console.error("Failed loading live history:", err);
    }
  }, [platform]);

  useEffect(() => {
    loadHistory();

    const unlistenDet = listen<HistoryRecord>("detection-recorded", (event) => {
      if (event.payload.platform !== platform) return;
      // Prepend newest detection at the TOP (latest on top)
      setRecords((prev) => [event.payload, ...prev.filter((r) => r.id !== event.payload.id)]);
    });

    const unlistenUpd = listen("history-updated", () => {
      loadHistory();
    });

    return () => {
      unlistenDet.then((f) => f());
      unlistenUpd.then((f) => f());
    };
  }, [platform, loadHistory]);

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
    } catch (err) {
      console.error("Failed updating status:", err);
    }
  };

  const visible = filterMode === "alerts" ? records.filter((r) => r.triggers_alert) : records;

  return (
    <div className="history-shell">
      <div className="history-header">
        <div>
          <div style={{ fontWeight: 700, fontSize: "13.5px" }}>
            {meta.shortName} Live History
          </div>
          <div style={{ fontSize: "11px", color: "#64748b" }}>
            Newest detections appear at the top ({visible.length})
          </div>
        </div>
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
      </div>

      <div className="history-list">
        {visible.length === 0 ? (
          <div className="empty-table-msg" style={{ marginTop: "40px" }}>
            Waiting for pattern detections...
            <br />
            New alerts and scenario hits will appear here automatically.
          </div>
        ) : (
          visible.map((rec) => (
            <div
              key={rec.id}
              className={`history-item ${rec.triggers_alert ? "is-alert" : ""}`}
            >
              <div className="history-item-top">
                <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
                  <span className="history-id-badge">#{rec.scenario_id}</span>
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
