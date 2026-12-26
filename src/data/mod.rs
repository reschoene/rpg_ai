pub use serde::{Deserialize, Serialize};

pub mod map;
pub mod tiles;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "map_parse_tests.rs"]
mod map_parse_tests;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[allow(clippy::expect_used)]
#[path = "map_parse_index_tests.rs"]
mod map_parse_index_tests;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "map_portals_tests.rs"]
mod map_portals_tests;
