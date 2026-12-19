use std::sync::Mutex;

#[derive(Clone)]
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
