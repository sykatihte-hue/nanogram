use serde::{Deserialize, Serialize};

pub const DEFAULT_DPI_FLAGS: &str = "--ip 127.0.0.1 --port 1080 -s 1 -o 1 -r 1+s";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DpiConfig {
    pub enabled: bool,
    pub flags: String,
}

impl Default for DpiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            flags: DEFAULT_DPI_FLAGS.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_dpi_config_is_disabled_with_flags() {
        let cfg = DpiConfig::default();
        assert!(!cfg.enabled);
        assert_eq!(cfg.flags, DEFAULT_DPI_FLAGS);
    }
}
