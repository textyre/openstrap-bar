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

pub fn prepare_webkit() {
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        eprintln!("[openstrap-bar][webkit] disabled DMABUF renderer for reliable X11 compositing");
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
