import "./App.css";
import DashboardView from "./components/DashboardView";
import HistoryWindowView from "./components/HistoryWindowView";
import OverlayView from "./components/OverlayView";
import { PlatformCode } from "./types/tracker";

export default function App() {
  const params = new URLSearchParams(window.location.search);
  const view = params.get("view") || "dashboard";
  const rawPlatform = params.get("platform") || "1x";
  const platform: PlatformCode = rawPlatform === "ls" ? "ls" : "1x";

  if (view === "overlay") {
    return <OverlayView platform={platform} />;
  }

  if (view === "history") {
    return <HistoryWindowView platform={platform} />;
  }

  return <DashboardView />;
}
