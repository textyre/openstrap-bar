import { invoke } from "@tauri-apps/api/core";

type WindowShapeRectangle = {
  x: number;
  y: number;
  width: number;
  height: number;
};

function toPhysicalRectangle(
  bounds: DOMRect,
  scale: number,
): WindowShapeRectangle {
  const x = Math.floor(bounds.left * scale);
  const y = Math.floor(bounds.top * scale);
  const right = Math.ceil(bounds.right * scale);
  const bottom = Math.ceil(bounds.bottom * scale);

  return {
    x,
    y,
    width: right - x,
    height: bottom - y,
  };
}

export function updateWindowShape(
  bar: HTMLElement,
  scale = window.devicePixelRatio,
): Promise<void> {
  const rectangles = Array.from(bar.children, (child) =>
    toPhysicalRectangle(child.getBoundingClientRect(), scale),
  );

  if (!rectangles.some(({ width, height }) => width > 0 && height > 0)) {
    return Promise.resolve();
  }

  return invoke("set_window_shape", { rectangles });
}

export function watchWindowShape(bar: HTMLElement): () => void {
  let frame = 0;
  const update = () => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      void updateWindowShape(bar).catch(() => {
        // The regular browser preview has no Tauri backend.
      });
    });
  };

  const observer =
    typeof ResizeObserver === "undefined"
      ? undefined
      : new ResizeObserver(update);
  if (observer !== undefined) {
    for (const island of bar.children) {
      observer.observe(island);
    }
  }
  window.addEventListener("resize", update);
  update();

  return () => {
    cancelAnimationFrame(frame);
    observer?.disconnect();
    window.removeEventListener("resize", update);
  };
}
