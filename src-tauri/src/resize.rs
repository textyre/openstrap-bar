use tauri::{PhysicalSize, WebviewWindow};

pub const HEIGHT: u32 = 46;

pub fn apply(window: &WebviewWindow, width: u32) -> tauri::Result<()> {
    window.set_size(PhysicalSize::new(width, HEIGHT))?;

    #[cfg(target_os = "linux")]
    crate::linux::resize::apply(window, width, HEIGHT)?;

    Ok(())
}
