//! Ports to things outside this module (ADR-0012). Each is a trait; wiring supplies the
//! real adapter, tests a fake.

mod tag_directory;

pub use tag_directory::TagDirectory;
