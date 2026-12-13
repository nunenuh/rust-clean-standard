//! Who is calling (ADR-0013). Every module route sits behind `require_token`, which turns
//! `Authorization: Bearer <token>` into a `Principal` request extension. Handlers that need
//! the caller take `Principal` as an extractor and pass plain data (`subject`) inward;
//! authorisation rules ("may this subject do X") belong in the module's use case.
//!
//! Static tokens from `API_TOKENS` are the template's mechanism; swap `ApiTokens` for JWT
//! or session validation without touching modules.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use axum::extract::{FromRequestParts, Request, State};
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::Response;

use super::envelope::failure;

/// The authenticated caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Principal {
    pub subject: String,
}

/// token → subject. `Debug` shows only the count.
#[derive(Clone)]
pub struct ApiTokens(Arc<HashMap<String, String>>);

impl fmt::Debug for ApiTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ApiTokens({} tokens)", self.0.len())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("API_TOKENS must be comma-separated subject:token pairs, tokens at least 16 characters")]
pub struct BadTokens;

impl ApiTokens {
    /// `"alice:token1,bob:token2"`.
    pub fn parse(raw: &str) -> Result<Self, BadTokens> {
        let mut map = HashMap::new();
        for pair in raw.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let (subject, token) = pair.split_once(':').ok_or(BadTokens)?;
            let (subject, token) = (subject.trim(), token.trim());
            if subject.is_empty() || token.len() < 16 {
                return Err(BadTokens);
            }
            map.insert(token.to_string(), subject.to_string());
        }
        if map.is_empty() {
            return Err(BadTokens);
        }
        Ok(Self(Arc::new(map)))
    }

    fn subject(&self, token: &str) -> Option<&str> {
        self.0.get(token).map(String::as_str)
    }
}

/// Middleware: 401 in the envelope unless the bearer token is known.
pub async fn require_token(
    State(tokens): State<ApiTokens>,
    mut req: Request,
    next: Next,
) -> Response {
    let subject = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .and_then(|token| tokens.subject(token.trim()))
        .map(str::to_string);
    match subject {
        Some(subject) => {
            req.extensions_mut().insert(Principal { subject });
            next.run(req).await
        }
        None => failure(StatusCode::UNAUTHORIZED, "unauthorized"),
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Principal {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Principal>()
            .cloned()
            .ok_or_else(|| failure(StatusCode::UNAUTHORIZED, "unauthorized"))
    }
}
