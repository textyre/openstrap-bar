use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct WindowShapeRectangle {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[tauri::command]
pub fn set_window_shape(
    app: AppHandle,
    rectangles: Vec<WindowShapeRectangle>,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        return app
            .state::<crate::linux::WindowShape>()
            .apply(&rectangles)
            .map_err(|error| error.to_string());
    }

    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, rectangles);
        Ok(())
    }
}
