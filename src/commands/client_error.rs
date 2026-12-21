use reqwest::StatusCode;

use crate::{
    client::{ClientError, error::CLOUD_REST_REFUSAL},
    error::{AppError, ErrorCode, ErrorDetails},
    exit_code::StableExitCode,
    redaction::Redactor,
};

pub(crate) fn protocol_diagnostic_details(
    success_status_received: bool,
    diagnostic: Option<crate::client::ResponseDiagnostic>,
    redactor: &Redactor<'_>,
) -> ErrorDetails {
    let mut details = protocol_error_details(success_status_received);
    if let Some(diagnostic) = diagnostic {
        details.response_path = Some(redactor.redact(&diagnostic.path));
        details.response_error = Some(diagnostic.kind);
    }
    details
}

pub(crate) fn map_client_error(
    error: ClientError,
    redactor: &Redactor<'_>,
    operation: &str,
) -> AppError {
    map_client_error_with_optional_not_found(error, redactor, operation, None)
}

pub(crate) fn map_client_error_with_not_found(
    error: ClientError,
    redactor: &Redactor<'_>,
    operation: &str,
    not_found_message: &str,
) -> AppError {
    map_client_error_with_optional_not_found(error, redactor, operation, Some(not_found_message))
}

pub(crate) fn map_scoped_resource_error(
    error: ClientError,
    redactor: &Redactor<'_>,
    operation: &str,
) -> AppError {
    let native_error = match &error {
        ClientError::Server { server_error, .. } => server_error.as_deref(),
        _ => None,
    };
    let message = match native_error {
        Some("Board not found") => "the Wekan board was not found",
        Some("Card not found") => "the source card was not found on that board",
        Some("Dependency not found") => "the dependency was not found on that card",
        Some("Custom field not found") => "the custom field was not found on that board",
        Some("Dropdown item not found") => "the dropdown item was not found in that custom field",
        _ => "Wekan could not find the requested resource",
    };
    map_client_error_with_not_found(error, redactor, operation, message)
}

fn map_client_error_with_optional_not_found(
    error: ClientError,
    redactor: &Redactor<'_>,
    operation: &str,
    not_found_message: Option<&str>,
) -> AppError {
    let (code, message, exit_code, details) = match error {
        ClientError::Build(_) => (
            ErrorCode::InternalError,
            format!("the {operation} HTTP client could not be initialized"),
            StableExitCode::Internal,
            ErrorDetails::default(),
        ),
        ClientError::Transport(error) => (
            ErrorCode::TransportError,
            format!("the {operation} request could not be completed: {error}"),
            StableExitCode::Transport,
            ErrorDetails::default(),
        ),
        ClientError::UnexpectedRedirect { status } => (
            ErrorCode::UnexpectedRedirect,
            format!("the {operation} request received an unexpected redirect"),
            StableExitCode::Transport,
            response_error_details(status, None),
        ),
        ClientError::ResponseTooLarge {
            limit_bytes,
            status,
            retry_after_seconds,
        } => response_body_error(
            format!("the {operation} response exceeded the {limit_bytes}-byte limit"),
            status,
            retry_after_seconds,
            operation,
            not_found_message,
        ),
        ClientError::ResponseBody {
            status,
            retry_after_seconds,
            ..
        } => response_body_error(
            format!("the {operation} response body could not be read"),
            status,
            retry_after_seconds,
            operation,
            not_found_message,
        ),
        ClientError::Protocol {
            diagnostic,
            message,
            success_status_received,
        } => (
            ErrorCode::ProtocolError,
            message,
            StableExitCode::Transport,
            crate::commands::client_error::protocol_diagnostic_details(
                success_status_received,
                diagnostic,
                redactor,
            ),
        ),
        ClientError::EmbeddedProtocol {
            http_status,
            server_error,
            server_reason,
            server_message,
            server_error_type,
            server_is_client_safe,
        } => {
            let is_not_found =
                not_found_message.is_some() && server_error.as_deref() == Some("not-found");
            let code = if is_not_found {
                ErrorCode::NotFound
            } else {
                ErrorCode::ProtocolError
            };
            (
                code,
                if is_not_found {
                    status_error_message(code, operation, not_found_message)
                } else {
                    format!("the {operation} response contained a Wekan error without statusCode")
                },
                StableExitCode::Server,
                embedded_protocol_error_details(
                    http_status,
                    server_error,
                    server_reason,
                    server_message,
                    server_error_type,
                    server_is_client_safe,
                    redactor,
                ),
            )
        }
        ClientError::Server {
            status,
            server_error,
            server_reason,
            retry_after_seconds,
        } => {
            let (code, message) = server_diagnostic(
                status.as_u16(),
                operation,
                server_error.as_deref(),
                server_reason.as_deref(),
                not_found_message,
            );
            let details = server_error_details(
                status,
                server_error,
                server_reason,
                retry_after_seconds,
                redactor,
            );
            (code, message, StableExitCode::Server, details)
        }
        ClientError::EmbeddedServer {
            http_status,
            wekan_status_code,
            server_error,
            server_reason,
        } => {
            let (code, message) = server_diagnostic(
                wekan_status_code,
                operation,
                server_error.as_deref(),
                server_reason.as_deref(),
                not_found_message,
            );
            let details = embedded_server_error_details(
                http_status,
                wekan_status_code,
                server_error,
                server_reason,
                redactor,
            );
            (code, message, StableExitCode::Server, details)
        }
    };

    AppError::new(code, redactor.redact(&message), exit_code).with_details(details)
}

// Only translate known Wekan diagnostics. Unknown text stays in the redacted
// details, and an unrelated 404 (for example a disabled hook) stays a server error.
fn server_diagnostic(
    status: u16,
    operation: &str,
    error: Option<&str>,
    reason: Option<&str>,
    fallback: Option<&str>,
) -> (ErrorCode, String) {
    let message = match (status, error, reason) {
        (404, Some(CLOUD_REST_REFUSAL), _) => {
            return (
                ErrorCode::ServerError,
                "Wekan refused REST access at the Cloud Panel address. Check the server URL and login status.".to_owned(),
            );
        }
        (404, Some("Board not found"), _) if fallback.is_none() => {
            Some("The requested board was not found.")
        }
        (404, Some("User not found"), _) if fallback.is_none() => {
            Some("The requested user was not found.")
        }
        (404, Some("Card not found"), _) if fallback.is_none() => {
            Some("The requested card was not found on this board.")
        }
        (404, Some("Run not found"), _) => Some("The requested bot run was not found."),
        (404, Some("Assignee not found"), _) => {
            Some("The requested assignee was not found on this card.")
        }
        (404, Some("Parent comment not found"), _) => {
            Some("The parent comment was not found on this card.")
        }
        (412, _, Some("revision-conflict")) | (412, Some("Revision no longer matches"), _) => {
            return (
                ErrorCode::ServerError,
                format!(
                    "The revision supplied for {operation} is stale. Read the latest version and review the changes before retrying."
                ),
            );
        }
        (409, Some("The last board admin cannot be removed"), _) => {
            return (
                ErrorCode::ServerError,
                "Cannot remove the last administrator from this board.".to_owned(),
            );
        }
        (409, Some("Assignee effort is disabled on this board"), _) => {
            return (
                ErrorCode::ServerError,
                "Assignee effort is disabled on this board.".to_owned(),
            );
        }
        _ => fallback,
    };
    let code = status_error_code(status, message.is_some());
    (code, status_error_message(code, operation, message))
}

fn response_body_error(
    message: String,
    status: StatusCode,
    retry_after_seconds: Option<u64>,
    operation: &str,
    not_found_message: Option<&str>,
) -> (ErrorCode, String, StableExitCode, ErrorDetails) {
    if status == StatusCode::OK {
        return (
            ErrorCode::ProtocolError,
            message,
            StableExitCode::Transport,
            response_error_details(status, retry_after_seconds),
        );
    }

    let code = status_error_code(status.as_u16(), not_found_message.is_some());
    (
        code,
        status_error_message(code, operation, not_found_message),
        StableExitCode::Server,
        response_error_details(status, retry_after_seconds),
    )
}

const fn status_error_code(status: u16, map_not_found: bool) -> ErrorCode {
    match status {
        401 => ErrorCode::AuthenticationRejected,
        403 => ErrorCode::PermissionDenied,
        404 if map_not_found => ErrorCode::NotFound,
        _ => ErrorCode::ServerError,
    }
}

fn status_error_message(
    code: ErrorCode,
    operation: &str,
    not_found_message: Option<&str>,
) -> String {
    match code {
        ErrorCode::AuthenticationRejected => {
            format!("Wekan rejected authentication for {operation}.")
        }
        ErrorCode::PermissionDenied => format!("Wekan denied permission for {operation}"),
        ErrorCode::NotFound => not_found_message
            .expect("not-found mapping requires a dedicated message")
            .to_owned(),
        _ => format!("Wekan rejected the {operation} request"),
    }
}

pub(crate) fn protocol_error_details(success_status_received: bool) -> ErrorDetails {
    ErrorDetails {
        http_status: success_status_received.then_some(StatusCode::OK.as_u16()),
        ..ErrorDetails::default()
    }
}

pub(crate) fn response_error_details(
    status: StatusCode,
    retry_after_seconds: Option<u64>,
) -> ErrorDetails {
    ErrorDetails {
        http_status: Some(status.as_u16()),
        retry_after_seconds: retry_after_for_status(status, retry_after_seconds),
        ..ErrorDetails::default()
    }
}

fn retry_after_for_status(status: StatusCode, retry_after_seconds: Option<u64>) -> Option<u64> {
    (status == StatusCode::TOO_MANY_REQUESTS)
        .then_some(retry_after_seconds)
        .flatten()
}

pub(crate) fn server_error_details(
    status: StatusCode,
    server_error: Option<String>,
    server_reason: Option<String>,
    retry_after_seconds: Option<u64>,
    redactor: &Redactor<'_>,
) -> ErrorDetails {
    let mut details = response_error_details(status, retry_after_seconds);
    details.server_error = server_error.map(|value| redactor.redact(&value));
    details.server_reason = server_reason.map(|value| redactor.redact(&value));
    details
}

pub(crate) fn embedded_server_error_details(
    http_status: StatusCode,
    wekan_status_code: u16,
    server_error: Option<String>,
    server_reason: Option<String>,
    redactor: &Redactor<'_>,
) -> ErrorDetails {
    ErrorDetails {
        http_status: Some(http_status.as_u16()),
        wekan_status_code: Some(wekan_status_code),
        server_error: server_error.map(|value| redactor.redact(&value)),
        server_reason: server_reason.map(|value| redactor.redact(&value)),
        ..ErrorDetails::default()
    }
}

pub(crate) fn embedded_protocol_error_details(
    http_status: StatusCode,
    server_error: Option<String>,
    server_reason: Option<String>,
    server_message: Option<String>,
    server_error_type: Option<String>,
    server_is_client_safe: Option<bool>,
    redactor: &Redactor<'_>,
) -> ErrorDetails {
    ErrorDetails {
        http_status: Some(http_status.as_u16()),
        server_error: server_error.map(|value| redactor.redact(&value)),
        server_reason: server_reason.map(|value| redactor.redact(&value)),
        server_message: server_message.map(|value| redactor.redact(&value)),
        server_error_type: server_error_type.map(|value| redactor.redact(&value)),
        server_is_client_safe,
        ..ErrorDetails::default()
    }
}
