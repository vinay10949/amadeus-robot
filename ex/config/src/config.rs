use once_cell::sync::Lazy;
use std::env;

#[derive(Debug)]
pub struct AmaConfig {
    pub version: String,
    pub entry_size: usize,
    pub tx_size: usize,
    pub attestation_size: usize,
    pub quorum: u32,
}

#[derive(Debug)]
pub struct LoggerConfig {
    pub truncate: String,
}

#[derive(Debug)]
pub struct AppConfig {
    pub ama: AmaConfig,
    pub logger: LoggerConfig,
}

/// Load config from environment variables
pub fn load_config() -> AppConfig {
    AppConfig {
        ama: AmaConfig {
            version: env!("CARGO_PKG_VERSION").to_string(),
            entry_size: env::var("ENTRY_SIZE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(524_288),
            tx_size: env::var("TX_SIZE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(393_216),
            attestation_size: env::var("ATTESTATION_SIZE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(512),
            quorum: env::var("QUORUM")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3),
        },
        logger: LoggerConfig {
            truncate: env::var("LOGGER_TRUNCATE").unwrap_or_else(|_| "infinity".to_string()),
        },
    }
}

pub static CONFIG: Lazy<AppConfig> = Lazy::new(load_config);

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    #[test]
    fn test_overridden_values() {
        unsafe {
            env::set_var("ENTRY_SIZE", "1000");
            env::set_var("TX_SIZE", "2000");
            env::set_var("ATTESTATION_SIZE", "300");
            env::set_var("QUORUM", "5");
            env::set_var("LOGGER_TRUNCATE", "1024");
        }
        let cfg = load_config();

        assert_eq!(cfg.ama.entry_size, 1000);
        assert_eq!(cfg.ama.tx_size, 2000);
        assert_eq!(cfg.ama.attestation_size, 300);
        assert_eq!(cfg.ama.quorum, 5);
        assert_eq!(cfg.logger.truncate, "1024");
    }
}
