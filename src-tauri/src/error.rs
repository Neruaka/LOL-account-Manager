use crate::types::ApiErrorDto;
use reqwest::StatusCode;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error("forbidden: {0}")]
    Forbidden(String),
    #[error("rate limited: {message}")]
    RateLimited {
        message: String,
        retry_after_seconds: u64,
    },
    #[error("external api failure ({status}): {message}")]
    External { status: StatusCode, message: String },
    #[error("internal error: {0}")]
    Internal(String),
}

impl From<AppError> for ApiErrorDto {
    fn from(value: AppError) -> Self {
        match value {
            AppError::Database(message) => ApiErrorDto {
                code: "DATABASE_ERROR".to_string(),
                message: message.to_string(),
                retry_after_seconds: None,
            },
            AppError::Network(message) => ApiErrorDto {
                code: "NETWORK_ERROR".to_string(),
                message: message.to_string(),
                retry_after_seconds: None,
            },
            AppError::NotFound(message) => ApiErrorDto {
                code: "NOT_FOUND".to_string(),
                message,
                retry_after_seconds: None,
            },
            AppError::Validation(message) => ApiErrorDto {
                code: "VALIDATION_ERROR".to_string(),
                message,
                retry_after_seconds: None,
            },
            AppError::Conflict(message) => ApiErrorDto {
                code: "CONFLICT".to_string(),
                message,
                retry_after_seconds: None,
            },
            AppError::Unauthorized(message) => ApiErrorDto {
                code: "UNAUTHORIZED".to_string(),
                message,
                retry_after_seconds: None,
            },
            AppError::Forbidden(message) => ApiErrorDto {
                code: "FORBIDDEN".to_string(),
                message,
                retry_after_seconds: None,
            },
            AppError::RateLimited {
                message,
                retry_after_seconds,
            } => ApiErrorDto {
                code: "RATE_LIMITED".to_string(),
                message,
                retry_after_seconds: Some(retry_after_seconds),
            },
            AppError::External { status, message } => ApiErrorDto {
                code: format!("EXTERNAL_{}", status.as_u16()),
                message,
                retry_after_seconds: None,
            },
            AppError::Internal(message) => ApiErrorDto {
                code: "INTERNAL_ERROR".to_string(),
                message,
                retry_after_seconds: None,
            },
        }
    }
}
