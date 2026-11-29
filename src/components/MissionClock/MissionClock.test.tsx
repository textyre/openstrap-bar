import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MissionClock } from "./MissionClock";

describe("MissionClock", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date("2026-07-24T14:30:15"));
  });

  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it("keeps its own one-second clock cycle", () => {
    render(<MissionClock />);

    expect(screen.getByText("14:30:15")).toBeInTheDocument();

    act(() => vi.advanceTimersByTime(1_000));

    expect(screen.getByText("14:30:16")).toBeInTheDocument();
  });
});
