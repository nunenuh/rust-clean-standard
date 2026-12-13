//! Liveness check for the load balancer. Flat: one file, no layers.

mod apiv1;

pub use apiv1::routes;

#[cfg(test)]
mod tests;
