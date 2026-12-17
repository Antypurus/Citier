//! Raw database layer: one module per table, each a 1:1 mirror of its rows plus the queries
//! that load them. No game logic lives here.

pub mod encounter;
pub mod encounter_section;
pub mod instance;
pub mod spell;
