mod bar_window;
mod resize;
mod system_info;
mod window_shape;
mod workspace;

#[cfg(target_os = "linux")]
mod linux;

use tauri::Manager;

pub fn run() {
    #[cfg(target_os = "linux")]
    linux::prepare_webkit();

    tauri::Builder::default()
        .setup(|app| {
            app.manage(system_info::SystemTelemetryState::new().map_err(std::io::Error::other)?);
            let window = bar_window::build(app)?;

            #[cfg(target_os = "linux")]
            {
                linux::configure(&window)?;
                app.manage(linux::WindowShape::connect(&window)?);
                workspace::start_monitor(app.handle().clone());
            }

            window.show()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            system_info::get_system_telemetry,
            workspace::get_workspaces,
            workspace::switch_workspace,
            window_shape::set_window_shape
        ])
        .run(tauri::generate_context!())
        .expect("failed to run OpenStrap Bar");
}
