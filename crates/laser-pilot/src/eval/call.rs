use super::{EvalResult, Evaluator, Flow, program::Function};
use crate::{
    builtins,
    fault::Trap,
    heap::{FutureKind, Payload},
    place::{Place, Projection, ReservationKind},
    value::*,
};
use laser_core::NodeId;
use laser_sema::{DefId, Ty, tables::ItemState};
use laser_syntax::ast::*;

#[derive(Clone)]
pub(super) struct Argument {
    pub(super) operand: usize,
    pub(super) place: Option<Place>,
    pub(super) copyable: bool,
    moving: bool,
    // The operand is an empty stand-in; the receiver stays in its place until
    // an in-place builtin takes it.
    shallow: bool,
}

impl Evaluator<'_> {
    pub(super) fn argument(&mut self, value: Value, place: Option<Place>) -> Argument {
        let operand = self.temp_len();
        let copyable = value.copyable();
        self.temp_push(value);
        Argument {
            operand,
            place,
            copyable,
            moving: false,
            shallow: false,
        }
    }

    fn expression_argument(&mut self, expr: &Expr, value: Value, place: Option<Place>) -> Argument {
        if place.is_some() {
            self.begin_capture_expression();
            self.capture_expression(expr, Some(&value));
        }
        let mut arg = self.argument(value, place);
        if let Some(copyable) = self.program.node(expr.id).copyable {
            arg.copyable = copyable;
        }
        arg.moving = self.program.node(expr.id).moving;
        arg
    }

    pub(crate) fn call_expr(&mut self, node: NodeId, callee: &Expr, args: &[Expr]) -> EvalResult {
        if let Some(method) = self.program.node(node).method.as_ref() {
            if self
                .program
                .tables
                .generated_bodies
                .contains_key(&method.fn_def)
            {
                let def = method.fn_def;
                let name = self.program.def_name(def).unwrap().to_owned();
                return self.named_call(&name, Some(def), None, args, None);
            }
        }
        // Assertions still evaluate the callee so their captured evidence is identical.
        if self.captures.is_empty()
            && let ExprKind::Path(path) = &callee.kind
            && let [name] = path.segments.as_slice()
            // Path evaluation gives this unit constructor precedence even over
            // a checked function. P57 preserves that existing trap verdict.
            && name.name.name != "None"
            && let Some(def) = self
                .program
                .resolved(callee.id)
                .or_else(|| self.program.resolved(path.id))
            && self
                .program
                .tables
                .defs
                .get(def.0 as usize)
                .is_some_and(|d| d.kind == laser_sema::tables::DefKind::Fn)
            && !self.is_place(callee)
        {
            return self.named_call(&name.name.name, Some(def), None, args, None);
        }
        let value = self.expr(callee)?;
        self.call_expression_value(value, args)
    }
    fn call_expression_value(&mut self, value: Value, args: &[Expr]) -> EvalResult {
        match value {
            Value::Function { name, def } => self.named_call(&name, def, None, args, None),
            Value::Closure(r) => {
                let temp_mark = self.temp_len();
                let guard_mark = self.cx.world().reservation_mark();
                self.temp_push(Value::Closure(r));
                let modes = self.closure_modes(r)?;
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
                        let arg = self.expression_argument(expr, value, place);
                        let mode = modes
                            .get(prepared.len())
                            .copied()
                            .unwrap_or(ParamMode::Default);
                        let argument = self.prepare(arg, mode)?;
                        prepared.push(argument);
                    }
                    self.call_closure(r, prepared)
                })();
                self.temp_truncate(temp_mark);
                if let Some(world) = self.cx.world.as_mut() {
                    world.release_call_reservations(guard_mark);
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
        method: &Ident,
        args: &[Expr],
    ) -> EvalResult {
        let resolution = self.program.node(node).method.as_ref().cloned();
        let def = resolution.as_ref().map(|r| r.fn_def);
        let frozen_depth = resolution.as_ref().map_or(0, |r| r.frozen_depth);
        let place = if frozen_depth > 0 {
            let mut value = if self.is_place(receiver) {
                let place = self.place(receiver)?;
                self.cx.world().read(&place)?
            } else {
                self.expr(receiver)?
            };
            let mut place = None;
            for layer in 0..frozen_depth {
                let Value::Frozen(root) = value else {
                    return Err(Trap::type_error("Frozen receiver").into());
                };
                let mut payload = Place::root(root);
                payload.readonly = true;
                if layer + 1 < frozen_depth {
                    value = self.cx.world().read(&payload)?;
                }
                place = Some(payload);
            }
            place
        } else if self.is_place(receiver) {
            Some(self.place(receiver)?)
        } else {
            None
        };
        // Calling a builtin on a collection must not copy it on every call.
        let shallow = match &place {
            Some(place)
                if place.range.is_none()
                    && !self.capturing()
                    && def
                        .and_then(|d| self.program.builtin(d))
                        .is_some_and(|b| builtins::in_place(b) || builtins::reads_in_place(b)) =>
            {
                self.cx.world().shallow_read(place)?
            }
            _ => None,
        };
        let value = if let Some(value) = &shallow {
            value.clone()
        } else if let Some(place) = &place {
            let cursor_method = matches!(
                method.name.as_str(),
                "take" | "peek" | "remaining" | "position"
            );
            let inspected = self.cx.world().heap.with_place(place, |v| {
                Ok(
                    (cursor_method && matches!(v, Value::Record { def: CURSOR, .. }))
                        .then(|| v.clone()),
                )
            })?;
            if let Some(inspected) = inspected {
                inspected
            } else {
                self.cx.world().read(place)?
            }
        } else {
            self.expr(receiver)?
        };
        if resolution.is_none() && matches!(self.program.ty(method.id), Some(Ty::Fn { .. })) {
            let place = place.unwrap_or_else(|| self.cx.world_mut().heap.cell(value));
            let field = self.project(place, Projection::Field(method.name.clone()))?;
            let callable = self.cx.world().read(&field)?;
            return self.call_expression_value(callable, args);
        }
        if let Value::Record { fields, .. } = &value {
            if let Some((_, callable)) = fields.iter().find(|(name, value)| {
                name == &method.name && matches!(value, Value::Closure(_) | Value::Function { .. })
            }) {
                return self.call_expression_value(callable.clone(), args);
            }
        }
        let method = method.name.as_str();
        if (method != "clone" || resolution.as_ref().is_some_and(|r| r.self_mode.is_none()))
            && let Value::Function { name, .. } = &value
        {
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
            if let Ok(Value::Future(r)) = &result {
                if let Payload::Future(Some(FutureKind::Close { owner, .. })) =
                    &mut self.cx.world_mut().heap.get_mut(*r)?.payload
                {
                    *owner = place;
                }
            } else if result.as_ref().is_ok_and(|v| !v.is_err()) {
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
        let mark = self.temp_len();
        let mut receiver = self.expression_argument(receiver, value, place);
        receiver.shallow = shallow.is_some();
        let result = self.named_call(
            &name,
            def,
            Some(receiver),
            args,
            resolution.and_then(|r| r.self_mode),
        );
        self.temp_truncate(mark);
        result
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
                modes.push(f.self_mode.unwrap_or(ParamMode::Default));
            }
            modes.extend_from_slice(&f.call_modes);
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
                        | "unresolved.resolve"
                        | "unresolved.transfer"
                        | "unresolved.accept"
                        | "timer.wait"
                        | "patch.apply"
                ) {
                    ParamMode::Own
                } else {
                    ParamMode::Default
                });
            }
            modes.extend((0..args.len()).map(|_| ParamMode::Default));
        }
        if function.is_none()
            && let Some(sig) = def.and_then(|d| self.program.tables.fn_sigs.get(&d))
        {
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
            if matches!(builtin.as_str(), "json.print" | "json.encode") {
                if let Some(mode) = modes.get_mut(1) {
                    *mode = ParamMode::Inout;
                }
            }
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
        let guard_mark = self.cx.world().reservation_mark();
        let temp_mark = self.temp_len();
        let mut shallow = false;
        let mut prior_holes = false;
        let result = (|| {
            let mut prepared = Vec::new();
            if let Some(mut receiver) = receiver {
                let mode = modes.first().copied().unwrap_or(ParamMode::Default);
                let lendable = if builtins::in_place(&builtin) {
                    mode == ParamMode::Inout
                } else {
                    builtins::reads_in_place(&builtin)
                        && matches!(mode, ParamMode::Default | ParamMode::Read)
                };
                if receiver.shallow
                    && !(lendable
                        && !receiver.moving
                        && function.as_ref().is_none_or(|f| f.intrinsic.is_some())
                        && def
                            .is_none_or(|d| !self.program.tables.generated_bodies.contains_key(&d)))
                {
                    let place = receiver.place.as_ref().expect("shallow receiver place");
                    self.task_mut().operands[receiver.operand] = self.cx.world().read(place)?;
                    receiver.shallow = false;
                }
                shallow = receiver.shallow;
                let receiver = if builtin.starts_with("cursor.") {
                    self.prepare_cursor_receiver(receiver, &builtin)?
                } else {
                    self.prepare(receiver, mode)?
                };
                prepared.push(receiver);
            }
            for expr in args {
                let mode = modes
                    .get(prepared.len())
                    .copied()
                    .unwrap_or(ParamMode::Default);
                let place = if self.is_place(expr) {
                    Some(self.place(expr).map_err(|flow| match flow {
                        Flow::Trap(t) if t.span.is_empty() => Flow::Trap(t.at(expr.span)),
                        other => other,
                    })?)
                } else {
                    None
                };
                let value = if let Some(place) = &place {
                    self.cx.world().read(place).map_err(|t| {
                        if t.span.is_empty() {
                            t.at(expr.span)
                        } else {
                            t
                        }
                    })?
                } else {
                    self.expr(expr)?
                };
                let arg = self.expression_argument(expr, value, place);
                let arg = self.prepare(arg, mode)?;
                prepared.push(arg);
            }
            if let Some(def) = def.filter(|d| self.program.tables.generated_bodies.contains_key(d))
            {
                return self.generated(def, &prepared);
            }
            if let (Some(def), Some(function)) = (def, function) {
                if function.intrinsic.is_none() && self.program.builtin(def).is_none() {
                    return self.invoke_function(def, function, prepared);
                }
            }
            // The argument tuple pushed below roots these values from here on.
            let values = prepared
                .iter()
                .map(|a| std::mem::replace(&mut self.task_mut().operands[a.operand], Value::Unit))
                .collect::<Vec<_>>();
            if let Some((def, variant)) = def
                .and_then(|d| self.program.def_variant(d))
                .or_else(|| self.program.path_variant(name))
            {
                return Ok(Value::Enum {
                    def,
                    variant,
                    payload: values,
                });
            }
            if builtin == "promote" {
                let from = args.first().and_then(|arg| match self.program.ty(arg.id) {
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
            if let Some(method) = builtin.strip_prefix("newtype.") {
                let owner = def
                    .and_then(|d| self.program.tables.def(d).parent)
                    .ok_or_else(|| Trap::unsupported("checked newtype owner missing"))?;
                return self.newtype_call(owner, method, &values);
            }
            let mut values = values;
            if builtin == "int.try_from" {
                let kind = name
                    .split('.')
                    .next()
                    .and_then(laser_sema::types::IntKind::from_name)
                    .or_else(|| {
                        let sig = self.program.tables.fn_sigs.get(&def?)?;
                        let laser_sema::Ty::Adt { args, .. } = &sig.ret else {
                            return None;
                        };
                        if let Some(laser_sema::Ty::Int(k)) = args.first() {
                            Some(*k)
                        } else {
                            None
                        }
                    })
                    .ok_or_else(|| Trap::type_error("integer conversion destination"))?;
                values.insert(0, Value::Int { kind, value: 0 });
            }
            // The output list is the second inout argument; lend its storage just
            // as for collection receivers so refilling does not trigger a COW copy.
            let inplace = builtins::in_place(&builtin) || builtin == "read_file.read_line_into";
            let mutable_index = usize::from(matches!(
                builtin.as_str(),
                "json.print" | "json.encode" | "read_file.read_line_into"
            ));
            if builtin == "read_file.read_line_into" {
                shallow = true;
            }
            if shallow {
                let place = prepared[mutable_index]
                    .place
                    .as_ref()
                    .expect("shallow receiver place");
                prior_holes = self.cx.world().heap.holes;
                match self.cx.world_mut().heap.lend(place) {
                    Ok(value) => values[mutable_index] = value,
                    Err(_) => {
                        values[mutable_index] = self.cx.world().read(place)?;
                        shallow = false;
                    }
                }
            }
            let operand = self.temp_len();
            self.temp_push(Value::Tuple(values));
            let backing = prepared.first().and_then(|a| a.place.clone());
            if let Some(place) = &backing {
                self.hold_place(place.clone());
            }
            let outcome = self.intrinsic_rooted(&builtin, operand, backing.clone());
            if backing.is_some() {
                self.take_place();
            }
            if shallow && (outcome.is_err() || !inplace) {
                let receiver = self.take_intrinsic_arg(operand, mutable_index);
                let place = prepared[mutable_index]
                    .place
                    .as_ref()
                    .expect("shallow receiver place");
                self.cx.world_mut().heap.give_back(place, receiver)?;
                // The receiver is back in place, so its hole no longer exists.
                self.cx.world_mut().heap.holes = prior_holes;
            }
            let value = outcome?;
            if builtins::mutates(&builtin) && builtin != "cursor.take" {
                let index = usize::from(matches!(
                    builtin.as_str(),
                    "json.print" | "json.encode" | "read_file.read_line_into"
                ));
                let place = prepared
                    .get(index)
                    .and_then(|a| a.place.as_ref())
                    .ok_or_else(|| Trap::type_error("mutable receiver place"))?;
                self.intrinsic_arg(operand, index)?;
                let receiver = self.take_intrinsic_arg(operand, index);
                if shallow {
                    // A lent receiver goes back even if the write is refused.
                    let checked = self.cx.world().check_write(place, true);
                    self.cx.world_mut().heap.give_back(place, receiver)?;
                    self.cx.world_mut().heap.holes = prior_holes;
                    checked?;
                } else {
                    self.cx.world_mut().write(place, receiver, true)?;
                }
            }
            Ok(value)
        })();
        self.temp_truncate(temp_mark);
        if let Some(world) = self.cx.world.as_mut() {
            world.release_call_reservations(guard_mark);
        }
        result
    }
    pub(super) fn prepare(&mut self, mut arg: Argument, mode: ParamMode) -> Result<Argument, Flow> {
        // @ref LLP 0007#checker-policy-decisions-taken-during-integration--2026-10-21 — own copies P1 types; only checked moves leave holes
        let mode = if arg.moving { ParamMode::Own } else { mode };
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
                ParamMode::Own if arg.moving || !arg.copyable => {
                    self.cx.world().check_write(place, true)?;
                    let value = self.cx.world_mut().heap.take(place)?;
                    self.task_mut().operands[arg.operand] = value;
                    arg.place = None;
                    return Ok(arg);
                }
                ParamMode::Default | ParamMode::Read if !arg.copyable => {
                    self.cx
                        .world_mut()
                        .reserve_checked(place, ReservationKind::Read)?;
                }
                _ => {}
            }
        } else if mode == ParamMode::Inout {
            return Err(Trap::type_error("inout place").into());
        }
        Ok(arg)
    }
    pub(crate) fn run_instance_handler(
        &mut self,
        def: DefId,
        owner: Place,
        request: Value,
    ) -> crate::fault::RuntimeResult<Value> {
        self.enter()?;
        let result = (|| {
            let function =
                self.program.functions.get(&def).cloned().ok_or_else(|| {
                    Trap::new("E_UNRESOLVED_NAME", "instance handler unavailable")
                })?;
            let value = self.cx.world().read(&owner)?;
            let argument = self.argument(value, Some(owner));
            let state = self.prepare(argument, ParamMode::Inout)?;
            let request = self.argument(request, None);
            self.invoke_function(def, function, vec![state, request])
        })();
        self.finish_entry(super::finish(result))
    }
    pub(crate) fn call_function_values(&mut self, def: DefId, values: Vec<Value>) -> EvalResult {
        let mark = self.temp_len();
        let args: Vec<_> = values.into_iter().map(|v| self.argument(v, None)).collect();
        let result =
            if self.program.tables.generated_bodies.contains_key(&def) {
                self.generated(def, &args)
            } else {
                let function =
                    self.program.functions.get(&def).cloned().ok_or_else(|| {
                        Trap::new("E_UNRESOLVED_NAME", "function body unavailable")
                    })?;
                self.invoke_function(def, function, args)
            };
        self.temp_truncate(mark);
        result
    }

    pub(super) fn invoke_function(
        &mut self,
        def: DefId,
        function: std::sync::Arc<Function>,
        args: Vec<Argument>,
    ) -> EvalResult {
        self.program.check_entry(def)?;
        if self.depth >= self.cx.world().call_limit {
            return Err(Trap::new("E_STACK_OVERFLOW", "Pilot call depth limit reached").into());
        }
        if self.program.state(def) == Some(ItemState::Invalid) {
            return Err(Trap::unsupported("invalid function").into());
        }
        let params = &function.params;
        if params.len() != args.len() {
            return Err(Trap::type_error("function argument count").into());
        }
        let read_scope = params
            .iter()
            .any(|(_, mode)| *mode == ParamMode::Read)
            .then(|| self.cx.world_mut().begin_read());
        let mut frame = self.frame(function.frame.clone());
        for ((slot, mode), arg) in params.iter().zip(args) {
            let mode = *mode;
            let value = std::mem::replace(&mut self.task_mut().operands[arg.operand], Value::Unit);
            let inherited = arg
                .place
                .as_ref()
                .map(|p| p.read_scopes.clone())
                .unwrap_or_default();
            let mut place = if mode == ParamMode::Inout
                || (matches!(mode, ParamMode::Default | ParamMode::Read) && !arg.copyable)
            {
                arg.place
                    .unwrap_or_else(|| self.cx.world_mut().heap.cell(value))
            } else {
                self.cx.world_mut().heap.cell(value)
            };
            place.read_scopes.extend(inherited);
            place.read_scopes.sort_unstable();
            place.read_scopes.dedup();
            if matches!(mode, ParamMode::Default | ParamMode::Read) {
                place.readonly = true;
            }
            if mode == ParamMode::Read {
                place.read_scopes.push(read_scope.unwrap());
            }
            frame.set_slot(*slot, place);
        }
        for provided in &function.uses {
            let place = self.lookup(provided).ok_or_else(|| {
                Trap::new(
                    "E_CAPABILITY_NOT_PROVIDED",
                    format!("capability {provided} not provided"),
                )
            })?;
            let value = self.cx.world().read(&place)?;
            frame.insert(provided.clone(), self.cx.world_mut().heap.cell(value));
        }
        if let Some(owner) = &function.owner {
            let value = Value::Function {
                name: owner.clone(),
                def: self.program.names.get(owner).copied(),
            };
            frame.insert("Self".into(), self.cx.world_mut().heap.cell(value));
        }
        if function.decl.is_async {
            return Ok(self.future(FutureKind::Function {
                def,
                decl: function.decl.clone(),
                env: vec![frame],
                type_args: self.type_args.clone(),
                read_scope,
            }));
        }
        self.depth += 1;
        self.enter_env(vec![frame]);
        let result = self.contracted_body(def, &function.decl);
        self.exit_env();
        self.depth -= 1;
        if let Some(scope) = read_scope {
            self.cx.world_mut().end_read(scope);
        }
        match result {
            Err(Flow::Return(value)) => Ok(value),
            other => other,
        }
    }
    pub(crate) fn call_value(&mut self, value: Value, args: Vec<Value>) -> EvalResult {
        match value {
            Value::Closure(r) => {
                let mark = self.temp_len();
                self.temp_push(Value::Closure(r));
                let args = args.into_iter().map(|v| self.argument(v, None)).collect();
                let result = self.call_closure(r, args);
                self.temp_truncate(mark);
                result
            }
            Value::Function { name, def } => {
                if let Some((def, variant)) = def
                    .and_then(|d| self.program.def_variant(d))
                    .or_else(|| self.program.path_variant(&name))
                {
                    return Ok(Value::Enum {
                        def,
                        variant,
                        payload: args,
                    });
                }
                if let Some(def) = def {
                    if (self.program.functions.contains_key(&def)
                        || self.program.tables.generated_bodies.contains_key(&def))
                        && self.program.builtin(def).is_none()
                    {
                        return self.call_function_values(def, args);
                    }
                }
                let name = def
                    .and_then(|d| self.program.builtin(d))
                    .map(str::to_owned)
                    .unwrap_or_else(|| canonical(&name));
                if let Some(method) = name.strip_prefix("newtype.") {
                    let owner = def
                        .and_then(|d| self.program.tables.def(d).parent)
                        .ok_or_else(|| Trap::unsupported("checked newtype owner missing"))?;
                    return self.newtype_call(owner, method, &args);
                }
                self.intrinsic(&name, args)
            }
            _ => Err(Trap::type_error("callback").into()),
        }
    }
    fn call_closure(&mut self, r: ClosureRef, args: Vec<Argument>) -> EvalResult {
        if self.depth >= self.cx.world().call_limit {
            return Err(Trap::new("E_STACK_OVERFLOW", "Pilot call depth limit reached").into());
        }
        if let Payload::BoundMethod { def, receiver, env } =
            self.cx.world().heap.get(r)?.payload.clone()
        {
            return self.bound_method(def, receiver, env, args);
        }
        let Payload::Closure {
            params,
            body,
            modes,
            mut env,
        } = self.cx.world().heap.get(r)?.payload.clone()
        else {
            return Err(Trap::type_error("closure").into());
        };
        if params.len() != args.len() {
            return Err(Trap::type_error("closure argument count").into());
        }
        let read_scope = modes
            .contains(&ParamMode::Read)
            .then(|| self.cx.world_mut().begin_read());
        env.push(Default::default());
        for (index, (param, arg)) in params.iter().zip(args).enumerate() {
            let mode = modes.get(index).copied().unwrap_or(ParamMode::Default);
            let value = std::mem::replace(&mut self.task_mut().operands[arg.operand], Value::Unit);
            let inherited = arg
                .place
                .as_ref()
                .map(|p| p.read_scopes.clone())
                .unwrap_or_default();
            let mut place = if mode == ParamMode::Inout || (!arg.copyable && mode != ParamMode::Own)
            {
                arg.place
                    .unwrap_or_else(|| self.cx.world_mut().heap.cell(value))
            } else {
                self.cx.world_mut().heap.cell(value)
            };
            place.read_scopes.extend(inherited);
            place.readonly |= matches!(mode, ParamMode::Default | ParamMode::Read);
            if let Some(scope) = read_scope {
                if mode == ParamMode::Read {
                    place.read_scopes.push(scope);
                }
            }
            env.last_mut()
                .expect("argument frame")
                .insert(param.name.name.clone(), place);
        }
        self.depth += 1;
        self.enter_env(env);
        let result = self.expr(&body);
        self.exit_env();
        self.depth -= 1;
        if let Some(scope) = read_scope {
            if let Some(world) = self.cx.world.as_mut() {
                world.end_read(scope);
            }
        }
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
            FutureKind::InstanceCall { resource, request } => {
                let task = self.cx.task;
                Ok(self.cx.world_mut().instance_call(task, resource, request)?)
            }
            FutureKind::Function {
                def,
                decl,
                env,
                type_args,
                read_scope,
            } => {
                if self.depth >= self.cx.world().call_limit {
                    return Err(
                        Trap::new("E_STACK_OVERFLOW", "Pilot call depth limit reached").into(),
                    );
                }
                self.depth += 1;
                self.enter_env(env);
                let saved_types = std::mem::replace(&mut self.type_args, type_args);
                let result = self.contracted_body(def, &decl);
                self.type_args = saved_types;
                self.exit_env();
                self.depth -= 1;
                if let Some(scope) = read_scope {
                    if let Some(world) = self.cx.world.as_mut() {
                        world.end_read(scope);
                    }
                }
                result
            }
            FutureKind::Runtime {
                resource,
                operation,
            } => self.await_runtime(resource, &operation),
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
                self.enter_env(env);
                let result = self.block(&block);
                self.exit_env();
                self.depth -= 1;
                match result {
                    Err(Flow::Return(v)) => Ok(v),
                    other => other,
                }
            }
            FutureKind::Yield => Ok(self.cx.suspend(crate::sched::Wait::Yield, self.roots())?),
            FutureKind::Sleep { cap, ms } => Ok(self.cx.sleep(cap, ms, self.roots())?),
            FutureKind::Fetch { cap, request } => Ok(self.cx.fetch(cap, request, self.roots())?),
            FutureKind::Join { task: id, resource } => {
                self.hold_place(Place::root(resource));
                let result = self.cx.join(id, false, self.roots());
                self.take_place();
                if self.cx.world.is_some() {
                    self.cx.world_mut().release_join(id)?;
                    // An interrupted await did not consume the target's outcome,
                    // even when the body completed before this task resumed.
                    if result.as_ref().is_ok_and(|v| !v.is_err()) {
                        let task = self.cx.task;
                        self.cx.world_mut().mark_closed(task, resource)?;
                    }
                }
                Ok(result?)
            }
            FutureKind::Close {
                resource,
                future,
                owner,
            } => {
                let mark = self.temp_len();
                self.temp_push(Value::Resource(resource));
                self.temp_push(Value::Future(future));
                let has_owner = owner.is_some();
                if let Some(owner) = owner {
                    self.hold_place(owner);
                }
                let outcome = self.await_value(Value::Future(future));
                let owner = if has_owner { self.take_place() } else { None };
                self.temp_truncate(mark);
                let outcome = outcome?;
                if !outcome.is_err() {
                    self.cx.close_resource(resource, self.roots())?;
                    if let Some(owner) = owner {
                        self.cx.world_mut().heap.take(&owner)?;
                    }
                }
                Ok(outcome)
            }
        }
    }
    pub(super) fn intrinsic_arg(
        &self,
        operand: usize,
        index: usize,
    ) -> crate::fault::RuntimeResult<&Value> {
        let Value::Tuple(args) = self.operand(operand) else {
            unreachable!()
        };
        builtins::arg(args, index)
    }
    fn take_intrinsic_arg(&mut self, operand: usize, index: usize) -> Value {
        let Value::Tuple(args) = &mut self.task_mut().operands[operand] else {
            unreachable!()
        };
        std::mem::replace(&mut args[index], Value::Unit)
    }
    fn intrinsic(&mut self, name: &str, args: Vec<Value>) -> EvalResult {
        let mark = self.temp_len();
        self.temp_push(Value::Tuple(args));
        let result = self.intrinsic_rooted(name, mark, None);
        self.temp_truncate(mark);
        result
    }
    fn intrinsic_rooted(
        &mut self,
        name: &str,
        operand: usize,
        backing: Option<Place>,
    ) -> EvalResult {
        if matches!(name, "bytes.view" | "string.view" | "list.view")
            || name.starts_with("slice.")
            || name.starts_with("cursor.")
        {
            return self.buffer_intrinsic(name, operand, backing);
        }
        if name.starts_with("instance.") {
            let task = self.cx.task;
            let first = self.intrinsic_arg(operand, 0)?.clone();
            return match name {
                "instance.spawn" => {
                    let handler = self.intrinsic_arg(operand, 1)?.clone();
                    let caps = self.intrinsic_arg(operand, 2)?.clone();
                    let program = self.program.clone();
                    Ok(self
                        .cx
                        .world_mut()
                        .instance_spawn(program, task, first, handler, caps)?)
                }
                _ => {
                    let resource = builtins::resource(&first)?;
                    match name {
                        "instance.call" => {
                            let request = self.intrinsic_arg(operand, 1)?.clone();
                            Ok(self.future(FutureKind::InstanceCall { resource, request }))
                        }
                        "instance.restart" => {
                            let program = self.program.clone();
                            Ok(self
                                .cx
                                .world_mut()
                                .instance_restart(program, task, resource)?)
                        }
                        "instance.faulted" => Ok(Value::Bool(
                            self.cx
                                .world()
                                .instances
                                .get(&resource)
                                .is_some_and(|i| i.faulted),
                        )),
                        "instance.close" => {
                            self.cx.world_mut().close_instance(task, resource)?;
                            Ok(Value::Unit)
                        }
                        _ => Err(Trap::unsupported(name).into()),
                    }
                }
            };
        }
        match name {
            "scope.close" | "task.close" | "resource.close" => {
                let value = self.intrinsic_arg(operand, 0)?.clone();
                self.close_value(value)
            }
            "scope.spawn" | "scope_handle.spawn" => {
                let scope = builtins::resource(self.intrinsic_arg(operand, 0)?)?;
                if !self.cx.world().is_open(scope) {
                    let task = self.cx.task;
                    return Ok(self.cx.world_mut().closed_result(task, scope));
                }
                let Value::Future(r) = self.intrinsic_arg(operand, 1)?.clone() else {
                    return Err(Trap::type_error("Future").into());
                };
                let Payload::Future(kind) = &mut self.cx.world_mut().heap.get_mut(r)?.payload
                else {
                    return Err(Trap::type_error("Future").into());
                };
                let kind = kind
                    .take()
                    .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "future already spawned"))?;
                let program = self.program.clone();
                let task = self.cx.task;
                let id = self.cx.world_mut().spawn(
                    task,
                    Some(scope),
                    vec![],
                    Box::new(move |cx| {
                        let task = cx.task;
                        let kind = cx
                            .world_mut()
                            .schedule
                            .tasks
                            .get_mut(&task)
                            .unwrap()
                            .start
                            .take()
                            .unwrap();
                        let mut evaluator = Evaluator::new(program, cx);
                        super::finish(evaluator.await_kind(kind))
                    }),
                )?;
                self.cx
                    .world_mut()
                    .schedule
                    .tasks
                    .get_mut(&id)
                    .unwrap()
                    .start = Some(kind);
                let resource = self.cx.world().schedule.tasks[&id].resource;
                let value = Value::Task(resource);
                Ok(if name == "scope_handle.spawn" {
                    Value::ok(value)
                } else {
                    value
                })
            }
            "json.decode" | "json.decode_in" | "json.encode" | "json.from_value"
            | "json.to_value" => self.json_intrinsic(name, operand),
            "list.fold" | "list.each" | "list.find" | "list.sort_by" => {
                self.list_callback(name, operand)
            }
            "list.map" | "list.filter" | "list.any" | "list.all" => {
                let Value::List(xs) = self.intrinsic_arg(operand, 0)? else {
                    return Err(Trap::type_error("List").into());
                };
                let len = xs.len();
                let output = self.temp_len();
                self.temp_push(Value::List((vec![]).into()));
                let result = (|| {
                    for index in 0..len {
                        let Value::List(xs) = self.intrinsic_arg(operand, 0)? else {
                            unreachable!()
                        };
                        let value = xs[index].clone();
                        let callback = self.intrinsic_arg(operand, 1)?.clone();
                        let result = self.call_value(callback, vec![value])?;
                        let item = match name {
                            "list.map" => Some(result),
                            "list.filter" if result.as_bool()? => {
                                let Value::List(xs) = self.intrinsic_arg(operand, 0)? else {
                                    unreachable!()
                                };
                                Some(xs[index].clone())
                            }
                            "list.any" if result.as_bool()? => return Ok(Value::Bool(true)),
                            "list.all" if !result.as_bool()? => return Ok(Value::Bool(false)),
                            _ => None,
                        };
                        if let Some(item) = item {
                            let Value::List(out) = &mut self.task_mut().operands[output] else {
                                unreachable!()
                            };
                            out.push(item);
                        }
                    }
                    Ok(match name {
                        "list.any" => Value::Bool(false),
                        "list.all" => Value::Bool(true),
                        _ => self.operand(output).clone(),
                    })
                })();
                self.temp_truncate(output);
                result
            }
            "derive.schema_name" => self.schema_name(),
            "derive.debug" | "derive.display" => {
                Ok(Value::string(self.display(self.intrinsic_arg(operand, 0)?)))
            }
            "view.len" | "view.is_empty"
                if matches!(self.intrinsic_arg(operand, 0)?, Value::View { .. }) =>
            {
                let len = self.view_len(self.intrinsic_arg(operand, 0)?)?.unwrap_or(0);
                Ok(if name == "view.len" {
                    Value::size(len)
                } else {
                    Value::Bool(len == 0)
                })
            }
            _ => {
                let task = self.cx.task;
                // Moved out, not copied: only `trace.census` inspects roots
                // during `invoke`, and its sole argument holds no references.
                let Value::Tuple(mut args) =
                    std::mem::replace(&mut self.task_mut().operands[operand], Value::Unit)
                else {
                    unreachable!()
                };
                for arg in &mut args {
                    if matches!(arg, Value::View { .. }) {
                        *arg = self.materialize_view(arg)?;
                    }
                }
                let result = builtins::invoke(self.cx.world_mut(), task, name, &mut args);
                self.task_mut().operands[operand] = Value::Tuple(args);
                Ok(result?)
            }
        }
    }
    pub(crate) fn close_value(&mut self, value: Value) -> EvalResult {
        let resource = builtins::resource(&value)?;
        drop(value);
        if self.cx.world().instances.contains_key(&resource) {
            let task = self.cx.task;
            self.cx.world_mut().close_instance(task, resource)?;
            return Ok(Value::Unit);
        }
        let data = self.cx.world().heap.resource(resource)?;
        if data.closed {
            return Ok(Value::Unit);
        }
        let custom = !data.is_scope && data.task.is_none();
        let def = data.def;
        let mut outcome = Value::Unit;
        if custom {
            let method = self
                .program
                .records
                .get(&def)
                .map(|r| format!("{}.close", r.name));
            if let Some(def) = method.and_then(|name| self.program.names.get(&name).copied()) {
                outcome = self.call_function_values(def, vec![Value::Resource(resource)])?;
                if let Value::Future(future) = outcome {
                    return Ok(self.future(FutureKind::Close {
                        resource,
                        future,
                        owner: None,
                    }));
                }
                if outcome.is_err() {
                    return Ok(outcome);
                }
            }
        }
        self.cx.close_resource(resource, self.roots())?;
        Ok(outcome)
    }
    fn method_name(&self, value: &Value, method: &str) -> String {
        let prefix = match value {
            Value::HttpClient { .. } => "http",
            Value::Dir { .. } => "dir",
            Value::Enum { def: PATCH, .. } => "patch",
            Value::List(_) => "list",
            Value::Slice { .. } => "slice",
            Value::View { .. } => "view",
            Value::Map(_) => "map",
            Value::HashMap(_) => "hashmap",
            Value::HashSet(_) => "hashset",
            Value::Set(_) => "set",
            Value::Str(_) => "string",
            Value::Bytes(_) => "bytes",
            Value::Int { .. } => "int",
            Value::Float(_) => "float",
            Value::Enum { def: OPTION, .. } => "option",
            Value::Enum { def: RESULT, .. } => "result",
            Value::Frozen(r) => {
                if let Ok(Value::Record { def, .. }) = self.cx.world().read(&Place::root(*r)) {
                    if def == NUMBER {
                        return format!("number.{method}");
                    }
                }
                "frozen"
            }
            Value::Region(_) => "region",
            Value::Cap(cap) => match cap.kind {
                CapKind::Clock => "clock",
                CapKind::Random => "random",
                CapKind::Env => "env",
                CapKind::Args => "args",
                CapKind::Fs => "fs",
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
                    } else if self.cx.world().instances.contains_key(r) {
                        "instance"
                    } else if self.cx.world().obligations.contains_key(r) {
                        "unresolved"
                    } else if self.cx.world().resolvers.contains_key(r) {
                        "resolver"
                    } else if self.cx.world().timers.contains_key(r) {
                        "timer"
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
            Value::Record { def: CURSOR, .. } => "cursor",
            Value::Record { def, .. } | Value::Enum { def, .. } => {
                if let Some((name, _)) = self.program.newtypes.iter().find(|(_, (id, _))| id == def)
                {
                    return format!("{name}.{method}");
                }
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
        "HashMap" => "hashmap",
        "HashSet" => "hashset",
        "Patch" => "patch",
        "Set" => "set",
        "Option" => "option",
        "Result" => "result",
        "Frozen" => "frozen",
        "Box" => "box",
        "Region" => "region",
        "Scope" => "scope",
        "Resolver" => "resolver",
        "Number" => "number",
        "Caps" => "caps",
        "Slice" => "slice",
        "Cursor" => "cursor",
        "Instance" => "instance",
        "Clock" => "clock",
        "Net" => "net",
        "Console" => "console",
        p if laser_sema::types::IntKind::from_name(p).is_some() => "int",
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

#[cfg(test)]
#[path = "intrinsic_tests.rs"]
mod tests;
