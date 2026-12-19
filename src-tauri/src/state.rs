use std::sync::Mutex;
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct Message {
    pub id: u32,
    pub text: String,
    pub is_deleted: bool,
}

#[derive(Default)]
pub struct AppState {
    pub ghost_mode: Mutex<bool>,
    pub messages: Mutex<Vec<Message>>,
}
