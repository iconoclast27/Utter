//! utter — library root.
//!
//! The binary (`src/main.rs`) re-uses these modules so the pure logic is
//! importable by the golden test suite in `tests/`. Everything here is std
//! only: no external crates, so `cargo build` needs no network.

pub mod config;
pub mod legs;
pub mod mode;
pub mod core;
pub mod seam;
