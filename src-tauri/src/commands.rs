use tauri::State;
use crate::state::{AppState, Message};

#[tauri::command]
pub fn get_messages(state: State<'_, AppState>) -> Result<Vec<Message>, String> {
    state.messages.lock().map(|m| m.clone()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn send_message(msg: String, state: State<'_, AppState>) -> Result<Message, String> {
    let mut messages = state.messages.lock().map_err(|e| e.to_string())?;
    let id = messages.last().map(|m| m.id + 1).unwrap_or(1);
    let new_msg = Message { id, text: msg, is_deleted: false };
    messages.push(new_msg.clone());
    Ok(new_msg)
}

#[tauri::command]
pub fn set_ghost_mode(mode: bool, state: State<'_, AppState>) -> Result<(), String> {
    *state.ghost_mode.lock().map_err(|e| e.to_string())? = mode;
    Ok(())
}
