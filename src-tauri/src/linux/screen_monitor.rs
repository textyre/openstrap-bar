use std::thread;
use tauri::WebviewWindow;

use super::{apply_width, log_x11, x11_dock::X11Dock};

pub fn spawn(dock: X11Dock, window: WebviewWindow, initial_screen_size: (u16, u16)) {
    thread::spawn(move || monitor(dock, window, initial_screen_size));
}

fn monitor(dock: X11Dock, window: WebviewWindow, mut previous_screen_size: (u16, u16)) {
    loop {
        if let Err(error) = dock.wait_for_screen_change() {
            log_x11(format!("XRandR listener stopped: {error}"));
            return;
        }

        let current_screen_size = match dock.screen_size() {
            Ok(size) => size,
            Err(error) => {
                log_x11(format!("could not read changed screen geometry: {error}"));
                return;
            }
        };

        if current_screen_size != previous_screen_size {
            log_x11(format!(
                "screen size changed: {}x{} -> {}x{}, source=xrandr",
                previous_screen_size.0,
                previous_screen_size.1,
                current_screen_size.0,
                current_screen_size.1,
            ));

            if let Err(error) = dock.apply_properties("xrandr") {
                log_x11(format!("X11 property update failed: {error}"));
                return;
            }
            if let Err(error) = apply_width(&window, current_screen_size.0, "xrandr") {
                log_x11(format!("Tauri geometry request failed: {error}"));
                return;
            }

            previous_screen_size = current_screen_size;
        }
    }
}
