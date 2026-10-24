//! Pilot: checked execution and the development session.
//!
//! A tree-walking evaluator over the checked AST and sema tables. Each task
//! runs on its own OS thread and the world (heap arena, scheduler state,
//! trace) is passed between the scheduler and the running task as a baton,
//! so exactly one thread executes at a time and every run is deterministic.
//! `await` is a baton exchange; nothing moves between session operations.
//! @ref LLP 0007#architecture — execution model
//! @ref LLP 0001.003#3-pilot — Pilot is the reference semantics

pub mod fault;
pub mod heap;
mod inspect;
mod instance_message;
mod instances;
pub mod list;
pub mod numbers;
mod observation;
mod outcomes;
pub mod place;
pub mod sched;
pub mod session;
pub mod trace;
pub mod value;
pub mod world;
pub use sched::Scheduler;
pub use world::World;

mod builtins;
pub mod eval;
mod runner;

pub use runner::{
    RunReport, TestReport, run_main, run_main_with_args, run_main_with_ghost,
    run_main_with_os_args, run_tests, run_tests_with_ghost,
};
