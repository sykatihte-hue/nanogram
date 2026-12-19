pub mod state;
pub mod dpi;
pub mod themes;
pub mod commands;
pub mod config;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_messages,
            commands::send_message,
            commands::set_ghost_mode
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
