import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { switchWorkspace, watchWorkspaces } from "./workspace";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(),
}));

describe("workspace transport", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("delivers only ready-to-render workspace data", async () => {
    const unlisten = vi.fn();
    let eventHandler:
      | ((
          event: {
            payload: Array<{
              number: number;
              name: string;
              active: boolean;
              icons: string[];
            }>;
          },
        ) => void)
      | undefined;

    vi.mocked(invoke).mockResolvedValue([
      { number: 1, name: "1:web", active: true, icons: ["\uf269"] },
      { number: 2, name: "2", active: false, icons: [] },
      { number: 3, name: "3", active: false, icons: [] },
    ]);
    vi.mocked(listen).mockImplementation(async (_eventName, handler) => {
      eventHandler = handler as typeof eventHandler;
      return unlisten;
    });

    const received: Array<
      Array<{
        number: number;
        name: string;
        active: boolean;
        icons: string[];
      }>
    > = [];
    const stop = await watchWorkspaces((workspaces) => {
      received.push(workspaces);
    });

    eventHandler?.({
      payload: [
        { number: 1, name: "1:web", active: false, icons: ["\uf269"] },
        { number: 2, name: "2", active: true, icons: ["\uf120"] },
        { number: 3, name: "3", active: false, icons: [] },
        { number: 4, name: "4:term", active: false, icons: ["\uf121"] },
      ],
    });

    expect(listen).toHaveBeenCalledWith(
      "workspaces-changed",
      expect.any(Function),
    );
    expect(invoke).toHaveBeenCalledWith("get_workspaces");
    expect(received).toEqual([
      [
        { number: 1, name: "1:web", active: true, icons: ["\uf269"] },
        { number: 2, name: "2", active: false, icons: [] },
        { number: 3, name: "3", active: false, icons: [] },
      ],
      [
        { number: 1, name: "1:web", active: false, icons: ["\uf269"] },
        { number: 2, name: "2", active: true, icons: ["\uf120"] },
        { number: 3, name: "3", active: false, icons: [] },
        { number: 4, name: "4:term", active: false, icons: ["\uf121"] },
      ],
    ]);

    stop();
    expect(unlisten).toHaveBeenCalledOnce();
  });

  it("requests a real i3 workspace switch", async () => {
    vi.mocked(invoke).mockResolvedValue(undefined);

    await switchWorkspace(5);

    expect(invoke).toHaveBeenCalledWith("switch_workspace", { number: 5 });
  });
});
