//! The HTTP edge every module shares (ADR-0013): one response envelope, extractors whose
//! rejections use it, error-to-response mapping, bearer-token auth and the middleware stack.

pub mod auth;
pub mod envelope;
pub mod error;
pub mod extract;
pub mod stack;
