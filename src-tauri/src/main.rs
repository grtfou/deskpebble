// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod applog;
mod commands;
mod desktop;
mod holidays;
mod model;
mod occurrences;
mod popups;
mod stall;
mod state;
mod store;
mod transfer;
mod tray;
mod window_manager;

use tauri::{Manager, RunEvent};

/// Quits the copy of DeskPebble that is running, then exits.
const QUIT_FLAG: &str = "--quit";

fn main() {
    let builder = tauri::Builder::default();
    // Its shortcuts work although the menu bar never shows (see `app_menu`).
    #[cfg(target_os = "macos")]
    let builder = builder.menu(tray::app_menu);
    let app = builder
        // Must be the first plugin: a second launch just exits, so two
        // copies never write the same files.
        // Opening DeskPebble again while it runs shows hidden windows;
        // with `--quit` it quits the running copy, just like the menu does
        // (the Windows installer uses this, see windows/hooks.nsh).
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if args.iter().any(|a| a == QUIT_FLAG) {
                tray::quit(app);
            } else if window_manager::is_hidden() {
                window_manager::set_hidden(app, false);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .invoke_handler(tauri::generate_handler![
            commands::report_error,
            commands::get_settings,
            commands::set_locked,
            commands::show_calendar_menu,
            commands::list_events,
            commands::list_holidays,
            commands::day_started,
            commands::list_all_events,
            commands::save_event,
            commands::delete_event,
            commands::get_note,
            commands::save_note_content,
            commands::open_link,
            commands::create_note,
            commands::show_note_menu,
            commands::open_editor,
            commands::editor_target,
            commands::editor_shows,
            commands::show_tooltip,
            commands::tooltip_ready,
            commands::place_tooltip,
            commands::hide_tooltip,
            commands::toast_done,
            commands::export_data,
            commands::choose_import,
            commands::open_import,
            commands::run_import,
            commands::forget_import,
            commands::last_import,
            commands::undo_import,
        ])
        .on_menu_event(|app, event| tray::on_menu_event(app, event.id().as_ref()))
        .setup(|app| {
            // `--quit` got this far, so no other copy runs (see the
            // single-instance plugin above): nothing to do.
            if window_manager::has_flag(QUIT_FLAG) {
                app.handle().cleanup_before_exit();
                std::process::exit(0);
            }

            // No Dock icon and no Cmd+Tab entry: the app lives in the menu bar.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            // First, so problems loading the data are logged.
            if let Ok(dir) = app.path().app_log_dir() {
                applog::init(dir);
            }

            // `--data-dir=PATH` uses another folder, for tests.
            let dir = match std::env::args().find_map(|a| a.strip_prefix("--data-dir=").map(Into::into)) {
                Some(dir) => dir,
                None => app.path().app_data_dir()?,
            };
            app.manage(state::AppState::load(&dir)?);
            app.manage(popups::Tooltip::default());
            app.manage(popups::Editor::default());
            app.manage(transfer::Pending::default());
            // Windows: brings desk windows back after Win+D (backup measure).
            desktop::watch_show_desktop();

            tray::init(app.handle())?;
            window_manager::restore_windows(app.handle())?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while starting DeskPebble");

    app.run(|_app, event| match event {
        // Deleting the last window must not quit; only the menu's Quit does.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        // macOS: opening DeskPebble again tells the running copy, instead of
        // starting a second one (see the single-instance plugin above).
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } if window_manager::is_hidden() => window_manager::set_hidden(_app, false),
        _ => {}
    });
}
