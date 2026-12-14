// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod desktop;
mod tray;
mod window_manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // No Dock icon and no Cmd+Tab entry: the app lives in the menu bar.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            tray::init(app.handle())?;
            window_manager::open_spike_windows(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running DeskPebble");
}
