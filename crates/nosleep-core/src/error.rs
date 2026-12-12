//! Errors. A repository returns `Result<_, ApiError>`; a controller turns that into
//! `AppError` and keeps it in its `Error` state. Wire types (`reqwest::Error`,
//! `serde_json::Error`) never leave this module.

use thiserror::Error;

/// Joins an error with its `source()` chain ("a: b: c"). The wire error types stay out
/// of `ApiError` (it must be `Clone + Eq`), but their cause is not thrown away.
pub fn describe(e: &(dyn std::error::Error + 'static)) -> String {
    let mut out = e.to_string();
    let mut cur = e.source();
    while let Some(c) = cur {
        out.push_str(": ");
        out.push_str(&c.to_string());
        cur = c.source();
    }
    out
}

/// Why a request never got an answer. Finer reasons can be added later; a `match` over it
/// is exhaustive on purpose, so a new one is a compile error until every screen handles it.
/// In the browser the reason is hidden by `fetch`, so there it is always `Other`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkFailure {
    /// The server did not answer in time.
    Timeout,
    /// Could not open a connection: offline, DNS, refused.
    Connect,
    /// Anything else, or the reason is not known.
    Other,
}

/// Everything that can go wrong while talking to Reddit.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ApiError {
    /// No connection, DNS failure, timeout, CORS block. `kind` is what a screen can act
    /// on; `detail` is the full cause chain for the log (never shown to the user).
    #[error("network error ({kind:?}): {detail}")]
    Network {
        kind: NetworkFailure,
        detail: String,
    },
    /// Reddit answered 429.
    #[error("rate limited by Reddit")]
    RateLimited,
    /// 404 / 403 / 410: subreddit or post does not exist or is private/removed.
    #[error("not found")]
    NotFound,
    /// Any other non-success status.
    #[error("server answered with status {0}")]
    Status(u16),
    /// The body was not what we expected.
    #[error("unexpected response: {0}")]
    Malformed(String),
}

/// Error kept in controller states. One enum so a view can map it to text exhaustively.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AppError {
    #[error(transparent)]
    Api(#[from] ApiError),
}

impl AppError {
    /// Expected failures (the network, 404, 429) are only logged; everything else is
    /// also a candidate for a crash reporter. One place decides, as the rules ask.
    pub fn is_expected(&self) -> bool {
        match self {
            AppError::Api(e) => match e {
                ApiError::Network { .. } | ApiError::RateLimited | ApiError::NotFound => true,
                // 5xx are the server's problem, but a 4xx we did not foresee is ours.
                ApiError::Status(code) => *code >= 500,
                ApiError::Malformed(_) => false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_errors() {
        assert!(AppError::from(ApiError::Network {
            kind: NetworkFailure::Other,
            detail: "x".into()
        })
        .is_expected());
        assert!(AppError::from(ApiError::RateLimited).is_expected());
        assert!(AppError::from(ApiError::NotFound).is_expected());
        assert!(AppError::from(ApiError::Status(503)).is_expected());
        assert!(!AppError::from(ApiError::Status(400)).is_expected());
        assert!(!AppError::from(ApiError::Malformed("x".into())).is_expected());
    }
}
