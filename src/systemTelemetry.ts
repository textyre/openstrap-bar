import { invoke } from "@tauri-apps/api/core";

export type SystemTelemetrySnapshot = {
  hostname: string;
  network: string | null;
  cpuPercent: number;
  memoryPercent: number;
};

const DEFAULT_REFRESH_INTERVAL_MS = 2_000;

export function watchSystemTelemetry(
  onChange: (telemetry: SystemTelemetrySnapshot) => void,
  refreshIntervalMs = DEFAULT_REFRESH_INTERVAL_MS,
): () => void {
  let stopped = false;

  const refresh = async () => {
    const telemetry = await invoke<SystemTelemetrySnapshot>(
      "get_system_telemetry",
    );

    if (!stopped) {
      onChange(telemetry);
    }
  };
  const requestRefresh = () => {
    void refresh().catch(() => {
      // The regular browser preview has no Tauri backend.
    });
  };

  requestRefresh();
  const interval = window.setInterval(requestRefresh, refreshIntervalMs);

  return () => {
    stopped = true;
    window.clearInterval(interval);
  };
}
