use tauri::State;

use crate::config::AppConfig;
use crate::dpi::DpiConfig;
use crate::state::{AppState, Message};
use crate::themes;

#[tauri::command]
pub fn get_messages(state: State<'_, AppState>) -> Result<Vec<Message>, String> {
    state
        .messages
        .lock()
        .map(|m| m.clone())
        .map_err(|e| format!("State lock error: {e}"))
}

#[tauri::command]
pub fn send_message(msg: String, state: State<'_, AppState>) -> Result<Message, String> {
    let trimmed = msg.trim();
    if trimmed.is_empty() {
        return Err("Message text cannot be empty".to_string());
    }

    let mut messages = state
        .messages
        .lock()
        .map_err(|e| format!("State lock error: {e}"))?;
    let id = messages.last().map(|m| m.id + 1).unwrap_or(1);
    let new_msg = Message {
        id,
        text: trimmed.to_string(),
        is_deleted: false,
    };
    messages.push(new_msg.clone());
    Ok(new_msg)
}

#[tauri::command]
pub fn delete_message(id: u32, state: State<'_, AppState>) -> Result<Message, String> {
    let mut messages = state
        .messages
        .lock()
        .map_err(|e| format!("State lock error: {e}"))?;
    let msg = messages
        .iter_mut()
        .find(|m| m.id == id)
        .ok_or_else(|| format!("Message {id} not found"))?;
    msg.is_deleted = true;
    Ok(msg.clone())
}

#[tauri::command]
pub fn get_ghost_mode(state: State<'_, AppState>) -> Result<bool, String> {
    state
        .ghost_mode
        .lock()
        .map(|g| *g)
        .map_err(|e| format!("State lock error: {e}"))
}

#[tauri::command]
pub fn set_ghost_mode(mode: bool, state: State<'_, AppState>) -> Result<bool, String> {
    let mut ghost = state
        .ghost_mode
        .lock()
        .map_err(|e| format!("State lock error: {e}"))?;
    *ghost = mode;
    Ok(*ghost)
}

#[tauri::command]
pub fn get_dpi_config(state: State<'_, AppState>) -> Result<DpiConfig, String> {
    state
        .dpi_config
        .lock()
        .map(|c| c.clone())
        .map_err(|e| format!("State lock error: {e}"))
}

#[tauri::command]
pub fn set_dpi_config(config: DpiConfig, state: State<'_, AppState>) -> Result<DpiConfig, String> {
    let mut dpi = state
        .dpi_config
        .lock()
        .map_err(|e| format!("State lock error: {e}"))?;
    *dpi = config;
    Ok(dpi.clone())
}

#[tauri::command]
pub fn list_themes() -> Result<Vec<String>, String> {
    themes::list_themes()
}

#[tauri::command]
pub fn read_theme(name: String) -> Result<String, String> {
    themes::read_theme(&name)
}

#[tauri::command]
pub fn get_app_config() -> AppConfig {
    AppConfig::load()
}
