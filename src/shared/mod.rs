//! Mechanism shared by modules, no product rules. Something lands here only when a second
//! module needs it, or when it is pure mechanism every module will use (envelope, clock).

pub mod clock;
pub mod envelope;

#[cfg(test)]
mod tests;
