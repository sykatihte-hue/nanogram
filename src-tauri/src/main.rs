use std::sync::Mutex;
use crate::state::{AppState, Message};
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod state;
mod dpi;
mod themes;
mod commands;
mod config;

fn main() {
    tauri::Builder::default()
        .manage(state::AppState { ghost_mode: Mutex::new(false), messages: Mutex::new(vec![Message { id: 1, text: "Test".into(), is_deleted: false }]) })
        .invoke_handler(tauri::generate_handler![
            commands::get_messages,
            commands::send_message,
            commands::set_ghost_mode
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
