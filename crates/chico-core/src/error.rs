use crate::tr;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Invalid(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Unsupported(String),
    #[error("{0}")]
    Device(String),
    #[error("{}", tr("O dispositivo não respondeu. Ele pode estar em suspensão ou fora de alcance."))]
    Timeout,
    #[error("{}", tr("O dispositivo foi desconectado durante a operação."))]
    Disconnected,
    #[error("{0}")]
    Platform(String),
    #[error("{0}")]
    Untrusted(String),
    #[error("{0}")]
    Network(String),
    #[error("falha no armazenamento local: {0}")]
    Storage(#[from] rusqlite::Error),
    #[error("falha de arquivo: {0}")]
    Io(#[from] std::io::Error),
    #[error("dados inválidos: {0}")]
    Json(#[from] serde_json::Error),
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Error::Invalid(_) => "invalid",
            Error::NotFound(_) => "not_found",
            Error::Unsupported(_) => "unsupported",
            Error::Device(_) => "device",
            Error::Timeout => "timeout",
            Error::Disconnected => "disconnected",
            Error::Platform(_) => "platform",
            Error::Untrusted(_) => "untrusted",
            Error::Network(_) => "network",
            Error::Storage(_) => "storage",
            Error::Io(_) => "io",
            Error::Json(_) => "json",
        }
    }
    pub fn invalid(s: impl Into<String>) -> Self {
        Error::Invalid(s.into())
    }
    pub fn unsupported(s: impl Into<String>) -> Self {
        Error::Unsupported(s.into())
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
