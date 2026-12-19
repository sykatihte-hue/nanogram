use serde::Serialize;
use std::sync::Mutex;

use crate::dpi::DpiConfig;

#[derive(Clone, Debug, Serialize)]
pub struct Message {
    pub id: u32,
    pub text: String,
    pub is_deleted: bool,
}

pub struct AppState {
    pub ghost_mode: Mutex<bool>,
    pub messages: Mutex<Vec<Message>>,
    pub dpi_config: Mutex<DpiConfig>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            ghost_mode: Mutex::new(false),
            messages: Mutex::new(vec![
                Message {
                    id: 1,
                    text: "NanoGram mock backend ready.".into(),
                    is_deleted: false,
                },
                Message {
                    id: 2,
                    text: "This message was marked as deleted.".into(),
                    is_deleted: true,
                },
            ]),
            dpi_config: Mutex::new(DpiConfig::default()),
        }
    }
}
