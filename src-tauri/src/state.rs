use std::sync::Mutex;

#[derive(Default)]
pub struct AppState {
    pub ghost_mode: Mutex<bool>,
}
