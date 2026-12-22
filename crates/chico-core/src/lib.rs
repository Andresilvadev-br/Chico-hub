//! Modelos, regras e persistência do CHICO HUB. Nada aqui depende do sistema operacional.
pub mod battery;
pub mod catalog;
pub mod control;
pub mod error;
pub mod model;
pub mod profile;
pub mod settings;
pub mod signing;
pub mod store;

pub use error::{Error, Result};

/// Marca um texto visível ao usuário. `tools/i18n-check` coleta estas chamadas e exige tradução.
#[inline]
pub const fn tr(s: &'static str) -> &'static str {
    s
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}
