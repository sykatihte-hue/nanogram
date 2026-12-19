use tauri::State;
use crate::state::AppState;

#[tauri::command]
pub fn get_messages() -> Vec<String> {
    vec!["Hello".into(), "World".into()]
}

#[tauri::command]
pub fn send_message(msg: String) {
    println!("Sending: {}", msg);
}

#[tauri::command]
pub fn set_ghost_mode(mode: bool, state: State<AppState>) {
    let mut g = state.ghost_mode.lock().unwrap();
    *g = mode;
}
