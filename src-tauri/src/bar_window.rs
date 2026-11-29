use tauri::{webview::Color, App, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub fn build(app: &mut App) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("OpenStrap Bar")
        .position(0.0, 0.0)
        .inner_size(1.0, f64::from(crate::resize::HEIGHT))
        .transparent(true)
        .background_color(Color(0, 0, 0, 0))
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build()?;

    window.set_background_color(Some(Color(0, 0, 0, 1)))?;
    Ok(window)
}
