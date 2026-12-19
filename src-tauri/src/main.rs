#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod state;
mod dpi;
mod themes;
mod commands;
mod config;

use crate::state::AppState;

fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_messages,
            commands::send_message,
            commands::set_ghost_mode
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
