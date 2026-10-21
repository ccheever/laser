mod call;
mod capture;
mod derive;
mod expr;
mod pattern;
mod places;
pub mod program;
mod stmt;

use crate::{
    fault::{RuntimeResult, Trap},
    heap::Payload,
    place::{Environment, Place},
    sched::TaskContext,
    value::*,
};
use laser_syntax::ast::{Block, Expr};
use program::Program;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Debug)]
pub(crate) enum Flow {
    Trap(Trap),
    Return(Value),
    Break(Option<String>, Value),
    Continue(Option<String>),
}
impl From<Trap> for Flow {
    fn from(t: Trap) -> Self {
        Self::Trap(t)
    }
}
pub(crate) type EvalResult = Result<Value, Flow>;

pub struct Evaluator<'a> {
    pub program: Arc<Program>,
    pub cx: &'a mut TaskContext,
    pub env: Environment,
    pub(crate) active_envs: Vec<Environment>,
    pub(crate) temporaries: Vec<Value>,
    pub(crate) depth: usize,
}
impl<'a> Evaluator<'a> {
    pub fn new(program: Arc<Program>, cx: &'a mut TaskContext) -> Self {
        program.configure_world(cx.world_mut());
        Self {
            program,
            cx,
            env: vec![BTreeMap::new()],
            active_envs: vec![],
            temporaries: vec![],
            depth: 0,
        }
    }
    pub fn with_env(program: Arc<Program>, cx: &'a mut TaskContext, env: Environment) -> Self {
        Self {
            program,
            cx,
            env,
            active_envs: vec![],
            temporaries: vec![],
            depth: 0,
        }
    }
    pub fn run_block(&mut self, block: &Block) -> RuntimeResult<Value> {
        self.enter()?;
        let result = finish(self.block(block));
        self.finish_entry(result)
    }
    pub fn run_future(&mut self, value: Value) -> RuntimeResult<Value> {
        self.enter()?;
        let result = finish(self.await_value(value));
        self.finish_entry(result)
    }
    pub fn run_expr(&mut self, expr: &Expr) -> RuntimeResult<Value> {
        self.enter()?;
        let result = finish(self.expr(expr));
        self.finish_entry(result)
    }
    pub fn run_function(
        &mut self,
        def: laser_sema::DefId,
        args: Vec<Value>,
    ) -> RuntimeResult<Value> {
        self.enter()?;
        let result = finish(self.call_function_values(def, args));
        self.finish_entry(result)
    }
    fn enter(&mut self) -> RuntimeResult<()> {
        let task = self.cx.task;
        self.cx.world_mut().enter(task)
    }
    fn finish_entry(&mut self, result: RuntimeResult<Value>) -> RuntimeResult<Value> {
        if let Err(trap) = &result {
            if trap.code != "E_HOLE_REACHED" {
                if let Some(world) = self.cx.world.as_mut() {
                    world.trap(self.cx.task, trap);
                }
            }
        }
        result
    }
    pub(crate) fn roots(&self) -> Vec<HeapRef> {
        let mut roots: Vec<_> = self
            .env
            .iter()
            .chain(self.active_envs.iter().flatten())
            .flat_map(|f| f.values().map(|p| p.root))
            .collect();
        for value in &self.temporaries {
            value.references(&mut roots);
        }
        roots
    }
    pub(crate) fn lookup(&self, name: &str) -> Option<Place> {
        self.env.iter().rev().find_map(|f| f.get(name).cloned())
    }
    pub(crate) fn bind(&mut self, name: String, value: Value) {
        let place = self.cx.world_mut().heap.cell(value);
        self.env
            .last_mut()
            .expect("lexical frame")
            .insert(name, place);
    }
    pub(crate) fn future(&mut self, kind: crate::heap::FutureKind) -> Value {
        Value::Future(self.cx.world_mut().heap.alloc(Payload::Future(Some(kind))))
    }
    pub(crate) fn display(&self, value: &Value) -> String {
        match value {
            Value::Frozen(r) => self
                .cx
                .world()
                .heap
                .read(&Place::root(*r))
                .map(|v| self.display(&v))
                .unwrap_or_else(|_| "<unavailable>".into()),
            Value::Record { def, fields } => {
                let name = self
                    .program
                    .records
                    .get(def)
                    .map(|r| r.name.as_str())
                    .unwrap_or("");
                format!(
                    "{name} {{ {} }}",
                    fields
                        .iter()
                        .map(|(n, v)| format!("{n}: {}", self.display(v)))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            Value::Enum {
                def,
                variant,
                payload,
            } => {
                let name = self.program.variant_name(*def, *variant);
                if payload.is_empty() {
                    name
                } else {
                    format!(
                        "{name}({})",
                        payload
                            .iter()
                            .map(|v| self.display(v))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                }
            }
            Value::Tuple(xs) => format!(
                "({})",
                xs.iter()
                    .map(|v| self.display(v))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Value::List(xs) | Value::Set(xs) => format!(
                "[{}]",
                xs.iter()
                    .map(|v| self.display(v))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            _ => value.display(),
        }
    }
}
fn finish(result: EvalResult) -> RuntimeResult<Value> {
    match result {
        Ok(v) | Err(Flow::Return(v)) => Ok(v),
        Err(Flow::Trap(t)) => Err(t),
        Err(_) => Err(Trap::unsupported("loop control outside a loop")),
    }
}
