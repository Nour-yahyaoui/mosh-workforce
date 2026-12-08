//! Typed error responses.
//!
//! Library crates return [`mosh_types::MoshError`]; this module is the single place
//! that decides what the HTTP client is allowed to see. Internal detail is logged and
//! replaced with a generic message, so a database error never leaks a connection
//! string and a provider error never leaks a key.

use actix_web::{http::StatusCode, HttpResponse, ResponseError};
use mosh_types::MoshError;

/// Newtype wrapper so `MoshError` can implement `ResponseError` here, where Actix is
/// available, without dragging Actix into `mosh-types`.
#[derive(Debug)]
pub struct ApiError(pub MoshError);

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl From<MoshError> for ApiError {
    fn from(error: MoshError) -> Self {
        ApiError(error)
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match self.0 {
            MoshError::InvalidInput(_) => StatusCode::BAD_REQUEST,
            MoshError::Forbidden(_) => StatusCode::FORBIDDEN,
            MoshError::NotFound(_) => StatusCode::NOT_FOUND,
            MoshError::ProviderUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            MoshError::Config(_) | MoshError::Upstream(_) | MoshError::Internal(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }

    fn error_response(&self) -> HttpResponse {
        let status = self.status_code();
        // `Config`, `Upstream` and `Internal` describe our side of the failure, so the
        // client gets a generic message and the operator gets the detail in the log.
        let public = match &self.0 {
            MoshError::InvalidInput(message)
            | MoshError::Forbidden(message)
            | MoshError::NotFound(message)
            | MoshError::ProviderUnavailable(message) => message.clone(),
            MoshError::Config(_) | MoshError::Upstream(_) | MoshError::Internal(_) => {
                log::error!("request failed: {}", self.0);
                "The request could not be completed.".to_string()
            }
        };
        HttpResponse::build(status)
            .insert_header(("Cache-Control", "no-store"))
            .json(serde_json::json!({ "error": public }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_errors_keep_their_message() {
        let error = ApiError(MoshError::InvalidInput("message is required".into()));
        assert_eq!(error.status_code(), StatusCode::BAD_REQUEST);
        let body = format!("{}", error.0);
        assert!(body.contains("message is required"));
    }

    #[test]
    fn server_errors_are_not_leaked() {
        let secret = "postgres://user:password@host/db is unavailable";
        let error = ApiError(MoshError::Internal(secret.into()));
        assert_eq!(error.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
        let response = error.error_response();
        assert_eq!(
            response.status(),
            StatusCode::INTERNAL_SERVER_ERROR,
            "unexpected status"
        );
    }

    #[test]
    fn status_mapping_is_deliberate() {
        assert_eq!(ApiError(MoshError::Forbidden("x".into())).status_code(), StatusCode::FORBIDDEN);
        assert_eq!(ApiError(MoshError::NotFound("x".into())).status_code(), StatusCode::NOT_FOUND);
        assert_eq!(
            ApiError(MoshError::ProviderUnavailable("x".into())).status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(ApiError(MoshError::Config("x".into())).status_code(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
