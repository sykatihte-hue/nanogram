use tauri::State;
use crate::state::{AppState, Message};

#[tauri::command]
pub fn get_messages(state: State<AppState>) -> Vec<Message> {
    state.messages.lock().unwrap().clone()
}

#[tauri::command]
pub fn delete_message(id: u32, state: State<AppState>) {
    let mut msgs = state.messages.lock().unwrap();
    if let Some(msg) = msgs.iter_mut().find(|m| m.id == id) {
        msg.is_deleted = true;
    }
}

#[tauri::command]
pub fn set_ghost_mode(mode: bool, state: State<AppState>) {
    *state.ghost_mode.lock().unwrap() = mode;
}
