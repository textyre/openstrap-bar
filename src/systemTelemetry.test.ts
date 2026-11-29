import { invoke } from "@tauri-apps/api/core";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { watchSystemTelemetry } from "./systemTelemetry";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

describe("watchSystemTelemetry", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.mocked(invoke).mockReset();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("loads telemetry immediately and refreshes it on the requested interval", async () => {
    const first = {
      hostname: "archbox",
      network: "10.0.2.15",
      cpuPercent: 12,
      memoryPercent: 34,
    };
    const second = {
      hostname: "archbox",
      network: "10.0.2.15",
      cpuPercent: 27,
      memoryPercent: 35,
    };
    vi.mocked(invoke).mockResolvedValueOnce(first).mockResolvedValueOnce(second);
    const onChange = vi.fn();

    const stop = watchSystemTelemetry(onChange, 2_000);
    await vi.advanceTimersByTimeAsync(0);

    expect(onChange).toHaveBeenLastCalledWith(first);

    await vi.advanceTimersByTimeAsync(2_000);

    expect(onChange).toHaveBeenLastCalledWith(second);
    stop();
  });
});
