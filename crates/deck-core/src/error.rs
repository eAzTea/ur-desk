use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ErrorView {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// Why the phone server could not (keep) run. Codes are translated by the UI.
#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum ServerError {
    #[error("port {0} is already in use")]
    PortInUse(u16),
    #[error("port {0} may not be used (blocked or reserved)")]
    PortBlocked(u16),
    #[error("address {0} is not available on this PC")]
    AddressUnavailable(String),
    #[error("no usable network adapter found")]
    NoNetwork,
    #[error("{0}")]
    Other(String),
}

impl ServerError {
    pub fn view(&self) -> ErrorView {
        let (code, detail) = match self {
            ServerError::PortInUse(p) => ("portInUse", Some(p.to_string())),
            ServerError::PortBlocked(p) => ("portBlocked", Some(p.to_string())),
            ServerError::AddressUnavailable(a) => ("addressUnavailable", Some(a.clone())),
            ServerError::NoNetwork => ("noNetwork", None),
            ServerError::Other(m) => ("serverOther", Some(m.clone())),
        };
        ErrorView { code: code.into(), detail }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error(transparent)]
    Load(#[from] crate::storage::LoadError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Server(#[from] ServerError),
    #[error("{0}")]
    Other(String),
}
