import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";

const watchWorkspaces = vi.fn();
const switchWorkspace = vi.fn();
const watchSystemTelemetry = vi.fn();

vi.mock("./workspace", () => ({
  watchWorkspaces: (
    listener: (
      workspaces: Array<{
        number: number;
        name: string;
        active: boolean;
        icons: string[];
      }>,
    ) => void,
  ) => watchWorkspaces(listener),
  switchWorkspace: (number: number) => switchWorkspace(number),
}));

vi.mock("./systemTelemetry", () => ({
  watchSystemTelemetry: (
    listener: (telemetry: {
      hostname: string;
      network: string;
      cpuPercent: number;
      memoryPercent: number;
    }) => void,
  ) => watchSystemTelemetry(listener),
}));

describe("OpenStrap Bar", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date("2026-07-24T14:30:15"));
    switchWorkspace.mockResolvedValue(undefined);
    watchWorkspaces.mockImplementation(
      (
        listener: (
          workspaces: Array<{
            number: number;
            name: string;
            active: boolean;
            icons: string[];
          }>,
        ) => void,
      ) => {
        listener([
          { number: 1, name: "1:web", active: false, icons: ["\uf269"] },
          { number: 2, name: "2", active: true, icons: ["\uf120"] },
          { number: 3, name: "3", active: false, icons: [] },
          { number: 4, name: "4:term", active: false, icons: ["\uf121"] },
        ]);
        return Promise.resolve(vi.fn());
      },
    );
    watchSystemTelemetry.mockImplementation(
      (
        listener: (telemetry: {
          hostname: string;
          network: string;
          cpuPercent: number;
          memoryPercent: number;
        }) => void,
      ) => {
        listener({
          hostname: "archbox",
          network: "10.0.2.15",
          cpuPercent: 47,
          memoryPercent: 63,
        });
        return vi.fn();
      },
    );
  });

  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it("renders the current three-part bar layout", () => {
    render(<App />);

    expect(screen.getByRole("navigation", { name: "Рабочие столы" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Календарь/ })).toBeInTheDocument();
    expect(screen.getByRole("region", { name: "Состояние системы" })).toBeInTheDocument();
  });

  it("uses the workspace list received from the backend", () => {
    render(<App />);

    expect(
      screen.getByRole("button", { name: "Рабочий стол 2" }),
    ).toHaveAttribute("aria-current", "page");
    expect(
      screen.getByRole("button", { name: "Рабочий стол 4:term" }),
    ).toBeInTheDocument();
  });

  it("renders telemetry received from the backend", () => {
    render(<App />);

    expect(screen.getByLabelText("Сеть: 10.0.2.15")).toBeInTheDocument();
    expect(screen.getByLabelText("CPU: 47%")).toBeInTheDocument();
    expect(screen.getByLabelText("RAM: 63%")).toBeInTheDocument();
  });

  it("switches to the clicked workspace", () => {
    render(<App />);

    const selectedWorkspace = screen.getByRole("button", {
      name: "Рабочий стол 4:term",
    });
    fireEvent.click(selectedWorkspace);

    expect(switchWorkspace).toHaveBeenCalledWith(4);
    expect(selectedWorkspace).toHaveAttribute("aria-current", "page");
    expect(
      screen.getByRole("button", { name: "Рабочий стол 2" }),
    ).not.toHaveAttribute("aria-current");
  });
});
