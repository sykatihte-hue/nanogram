use std::sync::Mutex;
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct Message {
    pub id: u32,
    pub text: String,
    pub is_deleted: bool,
}

pub struct AppState {
    pub ghost_mode: Mutex<bool>,
    pub messages: Mutex<Vec<Message>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            ghost_mode: Mutex::new(false),
            messages: Mutex::new(vec![Message { id: 1, text: "Test".into(), is_deleted: false }]),
        }
    }
}
