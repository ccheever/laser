//! Pilot: checked execution and the development session.
//!
//! A tree-walking evaluator over the checked AST and sema tables. Each task
//! runs on its own OS thread and the world (heap arena, scheduler state,
//! trace) is passed between the scheduler and the running task as a baton,
//! so exactly one thread executes at a time and every run is deterministic.
//! `await` is a baton exchange; nothing moves between session operations.
//! @ref LLP 0007#architecture — execution model
//! @ref LLP 0001.003#3-pilot — Pilot is the reference semantics

use laser_core::diag::Diagnostics;
use laser_core::Json;
use laser_sema::Tables;
use laser_syntax::ast::File;

/// Outcome of running `main` or one test.
#[derive(Clone, Debug)]
pub struct RunReport {
    /// Trace records in program order. @ref LLP 0001.003#32-the-trace
    pub trace: Vec<Json>,
    /// Exit status: `ok`, `error` (main returned `Err`), `trap`, `incomplete`.
    pub status: String,
    pub stdout: String,
}

pub fn run_main(files: &[File], tables: &Tables, diags: &mut Diagnostics) -> RunReport {
    let _ = (files, tables, diags);
    todo!("lane 3: pilot")
}
