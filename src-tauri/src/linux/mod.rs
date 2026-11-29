pub(crate) mod resize;
mod screen_monitor;
mod window_shape;
mod x11_dock;

pub(crate) use window_shape::WindowShape;

use crate::resize as window_resize;
use gtk::prelude::WidgetExt;
use std::{
    error::Error,
    fmt::Display,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::WebviewWindow;
use x11_dock::X11Dock;

fn log_x11(message: impl Display) {
    let timestamp_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    eprintln!("[openstrap-bar][x11][{timestamp_ms}] {message}");
}

fn apply_width(window: &WebviewWindow, width: u16, reason: &str) -> tauri::Result<()> {
    log_x11(format!(
        "window resize requested: reason={reason}, size={}x{}",
        width,
        window_resize::HEIGHT,
    ));
    window_resize::apply(window, u32::from(width))
}

/// Chooses how WebKit hands its frames to the window, unless the user chose already.
///
/// The bar is transparent, and on WebKitGTK 2.54.3 two of the three ways break:
/// - `WEBKIT_DISABLE_DMABUF_RENDERER=1` (CPU rendering) clears the whole frame and repaints only
///   the damage, so everything that did not change disappears (https://webkit.org/b/324543; the
///   2.54 branch still has the clear at the start of NonCompositedFrameRenderer::updateRendering).
/// - GPU buffers stall on vmwgfx: the window keeps the shown buffer mapped, the kernel refuses
///   to render with it (EBUSY), and no further frame arrives.
///
/// Accelerated rendering with frames passed through shared memory avoids both.
pub fn prepare_webkit() {
    const DISABLE_DMABUF: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
    const FORCE_SHM: &str = "WEBKIT_DMABUF_RENDERER_FORCE_SHM";

    if std::env::var_os(DISABLE_DMABUF).is_none() && std::env::var_os(FORCE_SHM).is_none() {
        std::env::set_var(DISABLE_DMABUF, "0");
        std::env::set_var(FORCE_SHM, "1");
        eprintln!("[openstrap-bar][webkit] frames go through shared memory");
    }
}

pub fn configure(window: &WebviewWindow) -> Result<(), Box<dyn Error>> {
    window.gtk_window()?.realize();

    let dock = X11Dock::connect(window)?;
    dock.apply_properties("startup")?;

    let startup_size = dock.screen_size()?;
    apply_width(window, startup_size.0, "startup")?;

    dock.subscribe_to_screen_changes()?;
    screen_monitor::spawn(dock, window.clone(), startup_size);
    Ok(())
}
