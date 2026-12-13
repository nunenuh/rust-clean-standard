//! SeaORM entities: `entity/<owning module>/<table>.rs`. A module's repositories may use
//! only their own folder (ADR-0011): tables are owned, never shared.

pub mod counters;
pub mod notes;
pub mod tags;
