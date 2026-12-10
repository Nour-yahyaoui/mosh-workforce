//! The transport boundary: one request in, one reply out.
//!
//! Desugared by hand rather than with `async-trait`, because the crate is not in the lockfile and
//! CI builds `--locked`: a new dependency is a lockfile edit, and this needs none. A boxed future
//! is what that crate would have generated anyway, minus the macro.

use std::future::Future;
use std::pin::Pin;

use crate::Reply;

pub type ReplyFuture<'a> = Pin<Box<dyn Future<Output = Result<Reply, TransportError>> + Send + 'a>>;

/// Anything that can answer a [`crate::Request`]: an HTTP provider, or a fixture in a test.
pub trait Transport: Send + Sync {
    fn send<'a>(&'a self, request: crate::Request) -> ReplyFuture<'a>;
}

/// Why a request produced no usable reply.
///
/// Each variant is something the caller does differently: `Rejected` means the request was wrong
/// and will be wrong again; `Unavailable` means try later; `MalformedArguments` is the only one
/// that a corrective turn has already been tried for.
#[derive(Debug, Clone, PartialEq)]
pub enum TransportError {
    /// The provider refused the request itself — a bad model id, a 400, a bad key.
    Rejected(String),
    /// The provider is unreachable, rate-limited, or out of quota. Retrying later is the answer.
    Unavailable(String),
    /// The model produced a tool call whose arguments are not JSON, twice.
    MalformedArguments {
        tool: String,
        text: String,
    },
    /// The body was not the shape a completion has.
    Unreadable(String),
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransportError::Rejected(detail) => {
                write!(f, "the model refused the request: {detail}")
            }
            TransportError::Unavailable(detail) => {
                write!(f, "the model is unavailable: {detail}")
            }
            TransportError::MalformedArguments { tool, .. } => {
                write!(f, "the model sent unusable arguments for {tool}, twice")
            }
            TransportError::Unreadable(detail) => write!(f, "unreadable reply: {detail}"),
        }
    }
}

impl std::error::Error for TransportError {}
