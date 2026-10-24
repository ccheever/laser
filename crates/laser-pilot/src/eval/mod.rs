mod access;
mod buffers;
mod call;
mod capture;
mod contracts;
mod derive;
mod expr;
mod facts;
mod generated;
mod layout;
mod pattern;
mod places;
pub mod program;
mod runtime;
mod schema;
mod schema_data;
mod specification;
mod stmt;

use crate::{
    fault::{RuntimeResult, Trap},
    heap::Payload,
    place::{Environment, Frame, FrameLayout, Place},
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
    pub(crate) depth: usize,
    captures: Vec<contracts::PredicateCapture>,
    measures: Vec<(laser_sema::DefId, i128)>,
    free_frames: Vec<Frame>,
    view_bindings: Vec<BTreeMap<laser_sema::DefId, Place>>,
    temporary_views: Vec<BTreeMap<laser_core::NodeId, Value>>,
    schema_types: Vec<laser_sema::Ty>,
    type_args: std::collections::HashMap<laser_sema::DefId, laser_sema::Ty>,
}
impl<'a> Evaluator<'a> {
    pub fn new(program: Arc<Program>, cx: &'a mut TaskContext) -> Self {
        program.configure_world(cx.world_mut());
        Self::with_env(program, cx, vec![Frame::default()])
    }
    pub fn with_env(program: Arc<Program>, cx: &'a mut TaskContext, env: Environment) -> Self {
        let task = cx.task;
        cx.world_mut()
            .schedule
            .tasks
            .get_mut(&task)
            .unwrap()
            .frames
            .push(env);
        Self {
            program,
            cx,
            depth: 0,
            captures: vec![],
            measures: vec![],
            free_frames: vec![],
            view_bindings: vec![],
            temporary_views: vec![],
            schema_types: vec![],
            type_args: std::collections::HashMap::new(),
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
    // @ref LLP 0007#summary — the world owns lexical and call frames even before suspension
    fn task(&self) -> &crate::sched::TaskRecord {
        &self.cx.world().schedule.tasks[&self.cx.task]
    }
    fn task_mut(&mut self) -> &mut crate::sched::TaskRecord {
        let task = self.cx.task;
        self.cx.world_mut().schedule.tasks.get_mut(&task).unwrap()
    }
    fn frame(&mut self, layout: Arc<FrameLayout>) -> Frame {
        if let Some(index) = self
            .free_frames
            .iter()
            .position(|f| f.layout.as_ref().is_some_and(|l| Arc::ptr_eq(l, &layout)))
        {
            self.free_frames.swap_remove(index)
        } else {
            Frame::new(layout)
        }
    }
    fn push_frame(&mut self) {
        self.task_mut()
            .frames
            .last_mut()
            .unwrap()
            .push(Frame::default());
    }
    fn push_layout(&mut self, node: laser_core::NodeId) {
        let frame = match self.program.layouts.frames.get(&node).cloned() {
            Some(layout) => self.frame(layout),
            None => Frame::default(),
        };
        self.task_mut().frames.last_mut().unwrap().push(frame);
    }
    fn recycle(&mut self, mut frame: Frame) {
        if frame.layout.is_some() {
            frame.clear();
            self.free_frames.push(frame);
        }
    }
    fn pop_frame(&mut self) {
        if self.cx.world.is_some() {
            if let Some(frame) = self.task_mut().frames.last_mut().unwrap().pop() {
                self.recycle(frame);
            }
        }
    }
    fn enter_env(&mut self, env: Environment) {
        self.task_mut().frames.push(env);
    }
    fn exit_env(&mut self) {
        if self.cx.world.is_some() {
            if let Some(env) = self.task_mut().frames.pop() {
                for frame in env {
                    self.recycle(frame);
                }
            }
        }
    }
    fn hold_place(&mut self, place: Place) {
        self.task_mut().place_operands.push(place);
    }
    fn take_place(&mut self) -> Option<Place> {
        if self.cx.world.is_some() {
            self.task_mut().place_operands.pop()
        } else {
            None
        }
    }
    fn operand(&self, index: usize) -> &Value {
        &self.task().operands[index]
    }
    fn take_operands(&mut self, index: usize) -> Vec<Value> {
        if self.cx.world.is_some() {
            self.task_mut().operands.split_off(index)
        } else {
            vec![]
        }
    }
    fn temp_len(&self) -> usize {
        self.task().operands.len()
    }
    fn temp_push(&mut self, value: Value) {
        self.task_mut().operands.push(value);
    }
    fn temp_pop(&mut self) -> Option<Value> {
        if self.cx.world.is_some() {
            self.task_mut().operands.pop()
        } else {
            None
        }
    }
    fn temp_truncate(&mut self, len: usize) {
        if self.cx.world.is_some() {
            self.task_mut().operands.truncate(len);
        }
    }
    pub(crate) fn roots(&self) -> Vec<HeapRef> {
        vec![]
    }
    fn lookup_ref(&self, name: &str) -> Option<&Place> {
        self.task()
            .frames
            .last()?
            .iter()
            .rev()
            .find_map(|f| f.get(name))
    }
    pub(crate) fn lookup(&self, name: &str) -> Option<Place> {
        self.lookup_ref(name).cloned()
    }
    pub(crate) fn bind(&mut self, name: String, value: Value) {
        let place = self.cx.world_mut().heap.cell(value);
        self.task_mut()
            .frames
            .last_mut()
            .unwrap()
            .last_mut()
            .unwrap()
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
            Value::List(xs) => format!(
                "[{}]",
                xs.iter()
                    .map(|v| self.display(v))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Value::Set(xs) | Value::HashSet(xs) => format!(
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
