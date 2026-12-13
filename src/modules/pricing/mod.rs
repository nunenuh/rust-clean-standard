//! Pricing: a SMALL module with no database. Only the layers it needs: `apiv1.rs`,
//! `usecase.rs`, `services.rs`, `domain.rs`. No `repositories.rs`, because nothing is stored.
//!
//! `POST /v1/pricing/quote`.

mod apiv1;
mod domain;
mod services;
mod usecase;

pub use apiv1::routes;
pub use usecase::PricingUseCase;

#[cfg(test)]
mod tests;
