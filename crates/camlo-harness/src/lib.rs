//! Deterministic task execution: task state, budgets and recovery.
//!
//! This crate reaches every other component through the interfaces in
//! `camlo-core`. It must not depend on an adapter or a frontend;
//! `tests/dependency_boundary.rs` enforces this rule.
