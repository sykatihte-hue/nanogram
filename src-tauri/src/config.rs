use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct AppConfig {
    pub api_id: Option<String>,
    pub api_hash_configured: bool,
}

impl AppConfig {
    pub fn load() -> Self {
        let api_id = option_env!("NANOGRAM_API_ID")
            .filter(|v| !v.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| std::env::var("NANOGRAM_API_ID").ok().filter(|v| !v.is_empty()));

        let api_hash_configured = option_env!("NANOGRAM_API_HASH")
            .filter(|v| !v.is_empty())
            .is_some()
            || std::env::var("NANOGRAM_API_HASH")
                .ok()
                .filter(|v| !v.is_empty())
                .is_some();

        Self {
            api_id,
            api_hash_configured,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_does_not_panic() {
        let _ = AppConfig::load();
    }
}
