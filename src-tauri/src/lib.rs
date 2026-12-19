pub mod commands;
pub mod config;
pub mod dpi;
pub mod state;
pub mod themes;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_messages,
            commands::send_message,
            commands::delete_message,
            commands::get_ghost_mode,
            commands::set_ghost_mode,
            commands::get_dpi_config,
            commands::set_dpi_config,
            commands::list_themes,
            commands::read_theme,
            commands::get_app_config
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
