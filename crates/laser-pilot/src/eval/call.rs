use super::{EvalResult, Evaluator, Flow, program::Function};
use crate::{
    builtins,
    fault::Trap,
    heap::{FutureKind, Payload},
    place::{Place, ReservationKind},
    value::*,
};
use laser_core::NodeId;
use laser_sema::{DefId, tables::ItemState};
use laser_syntax::ast::*;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone)]
struct Argument {
    value: Value,
    place: Option<Place>,
}

impl Evaluator<'_> {
    pub(crate) fn call_expr(&mut self, callee: &Expr, args: &[Expr]) -> EvalResult {
        let value = self.expr(callee)?;
        match value {
            Value::Function { name, def } => self.named_call(&name, def, None, args, None),
            Value::Closure(r) => {
                let temp_mark = self.temporaries.len();
                let guard_mark = self.cx.world().reservations.len();
                self.temporaries.push(Value::Closure(r));
                let result = (|| {
                    let mut prepared = vec![];
                    for expr in args {
                        let place = if self.is_place(expr) {
                            Some(self.place(expr)?)
                        } else {
                            None
                        };
                        let value = if let Some(place) = &place {
                            self.cx.world().read(place)?
                        } else {
                            self.expr(expr)?
                        };
                        let argument =
                            self.prepare(Argument { value, place }, ParamMode::Default)?;
                        self.temporaries.push(argument.value.clone());
                        prepared.push(argument);
                    }
                    self.call_closure(r, prepared)
                })();
                self.temporaries.truncate(temp_mark);
                if let Some(world) = self.cx.world.as_mut() {
                    world.reservations.truncate(guard_mark);
                }
                result
            }
            _ => Err(Trap::type_error("callable value").into()),
        }
    }
    pub(crate) fn method(
        &mut self,
        node: NodeId,
        receiver: &Expr,
        method: &str,
        args: &[Expr],
    ) -> EvalResult {
        let place = if self.is_place(receiver) {
            Some(self.place(receiver)?)
        } else {
            None
        };
        let value = if let Some(place) = &place {
            self.cx.world().read(place)?
        } else {
            self.expr(receiver)?
        };
        let resolution = self.program.tables.methods.get(&node).cloned();
        let def = resolution.as_ref().map(|r| r.fn_def);
        if let Value::Function { name, .. } = &value {
            let name = format!("{name}.{method}");
            return self.named_call(
                &name,
                def.or_else(|| self.program.names.get(&name).copied()),
                None,
                args,
                None,
            );
        }
        if let Value::Handle(r) = value {
            if method != "is_open" && !self.cx.world().is_open(r) {
                let task = self.cx.task;
                return Ok(self.cx.world_mut().closed_result(task, r));
            }
        }
        if method == "close" && matches!(value, Value::Resource(_) | Value::Task(_)) {
            if let Some(place) = &place {
                if place.readonly {
                    return Err(Trap::new(
                        "E_ACCESS_CONFLICT",
                        "cannot close through a read-only resource view",
                    )
                    .into());
                }
                self.cx.world().check_write(place, true)?;
            }
            let result = self.close_value(value);
            if result.is_ok() {
                if let Some(place) = place {
                    let _ = self.cx.world_mut().heap.take(&place)?;
                }
            }
            return result;
        }
        let name = if let Some(def) = def {
            self.program
                .builtin(def)
                .map(str::to_owned)
                .or_else(|| self.program.def_name(def).map(str::to_owned))
        } else {
            None
        }
        .unwrap_or_else(|| self.method_name(&value, method));
        let def = def.or_else(|| self.program.names.get(&name).copied());
        self.named_call(
            &name,
            def,
            Some(Argument { value, place }),
            args,
            resolution.and_then(|r| r.self_mode),
        )
    }
    fn named_call(
        &mut self,
        name: &str,
        def: Option<DefId>,
        receiver: Option<Argument>,
        args: &[Expr],
        receiver_mode: Option<ParamMode>,
    ) -> EvalResult {
        if receiver.is_none()
            && name.ends_with(".default")
            && def.is_none_or(|d| !self.program.functions.contains_key(&d))
        {
            return self.default_named(name.trim_end_matches(".default"), 0);
        }
        let builtin = def
            .and_then(|d| self.program.builtin(d))
            .map(str::to_owned)
            .unwrap_or_else(|| canonical(name));
        let function = def.and_then(|d| self.program.functions.get(&d)).cloned();
        let mut modes = Vec::new();
        if let Some(f) = &function {
            if receiver.is_some() {
                modes.push(
                    f.decl
                        .self_param
                        .as_ref()
                        .map(|s| s.mode)
                        .unwrap_or(ParamMode::Default),
                );
            }
            modes.extend(f.decl.params.iter().map(|p| p.mode));
        } else {
            if receiver.is_some() {
                modes.push(if builtins::mutates(&builtin) {
                    ParamMode::Inout
                } else if matches!(
                    builtin.as_str(),
                    "task.join"
                        | "task.close"
                        | "scope.close"
                        | "option.unwrap"
                        | "option.unwrap_or"
                        | "option.ok_or"
                        | "result.unwrap"
                ) {
                    ParamMode::Own
                } else {
                    ParamMode::Default
                });
            }
            modes.extend((0..args.len()).map(|_| ParamMode::Default));
        }
        if let Some(sig) = def.and_then(|d| self.program.tables.fn_sigs.get(&d)) {
            modes.clear();
            if receiver.is_some() {
                modes.push(sig.self_mode.unwrap_or(ParamMode::Default));
            }
            modes.extend(sig.params.iter().map(|(_, mode, _)| *mode));
        }
        if function.is_none()
            && def
                .and_then(|d| self.program.tables.fn_sigs.get(&d))
                .is_none()
        {
            for index in builtin_owned_args(&builtin) {
                if let Some(mode) = modes.get_mut(*index) {
                    *mode = ParamMode::Own;
                }
            }
        }
        if receiver.is_some() {
            if let Some(mode) = receiver_mode {
                if let Some(first) = modes.first_mut() {
                    *first = mode;
                }
            }
        }
        let guard_mark = self.cx.world().reservations.len();
        let temp_mark = self.temporaries.len();
        let result = (|| {
            let mut prepared = Vec::new();
            if let Some(receiver) = receiver {
                let mode = modes.first().copied().unwrap_or(ParamMode::Default);
                let receiver = self.prepare(receiver, mode)?;
                self.temporaries.push(receiver.value.clone());
                prepared.push(receiver);
            }
            for expr in args {
                let mode = modes
                    .get(prepared.len())
                    .copied()
                    .unwrap_or(ParamMode::Default);
                let place = if self.is_place(expr) {
                    Some(self.place(expr)?)
                } else {
                    None
                };
                let value = if let Some(place) = &place {
                    self.cx.world().read(place)?
                } else {
                    self.expr(expr)?
                };
                let mode = if self.program.tables.moves.contains(&expr.id) {
                    ParamMode::Own
                } else {
                    mode
                };
                let arg = self.prepare(Argument { value, place }, mode)?;
                self.temporaries.push(arg.value.clone());
                prepared.push(arg);
            }
            if let (Some(def), Some(function)) = (def, function) {
                if function.intrinsic.is_none() && self.program.builtin(def).is_none() {
                    return self.invoke_function(def, function, prepared);
                }
            }
            let values = prepared.iter().map(|a| a.value.clone()).collect::<Vec<_>>();
            if let Some(value) = def
                .and_then(|d| self.program.constructor_def(d, values.clone()))
                .or_else(|| self.program.constructor(name, values.clone()))
            {
                return Ok(value);
            }
            if builtin == "promote" {
                let from = args
                    .first()
                    .and_then(|arg| match self.program.tables.ty(arg.id) {
                        Some(laser_sema::Ty::Region { region, .. }) => self
                            .program
                            .def_name(*region)
                            .and_then(|n| self.lookup(n))
                            .and_then(|p| self.cx.world().read(&p).ok())
                            .and_then(|v| {
                                if let Value::Region(r) = v {
                                    Some(r)
                                } else {
                                    None
                                }
                            }),
                        _ => None,
                    });
                let task = self.cx.task;
                return Ok(builtins::promote(
                    self.cx.world_mut(),
                    task,
                    builtins::arg(&values, 0)?.clone(),
                    from,
                ));
            }
            let mut values = values;
            let value = self.intrinsic(&builtin, &mut values)?;
            if builtins::mutates(&builtin) {
                let place = prepared
                    .first()
                    .and_then(|a| a.place.as_ref())
                    .ok_or_else(|| Trap::type_error("mutable receiver place"))?;
                self.cx.world_mut().write(place, values.remove(0), true)?;
            }
            Ok(value)
        })();
        self.temporaries.truncate(temp_mark);
        if let Some(world) = self.cx.world.as_mut() {
            world.reservations.truncate(guard_mark);
        }
        result
    }
    fn prepare(&mut self, mut arg: Argument, mode: ParamMode) -> Result<Argument, Flow> {
        if let Some(place) = &arg.place {
            match mode {
                ParamMode::Inout => {
                    if place.readonly {
                        return Err(
                            Trap::new("E_ACCESS_CONFLICT", "inout argument is read-only").into(),
                        );
                    }
                    self.cx.world().check_write(place, true)?;
                    let id = self
                        .cx
                        .world_mut()
                        .reserve(place, ReservationKind::Exclusive)
                        .unwrap();
                    arg.place.as_mut().unwrap().loans.push(id);
                }
                ParamMode::Own => {
                    self.cx.world().check_write(place, true)?;
                    let value = self.cx.world_mut().heap.take(place)?;
                    return Ok(Argument { value, place: None });
                }
                ParamMode::Default if !arg.value.copyable() => {
                    self.cx.world_mut().reserve(place, ReservationKind::Read);
                }
                _ => {}
            }
        } else if mode == ParamMode::Inout {
            return Err(Trap::type_error("inout place").into());
        }
        Ok(arg)
    }
    pub(crate) fn call_function_values(&mut self, def: DefId, values: Vec<Value>) -> EvalResult {
        let function = self
            .program
            .functions
            .get(&def)
            .cloned()
            .ok_or_else(|| Trap::new("E_UNRESOLVED_NAME", "function body unavailable"))?;
        self.invoke_function(
            def,
            function,
            values
                .into_iter()
                .map(|value| Argument { value, place: None })
                .collect(),
        )
    }
    fn invoke_function(
        &mut self,
        def: DefId,
        function: Function,
        args: Vec<Argument>,
    ) -> EvalResult {
        self.program.check_entry(def)?;
        if self.depth >= self.cx.world().call_limit {
            return Err(Trap::new("E_STACK_OVERFLOW", "Pilot call depth limit reached").into());
        }
        if self.program.state(def) == Some(ItemState::Invalid) {
            return Err(Trap::unsupported("invalid function").into());
        }
        let mut params: Vec<_> = function
            .decl
            .self_param
            .iter()
            .map(|s| ("self".to_owned(), s.mode))
            .chain(
                function
                    .decl
                    .params
                    .iter()
                    .map(|p| (p.name.name.clone(), p.mode)),
            )
            .collect();
        if let Some(sig) = self.program.tables.fn_sigs.get(&def) {
            let modes: Vec<_> = sig
                .self_mode
                .into_iter()
                .chain(sig.params.iter().map(|(_, m, _)| *m))
                .collect();
            if modes.len() == params.len() {
                for ((_, mode), checked) in params.iter_mut().zip(modes) {
                    *mode = checked;
                }
            }
        }
        if params.len() != args.len() {
            return Err(Trap::type_error("function argument count").into());
        }
        let mut frame = BTreeMap::new();
        for ((name, mode), arg) in params.into_iter().zip(args) {
            let mut place = if mode == ParamMode::Inout
                || (mode == ParamMode::Default && !arg.value.copyable())
            {
                arg.place
                    .unwrap_or_else(|| self.cx.world_mut().heap.cell(arg.value))
            } else {
                self.cx.world_mut().heap.cell(arg.value)
            };
            if mode == ParamMode::Default {
                place.readonly = true;
            }
            frame.insert(name, place);
        }
        let uses = self
            .program
            .tables
            .fn_sigs
            .get(&def)
            .map(|s| s.uses.clone())
            .unwrap_or_else(|| function.decl.uses.iter().map(|i| i.name.clone()).collect());
        for provided in uses {
            let place = self.lookup(&provided).ok_or_else(|| {
                Trap::new(
                    "E_CAPABILITY_NOT_PROVIDED",
                    format!("capability {provided} not provided"),
                )
            })?;
            let value = self.cx.world().read(&place)?;
            frame.insert(provided, self.cx.world_mut().heap.cell(value));
        }
        if let Some(owner) = &function.owner {
            let value = Value::Function {
                name: owner.clone(),
                def: self.program.names.get(owner).copied(),
            };
            frame.insert("Self".into(), self.cx.world_mut().heap.cell(value));
        }
        if function.decl.is_async {
            return match function.decl.body {
                FnBody::Block(block) => Ok(self.future(FutureKind::Body {
                    block: Arc::new(block),
                    env: vec![frame],
                })),
                FnBody::Todo(span) => Ok(self.future(FutureKind::Hole(span))),
                FnBody::None => Err(Trap::unsupported("function has no body").into()),
            };
        }
        self.depth += 1;
        let old = std::mem::replace(&mut self.env, vec![frame]);
        self.active_envs.push(old);
        let result = match function.decl.body {
            FnBody::Block(block) => self.block(&block),
            FnBody::Todo(span) => Err(Trap::new("E_HOLE_REACHED", "function body is todo")
                .at(span)
                .into()),
            FnBody::None => Err(Trap::unsupported("function has no body").into()),
        };
        self.env = self.active_envs.pop().expect("caller environment");
        self.depth -= 1;
        match result {
            Err(Flow::Return(value)) => Ok(value),
            other => other,
        }
    }
    pub(crate) fn call_value(&mut self, value: Value, args: Vec<Value>) -> EvalResult {
        match value {
            Value::Closure(r) => self.call_closure(
                r,
                args.into_iter()
                    .map(|value| Argument { value, place: None })
                    .collect(),
            ),
            Value::Function { name, def } => {
                if let Some(value) = def
                    .and_then(|d| self.program.constructor_def(d, args.clone()))
                    .or_else(|| self.program.constructor(&name, args.clone()))
                {
                    return Ok(value);
                }
                if let Some(def) = def {
                    if self.program.functions.contains_key(&def)
                        && self.program.builtin(def).is_none()
                    {
                        return self.call_function_values(def, args);
                    }
                }
                let name = def
                    .and_then(|d| self.program.builtin(d))
                    .map(str::to_owned)
                    .unwrap_or_else(|| canonical(&name));
                self.intrinsic(&name, &mut args.clone())
            }
            _ => Err(Trap::type_error("callback").into()),
        }
    }
    fn call_closure(&mut self, r: ClosureRef, args: Vec<Argument>) -> EvalResult {
        if self.depth >= self.cx.world().call_limit {
            return Err(Trap::new("E_STACK_OVERFLOW", "Pilot call depth limit reached").into());
        }
        let Payload::Closure {
            params,
            body,
            mut env,
        } = self.cx.world().heap.get(r)?.payload.clone()
        else {
            return Err(Trap::type_error("closure").into());
        };
        if params.len() != args.len() {
            return Err(Trap::type_error("closure argument count").into());
        }
        env.push(BTreeMap::new());
        for (param, arg) in params.iter().zip(args) {
            let mut place = if arg.value.copyable() {
                self.cx.world_mut().heap.cell(arg.value)
            } else {
                arg.place
                    .unwrap_or_else(|| self.cx.world_mut().heap.cell(arg.value))
            };
            place.readonly = true;
            env.last_mut()
                .expect("argument frame")
                .insert(param.name.name.clone(), place);
        }
        self.depth += 1;
        let old = std::mem::replace(&mut self.env, env);
        self.active_envs.push(old);
        let result = self.expr(&body);
        self.env = self.active_envs.pop().expect("caller environment");
        self.depth -= 1;
        match result {
            Err(Flow::Return(v)) => Ok(v),
            other => other,
        }
    }
    pub(crate) fn await_value(&mut self, value: Value) -> EvalResult {
        let Value::Future(r) = value else {
            return Err(Trap::type_error("Future").into());
        };
        let Payload::Future(kind) = &mut self.cx.world_mut().heap.get_mut(r)?.payload else {
            return Err(Trap::type_error("Future").into());
        };
        let kind = kind
            .take()
            .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "future already consumed"))?;
        self.await_kind(kind)
    }
    fn await_kind(&mut self, kind: FutureKind) -> EvalResult {
        match kind {
            FutureKind::Hole(span) => {
                Err(Trap::new("E_HOLE_REACHED", "async function body is todo")
                    .at(span)
                    .into())
            }
            FutureKind::Body { block, env } => {
                if self.depth >= self.cx.world().call_limit {
                    return Err(
                        Trap::new("E_STACK_OVERFLOW", "Pilot call depth limit reached").into(),
                    );
                }
                self.depth += 1;
                let old = std::mem::replace(&mut self.env, env);
                self.active_envs.push(old);
                let result = self.block(&block);
                self.env = self.active_envs.pop().expect("caller environment");
                self.depth -= 1;
                match result {
                    Err(Flow::Return(v)) => Ok(v),
                    other => other,
                }
            }
            FutureKind::Yield => Ok(self.cx.suspend(crate::sched::Wait::Yield, self.roots())?),
            FutureKind::Sleep { cap, ms } => Ok(self.cx.sleep(cap, ms, self.roots())?),
            FutureKind::Fetch { cap, request } => Ok(self.cx.fetch(cap, request, self.roots())?),
            FutureKind::Join { task: id, .. } => {
                let value = self.cx.join(id, false, self.roots())?;
                if let Some(task) = self.cx.world().schedule.tasks.get(&id) {
                    let resource = task.resource;
                    let task = self.cx.task;
                    self.cx.world_mut().mark_closed(task, resource)?;
                }
                Ok(value)
            }
        }
    }
    fn intrinsic(&mut self, name: &str, args: &mut [Value]) -> EvalResult {
        match name {
            "scope.close" | "task.close" | "resource.close" => {
                self.close_value(builtins::arg(args, 0)?.clone())
            }
            "scope.spawn" | "scope_handle.spawn" => {
                let scope = builtins::resource(builtins::arg(args, 0)?)?;
                if !self.cx.world().is_open(scope) {
                    let task = self.cx.task;
                    return Ok(self.cx.world_mut().closed_result(task, scope));
                }
                let Value::Future(r) = builtins::arg(args, 1)? else {
                    return Err(Trap::type_error("Future").into());
                };
                let Payload::Future(kind) = &mut self.cx.world_mut().heap.get_mut(*r)?.payload
                else {
                    return Err(Trap::type_error("Future").into());
                };
                let kind = kind
                    .take()
                    .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "future already spawned"))?;
                let roots = match &kind {
                    FutureKind::Body { env, .. } => env
                        .iter()
                        .flat_map(|f| f.values().map(|p| p.root))
                        .collect(),
                    FutureKind::Fetch { request, .. } => {
                        let mut roots = vec![];
                        request.references(&mut roots);
                        roots
                    }
                    _ => vec![],
                };
                let program = self.program.clone();
                let task = self.cx.task;
                let id = self.cx.world_mut().spawn(
                    task,
                    Some(scope),
                    roots,
                    Box::new(move |cx| {
                        let mut evaluator = Evaluator::new(program, cx);
                        super::finish(evaluator.await_kind(kind))
                    }),
                )?;
                let resource = self.cx.world().schedule.tasks[&id].resource;
                let value = Value::Task(resource);
                Ok(if name == "scope_handle.spawn" {
                    Value::ok(value)
                } else {
                    value
                })
            }
            "list.map" | "list.filter" | "list.any" | "list.all" => {
                let Value::List(xs) = builtins::arg(args, 0)?.clone() else {
                    return Err(Trap::type_error("List").into());
                };
                let callback = builtins::arg(args, 1)?.clone();
                let mut out = vec![];
                for value in xs {
                    let result = self.call_value(callback.clone(), vec![value.clone()])?;
                    match name {
                        "list.map" => out.push(result),
                        "list.filter" => {
                            if result.as_bool()? {
                                out.push(value);
                            }
                        }
                        "list.any" => {
                            if result.as_bool()? {
                                return Ok(Value::Bool(true));
                            }
                        }
                        "list.all" => {
                            if !result.as_bool()? {
                                return Ok(Value::Bool(false));
                            }
                        }
                        _ => {}
                    }
                }
                Ok(match name {
                    "list.any" => Value::Bool(false),
                    "list.all" => Value::Bool(true),
                    _ => Value::List(out),
                })
            }
            "derive.debug" | "derive.display" => {
                Ok(Value::string(self.display(builtins::arg(args, 0)?)))
            }
            _ => {
                let task = self.cx.task;
                Ok(builtins::invoke(self.cx.world_mut(), task, name, args)?)
            }
        }
    }
    pub(crate) fn close_value(&mut self, value: Value) -> EvalResult {
        let resource = builtins::resource(&value)?;
        let data = self.cx.world().heap.resource(resource)?.clone();
        if data.closed {
            return Ok(Value::Unit);
        }
        if !data.is_scope && data.task.is_none() {
            let method = self
                .program
                .records
                .get(&data.def)
                .map(|r| format!("{}.close", r.name));
            if let Some(def) = method.and_then(|name| self.program.names.get(&name).copied()) {
                self.call_function_values(def, vec![value])?;
            }
        }
        self.cx.close_resource(resource, self.roots())?;
        Ok(Value::Unit)
    }
    fn method_name(&self, value: &Value, method: &str) -> String {
        let prefix = match value {
            Value::List(_) => "list",
            Value::Map(_) => "map",
            Value::Set(_) => "set",
            Value::Str(_) => "string",
            Value::Bytes(_) => "bytes",
            Value::Int { .. } => "int",
            Value::Float(_) => "float",
            Value::Enum { def: OPTION, .. } => "option",
            Value::Enum { def: RESULT, .. } => "result",
            Value::Frozen(_) => "frozen",
            Value::Region(_) => "region",
            Value::Cap(cap) => match cap.kind {
                CapKind::Clock => "clock",
                CapKind::Net => "net",
                CapKind::Console => "console",
            },
            Value::Resource(r) | Value::Handle(r) | Value::Task(r) => {
                if method == "is_open" {
                    return "handle.is_open".into();
                }
                if method == "handle" {
                    return "resource.handle".into();
                }
                if let Ok(resource) = self.cx.world().heap.resource(*r) {
                    if resource.is_scope {
                        if matches!(value, Value::Handle(_)) && method == "spawn" {
                            "scope_handle"
                        } else {
                            "scope"
                        }
                    } else if resource.task.is_some() {
                        "task"
                    } else if let Some(info) = self.program.records.get(&resource.def) {
                        return format!("{}.{method}", info.name);
                    } else {
                        "resource"
                    }
                } else {
                    "resource"
                }
            }
            Value::Object(r) => {
                if let Ok(Value::Record { def, .. }) = self.cx.world().read(&Place::root(*r)) {
                    if let Some(info) = self.program.records.get(&def) {
                        let name = format!("{}.{method}", info.name);
                        if self.program.names.contains_key(&name) {
                            return name;
                        }
                    }
                }
                "derive"
            }
            Value::Record { def, .. } | Value::Enum { def, .. } => {
                if let Some(name) = self.program.def_name(*def) {
                    let name = format!("{name}.{method}");
                    if self.program.names.contains_key(&name) {
                        return name;
                    }
                }
                "derive"
            }
            _ => "derive",
        };
        if matches!(
            method,
            "clone" | "debug" | "display" | "hash" | "eq" | "cmp"
        ) {
            format!("derive.{method}")
        } else {
            format!("{prefix}.{method}")
        }
    }
}
fn canonical(name: &str) -> String {
    let Some((prefix, method)) = name.split_once('.') else {
        return name.to_owned();
    };
    let prefix = match prefix {
        "List" => "list",
        "Map" => "map",
        "Set" => "set",
        "Option" => "option",
        "Result" => "result",
        "Frozen" => "frozen",
        "Box" => "box",
        "Region" => "region",
        "Scope" => "scope",
        "Caps" => "caps",
        "Clock" => "clock",
        "Net" => "net",
        "Console" => "console",
        _ => prefix,
    };
    format!("{prefix}.{method}")
}

fn builtin_owned_args(name: &str) -> &'static [usize] {
    match name {
        "frozen.new" | "box.new" | "bytes.from_list" => &[0],
        "list.push" | "list.extend" | "set.insert" | "region.new" | "scope.spawn"
        | "scope_handle.spawn" | "option.unwrap_or" | "option.ok_or" => &[1],
        "list.insert" => &[2],
        "map.insert" => &[1, 2],
        _ => &[],
    }
}
