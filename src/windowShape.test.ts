import { invoke } from "@tauri-apps/api/core";
import { afterEach, describe, expect, it, vi } from "vitest";
import { updateWindowShape } from "./windowShape";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn().mockResolvedValue(undefined),
}));

function island(left: number, top: number, right: number, bottom: number) {
  const element = document.createElement("div");
  vi.spyOn(element, "getBoundingClientRect").mockReturnValue({
    left,
    top,
    right,
    bottom,
    x: left,
    y: top,
    width: right - left,
    height: bottom - top,
    toJSON: () => ({}),
  });
  return element;
}

describe("window shape", () => {
  afterEach(() => {
    vi.clearAllMocks();
  });

  it("sends only the three island rectangles in physical pixels", async () => {
    const bar = document.createElement("main");
    bar.append(
      island(8.25, 6.1, 262.4, 46),
      island(721.5, 6, 1001.25, 46),
      island(1271.2, 6, 1715, 46),
    );

    await updateWindowShape(bar, 2);

    expect(invoke).toHaveBeenCalledWith("set_window_shape", {
      rectangles: [
        { x: 16, y: 12, width: 509, height: 80 },
        { x: 1443, y: 12, width: 560, height: 80 },
        { x: 2542, y: 12, width: 888, height: 80 },
      ],
    });
  });

  it("does not erase the last shape during a transient zero-size layout", async () => {
    const bar = document.createElement("main");
    bar.append(
      island(0, 0, 0, 0),
      island(0, 0, 0, 0),
      island(0, 0, 0, 0),
    );

    await updateWindowShape(bar, 1);

    expect(invoke).not.toHaveBeenCalled();
  });

});
