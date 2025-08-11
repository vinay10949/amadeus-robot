use once_cell::sync::Lazy;
use std::{env, net::Ipv4Addr};

#[derive(Debug)]
pub struct RuntimeConfig {
    pub version_3b: [u8; 3],
    pub work_folder: String,
    pub offline: bool,
    pub http_ipv4: Ipv4Addr,
    pub http_port: u16,
    pub udp_ipv4: Ipv4Addr,
    pub udp_port: u16,
    pub seednodes: Vec<String>,
    pub othernodes: Vec<String>,
    pub trustfactor: f64,
    pub trainer_pk_b58: String,
    pub trainer_pk: Vec<u8>,
    pub trainer_sk: Vec<u8>,
    pub archival_node: bool,
    pub autoupdate: bool,
    pub computor_type: Option<String>,
    pub snapshot_height: u64,
}

/// This can be called directly in tests to re-load config with different env vars.
pub fn load_config() -> RuntimeConfig {
    let version_str = env!("CARGO_PKG_VERSION").trim_start_matches('v');

    let version_parts: Vec<u8> = version_str
        .split('.')
        .filter_map(|s| s.parse().ok())
        .collect();

    let version_3b = [version_parts[0], version_parts[1], version_parts[2]];

    // --- Work folder ---
    let work_folder = env::var("WORKFOLDER").unwrap_or("DEFAULT".to_string());
    // fs::create_dir_all(&work_folder).expect("Failed to create work folder");

    // --- Offline flag ---
    let offline = env::var("OFFLINE").is_ok();

    // --- IPv4 parsing ---
    let http_ipv4: Ipv4Addr = env::var("HTTP_IPV4")
        .unwrap_or_else(|_| "0.0.0.0".to_string())
        .parse()
        .expect("Invalid HTTP_IPV4");

    let http_port: u16 = env::var("HTTP_PORT")
        .unwrap_or_else(|_| "80".to_string())
        .parse()
        .unwrap();

    let udp_ipv4: Ipv4Addr = env::var("UDP_IPV4")
        .unwrap_or_else(|_| "0.0.0.0".to_string())
        .parse()
        .expect("Invalid UDP_IPV4");

    let udp_port: u16 = 36969;

    // --- Seed nodes for bootstrapping  ---
    let seednodes = vec!["104.218.45.23".into(), "72.9.144.110".into()];
    let othernodes: Vec<String> = env::var("OTHERNODES")
        .map(|v| v.split(',').map(|s| s.to_string()).collect())
        .unwrap_or_default();

    // --- Trust factor ---
    let trustfactor: f64 = env::var("TRUSTFACTOR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.8);

    // --- Trainer keys ---
    let sk_path = "sk_path".to_string();
    let (trainer_sk, trainer_pk) = {
        //We need to generate it depending on type of curve or fetch
        let sk = Vec::new();
        let pk = Vec::new();
        (sk, pk)
    };
    let trainer_pk_b58 = "SAMPLE_PK".to_string();

    let archival_node = matches!(
        env::var("ARCHIVALNODE").as_deref(),
        Ok("true") | Ok("y") | Ok("yes")
    );
    let autoupdate = matches!(
        env::var("AUTOUPDATE").as_deref(),
        Ok("true") | Ok("y") | Ok("yes")
    );

    // --- Computor type ---
    let computor_type = match env::var("COMPUTOR").ok().as_deref() {
        Some("trainer") => Some("trainer".into()),
        Some(_) => Some("default".into()),
        None => None,
    };

    // --- Snapshot height ---
    let snapshot_height: u64 = env::var("SNAPSHOT_HEIGHT")
        .unwrap_or_else(|_| "24875547".to_string())
        .parse()
        .unwrap();

    RuntimeConfig {
        version_3b,
        work_folder,
        offline,
        http_ipv4,
        http_port,
        udp_ipv4,
        udp_port,
        seednodes,
        othernodes,
        trustfactor,
        trainer_pk_b58,
        trainer_pk,
        trainer_sk,
        archival_node,
        autoupdate,
        computor_type,
        snapshot_height,
    }
}

/// Production static config — in tests, call `load_config()` instead
pub static CONFIG: Lazy<RuntimeConfig> = Lazy::new(load_config);

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_override_env_vars() {
        unsafe {
            env::set_var("HTTP_PORT", "1234");
            env::set_var("UDP_IPV4", "192.168.0.1");
            env::set_var("TRUSTFACTOR", "0.95");
            env::set_var("SNAPSHOT_HEIGHT", "99999");
        }

        let cfg = load_config();

        assert_eq!(cfg.http_port, 1234);
        assert_eq!(cfg.udp_ipv4, "192.168.0.1".parse::<Ipv4Addr>().unwrap());
        assert_eq!(cfg.trustfactor, 0.95);
        assert_eq!(cfg.snapshot_height, 99999);
    }
}
