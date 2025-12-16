use crate::new_types::NonEmptyStringError;
use axum::response::IntoResponse;

#[derive(thiserror::Error, Debug)]
pub enum ValidationError {
    #[error("Non-empty string error: {0}")]
    NonEmptyString(#[from] NonEmptyStringError),
    #[error("Validation error: {0}")]
    Other(String),
}

impl ValidationError {
    pub fn new(message: &str) -> Self {
        ValidationError::Other(message.to_string())
    }
}

#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error("Validation error: {0}")]
    Validation(#[from] ValidationError),

    #[error("Item not found")]
    NotFound,

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Server error: {0}")]
    Server(#[from] anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::Validation(err) => {
                (axum::http::StatusCode::BAD_REQUEST, err.to_string()).into_response()
            }
            AppError::NotFound => (
                axum::http::StatusCode::NOT_FOUND,
                "Item not found".to_string(),
            )
                .into_response(),
            AppError::Database(err) => (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", err),
            )
                .into_response(),
            AppError::Server(err) => (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                format!("Server error: {}", err),
            )
                .into_response(),
        }
    }
}
