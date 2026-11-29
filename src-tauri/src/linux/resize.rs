use gtk::prelude::WidgetExt;
use tauri::WebviewWindow;

pub fn apply(window: &WebviewWindow, width: u32, height: u32) -> tauri::Result<()> {
    let window_for_gtk = window.clone();
    let width = width as i32;
    let height = height as i32;

    window.with_webview(move |webview| match window_for_gtk.default_vbox() {
        Ok(container) => {
            container.set_size_request(width, height);
            webview.inner().set_size_request(width, height);
        }
        Err(error) => {
            eprintln!("[openstrap-bar][window] could not resize GTK container: {error}");
        }
    })?;

    Ok(())
}
