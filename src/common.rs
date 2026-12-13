use std::env;

use log::LevelFilter;

pub fn get_env_log() -> Option<LevelFilter> {
    match env::var("RUST_LOG").ok()?.to_lowercase().as_str() {
        "err" | "error" => Some(LevelFilter::Error),
        "warn" | "warning" => Some(LevelFilter::Warn),
        "info" => Some(LevelFilter::Info),
        "debug" => Some(LevelFilter::Debug),
        "trace" => Some(LevelFilter::Trace),
        _ => None,
    }
}
