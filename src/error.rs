use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TaraError {
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("WebDriver / Appium error: {0}")]
    WebDriver(String),

    #[error("Process / ADB error: {0}")]
    Process(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<serde_json::Error> for TaraError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialization(err.to_string())
    }
}

impl From<serde_yaml::Error> for TaraError {
    fn from(err: serde_yaml::Error) -> Self {
        Self::Serialization(err.to_string())
    }
}

impl From<anyhow::Error> for TaraError {
    fn from(err: anyhow::Error) -> Self {
        Self::Internal(err.to_string())
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    code: &'static str,
}

impl IntoResponse for TaraError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            TaraError::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            TaraError::Validation(_) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR"),
            TaraError::WebDriver(_) => (StatusCode::BAD_GATEWAY, "WEBDRIVER_ERROR"),
            TaraError::Process(_) => (StatusCode::BAD_GATEWAY, "PROCESS_ERROR"),
            TaraError::Serialization(_) => (StatusCode::BAD_REQUEST, "SERIALIZATION_ERROR"),
            TaraError::Database(_) | TaraError::Io(_) | TaraError::Internal(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR")
            }
        };

        (
            status,
            Json(ErrorBody {
                error: self.to_string(),
                code,
            }),
        )
            .into_response()
    }
}

pub type TaraResult<T> = Result<T, TaraError>;
