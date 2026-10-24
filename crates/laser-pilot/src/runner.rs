use crate::{
    eval::{Evaluator, program::Program},
    fault::{RuntimeResult, Trap},
    sched::Scheduler,
    value::Value,
    world::World,
};
use laser_core::{FileId, Json, Span, diag::Diagnostics};
use laser_sema::Tables;
use laser_syntax::ast::File;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct RunReport {
    pub trace: Vec<Json>,
    pub status: String,
    pub stdout: String,
    pub returned_error: Option<Json>,
}

#[derive(Clone, Debug)]
pub struct TestReport {
    pub name: String,
    pub def: Option<laser_sema::DefId>,
    pub status: String,
    pub message: Option<String>,
    pub span: Option<Span>,
    pub assertion_values: Option<Vec<Json>>,
    pub trace: Vec<Json>,
}

pub fn run_main(files: &[File], tables: &Tables, diags: &mut Diagnostics) -> RunReport {
    run_main_with_ghost(files, tables, diags, false)
}
pub fn run_main_with_ghost(
    files: &[File],
    tables: &Tables,
    diags: &mut Diagnostics,
    ghost: bool,
) -> RunReport {
    if diags.has_errors() {
        return RunReport {
            trace: vec![],
            status: "error".into(),
            stdout: String::new(),
            returned_error: None,
        };
    }
    let program = Arc::new(Program::new(files, tables));
    let Some(main) = tables.main.or_else(|| program.names.get("main").copied()) else {
        let span = files
            .first()
            .map(|f| f.span)
            .unwrap_or(Span::new(FileId(0), 0, 0));
        diags.error("E_UNRESOLVED_NAME", span, "package has no main function");
        return RunReport {
            trace: vec![],
            status: "error".into(),
            stdout: String::new(),
            returned_error: None,
        };
    };
    let mut world = World::new("program", false);
    world.ghost_enabled = ghost;
    program.configure_world(&mut world);
    let caps = world.fresh_caps(true);
    let params = program
        .functions
        .get(&main)
        .map(|f| f.decl.params.len())
        .unwrap_or(0);
    let mut scheduler = Scheduler::new(world);
    let root = scheduler.spawn_root(Box::new(move |cx| {
        if ghost {
            for (_, block, def) in &program.tests {
                if program.tables.properties.contains(def) {
                    program.check_entry(*def)?;
                    Evaluator::new(program.clone(), cx).run_block(block)?;
                }
            }
        }
        let mut evaluator = Evaluator::new(program, cx);
        let result = evaluator.run_function(main, if params == 0 { vec![] } else { vec![caps] })?;
        if matches!(result, Value::Future(_)) {
            evaluator.run_future(result)
        } else {
            Ok(result)
        }
    }));
    let result = run(&mut scheduler, root);
    let task = 0;
    let mut returned_error = None;
    let mut status = match result {
        Ok(value) => {
            let snapshot = scheduler.world().snapshot(&value, 0);
            if value.is_err() {
                returned_error = Some(snapshot.clone());
            }
            scheduler
                .world_mut()
                .trace
                .emit(task, "value", [("value", snapshot)]);
            if value.is_err() { "error" } else { "ok" }
        }
        Err(trap) => {
            diags.error(trap.code, trap.span, &trap.message);
            if trap.code == "E_HOLE_REACHED" {
                "incomplete"
            } else {
                "trap"
            }
        }
    };
    if retention_failure(&mut scheduler).is_some() {
        status = "failed";
    }
    let world = scheduler.into_world();
    RunReport {
        trace: world.trace.records,
        status: status.into(),
        stdout: world.stdout,
        returned_error,
    }
}

pub fn run_tests(files: &[File], tables: &Tables, filter: Option<&str>) -> Vec<TestReport> {
    run_tests_with_ghost(files, tables, filter, false)
}
pub fn run_tests_with_ghost(
    files: &[File],
    tables: &Tables,
    filter: Option<&str>,
    ghost: bool,
) -> Vec<TestReport> {
    let program = Arc::new(Program::new(files, tables));
    let mut reports = vec![];
    for (name, block, def) in &program.tests {
        if tables.properties.contains(def) && !ghost {
            continue;
        }
        if filter.is_some_and(|f| !name.contains(f)) {
            continue;
        }
        let block = block.clone();
        let def = *def;
        let p = program.clone();
        let mut world = World::new(format!("test:{name}"), true);
        world.ghost_enabled = ghost;
        let mut scheduler = Scheduler::new(world);
        let root = scheduler.spawn_root(Box::new(move |cx| {
            p.check_entry(def)?;
            Evaluator::new(p, cx).run_block(&block)
        }));
        let result = run(&mut scheduler, root);
        let assertion_values = result
            .as_ref()
            .err()
            .and_then(|t| t.assertion_values.clone());
        let (mut status, mut message, span) = match result {
            Ok(value) if value.is_err() => (
                "failed",
                Some(format!("test returned {}", value.display())),
                None,
            ),
            Ok(_) => ("passed", None, None),
            Err(trap) => (
                match trap.code {
                    "E_ASSERT_FAILED" => "failed",
                    "E_HOLE_REACHED" => "incomplete",
                    _ => "trap",
                },
                Some(format!("{}: {}", trap.code, trap.message)),
                Some(trap.span),
            ),
        };
        if let Some(failure) = retention_failure(&mut scheduler) {
            status = "failed";
            message = Some(match message {
                Some(m) => format!("{m}; {failure}"),
                None => failure,
            });
        }
        reports.push(TestReport {
            name: name.clone(),
            def: Some(def),
            status: status.into(),
            message,
            span,
            assertion_values,
            trace: scheduler.into_world().trace.records,
        });
    }
    reports
}

fn run(scheduler: &mut Scheduler, root: RuntimeResult<u64>) -> RuntimeResult<Value> {
    let root = root?;
    scheduler.run_until_idle()?;
    if let Some(trap) = &scheduler.world().failure {
        return Err(trap.clone());
    }
    if !scheduler.world().valid || scheduler.result(root).is_none() {
        if let Some(trap) = scheduler
            .world()
            .schedule
            .tasks
            .values()
            .find_map(|t| match &t.state {
                crate::sched::TaskState::Done(Err(trap)) => Some(trap.clone()),
                _ => None,
            })
        {
            return Err(trap);
        }
    }
    if let Some(result) = scheduler.result(root).cloned() {
        if scheduler
            .world()
            .schedule
            .tasks
            .values()
            .all(|t| matches!(t.state, crate::sched::TaskState::Done(_)))
        {
            if let Err(trap) = scheduler.world().check_obligations() {
                scheduler.world_mut().trap(root, &trap);
                return Err(trap);
            }
            let resource = scheduler.world().schedule.tasks[&root].resource;
            scheduler.world_mut().mark_closed(root, resource)?;
            return result;
        }
    }
    let trap = Trap::new(
        "E_ASYNC_STALLED",
        "all tasks parked; a fake completion or clock advance is required",
    );
    scheduler.world_mut().trap(root, &trap);
    Err(trap)
}

fn retention_failure(scheduler: &mut Scheduler) -> Option<String> {
    let drained = scheduler
        .world()
        .schedule
        .tasks
        .values()
        .all(|t| matches!(t.state, crate::sched::TaskState::Done(_)));
    let census = scheduler
        .world_mut()
        .trace_census(0, if drained { "after-drain" } else { "stopped" });
    let _ = census;
    None
}

#[cfg(test)]
#[path = "eval/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "eval/review_tests.rs"]
mod review_tests;

#[cfg(test)]
#[path = "eval/lifecycle_tests.rs"]
mod lifecycle_tests;

#[cfg(test)]
#[path = "eval/checked_tests.rs"]
mod checked_tests;

#[cfg(test)]
#[path = "eval/pass2_tests.rs"]
mod pass2_tests;

#[cfg(test)]
#[path = "eval/amendment_tests.rs"]
mod amendment_tests;

#[cfg(test)]
#[path = "eval/wire_tests.rs"]
mod wire_tests;

#[cfg(test)]
#[path = "eval/schema_tests.rs"]
mod schema_tests;

#[cfg(test)]
#[path = "eval/composition_tests.rs"]
mod composition_tests;

#[cfg(test)]
#[path = "eval/lending_tests.rs"]
mod lending_tests;
