//! @ref LLP 0049.012.002#revision — shadow slots on assignment.
//! Branches join on the written outer locals. Loop state carries
//! these same slots, with read-only captures as explicit arguments.
use super::*;
use laser_ir::{IrStmt as S, PureExpr as E};
use laser_syntax::BinOp as B;

#[derive(Default)]
struct Code {
    text: String,
    scope: BTreeSet<LocalId>,
    reads: BTreeSet<LocalId>,
    writes: BTreeSet<LocalId>,
}

impl Code {
    fn nested(&self) -> Self {
        Self {
            scope: self.scope.clone(),
            ..Default::default()
        }
    }

    fn join(&mut self, other: &Self) {
        self.reads.extend(&other.reads);
        self.writes.extend(&other.writes);
    }

    fn read(&mut self, id: LocalId) -> Result<String> {
        if !self.scope.contains(&id) {
            return Err("unbound caller slot".into());
        }
        self.reads.insert(id);
        Ok(local(id))
    }

    fn expr(&mut self, m: &IrModule, e: &E) -> Result<String> {
        match e {
            E::Local(id, _, _) => self.read(*id),
            E::Int(n, t @ (WORD | INDEX), _) if *n >= 0 => Ok(format!("({n} : {})", shape(m, *t)?)),
            E::Cast {
                expr,
                to: ScalarTy::U64,
                sign_ext_bits: 0,
                ..
            } if expr.ty() == INDEX => Ok(format!("(BitVec.ofNat 64 {})", self.expr(m, expr)?)),
            E::SliceLen { slice, .. } => Ok(format!("{}.length", self.read(*slice)?)),
            E::FieldGet {
                base,
                record,
                field_idx,
                ..
            } => {
                let i = *field_idx as usize;
                let n = m.record(*record).fields.len();
                let tail = if i + 1 < n { ".1" } else { "" };
                Ok(format!("{}{}{tail}", self.expr(m, base)?, ".2".repeat(i)))
            }
            E::Binary { op, lhs, rhs, .. } if matches!(lhs.ty(), WORD | INDEX) => {
                let t = lhs.ty();
                let a = self.expr(m, lhs)?;
                let b = self.expr(m, rhs)?;
                Ok(match (op, t) {
                    (B::Add, INDEX) => format!("(← plus {a} {b})"),
                    (B::Sub, INDEX) => format!("(← minus {a} {b})"),
                    (B::Rem, INDEX) => format!("(← modulo {a} {b})"),
                    (B::WrapAdd, INDEX) => format!("(({a} + {b}) % 2^32)"),
                    (B::WrapMul, WORD) => format!("({a} * {b})"),
                    (B::WrapAdd, WORD) => format!("({a} + {b})"),
                    _ => {
                        let sign = match op {
                            B::Eq => "=",
                            B::Ne => "≠",
                            B::Lt => "<",
                            B::Le => "≤",
                            B::Gt => ">",
                            B::Ge => "≥",
                            _ => return Err(format!("unsupported caller arithmetic {op:?}")),
                        };
                        format!("(decide ({a} {sign} {b}))")
                    }
                })
            }
            _ => Err("unsupported caller expression".into()),
        }
    }

    fn line(&mut self, indent: &str, line: String) {
        writeln!(self.text, "{indent}{line}").unwrap();
    }
}

fn slots(ids: &[LocalId]) -> String {
    format!(
        "({})",
        ids.iter()
            .copied()
            .map(local)
            .collect::<Vec<_>>()
            .join(", ")
    )
}

#[derive(Clone, Copy)]
enum Test<'a> {
    While(&'a E),
    Range(LocalId, LocalId),
}

struct Body<'a, 'b> {
    ex: &'b mut Export<'a>,
    index: usize,
    m: &'a IrModule,
    f: &'a IrFunction,
    name: &'b str,
    next: usize,
    schedule: Option<&'b schedule::LoopSchedule>,
}

impl<'a> Body<'a, '_> {
    fn call(
        &mut self,
        c: &mut Code,
        module: usize,
        f: &'a IrFunction,
        args: &[(ParamMode, E)],
        zero_test: bool,
        span: [u32; 2],
    ) -> Result<String> {
        let target = self.ex.function(module, f)?;
        if zero_test && let Some(Some(b)) = self.ex.table.get(&(module, f.id.0)) {
            self.ex.used.zero_tests.insert(b.slot);
        }
        if args.len() != f.params.len() {
            return Err("caller arity".into());
        }
        let mut s = match &mut self.ex.opening {
            Some(slots) => context::call(slots, self.ex.modules[module], f, span, target)?,
            None => format!("{target} run fuel"),
        };
        for ((mode, e), &id) in args.iter().zip(&f.params) {
            if *mode != ParamMode::In || e.ty() != f.locals[id.0 as usize].ty {
                return Err("caller argument mismatch".into());
            }
            write!(s, " {}", c.expr(self.m, e)?).unwrap();
        }
        Ok(s)
    }

    fn width(&self, id: LocalId) -> &'static str {
        if self.f.locals[id.0 as usize].ty == VIEW32 {
            "32"
        } else {
            ""
        }
    }

    fn statements(&mut self, c: &mut Code, ss: &[S], pad: &str, returning: bool) -> Result<()> {
        let m = self.m;
        for (position, s) in ss.iter().enumerate() {
            let observes = |dst| observation::follows(dst, &ss[position + 1..]);
            let (id, op, term) = match s {
                S::Let { dst, value, .. } => (dst, ":=", c.expr(m, value)?),
                S::Assign { dst, value, .. } => {
                    if !c.scope.contains(dst) {
                        return Err("unbound assignment".into());
                    }
                    c.writes.insert(*dst);
                    (dst, ":=", c.expr(m, value)?)
                }
                S::SliceLoad {
                    dst, slice, index, ..
                } if self.f.locals[slice.0 as usize].ty == VIEW32 && index.ty() == INDEX => {
                    let xs = c.read(*slice)?;
                    let i = c.expr(m, index)?;
                    (dst, "←", format!("({xs}[{i}]?).map BitVec.toNat"))
                }
                S::SliceTail {
                    dst,
                    slice,
                    off,
                    writable: false,
                    ..
                } => (
                    dst,
                    "←",
                    format!(
                        "suffix{} {} {}",
                        self.width(*slice),
                        c.read(*slice)?,
                        c.expr(m, off)?
                    ),
                ),
                S::SliceTake {
                    dst,
                    slice,
                    len,
                    writable: false,
                    ..
                } => (
                    dst,
                    "←",
                    format!(
                        "first{} {} {}",
                        self.width(*slice),
                        c.read(*slice)?,
                        c.expr(m, len)?
                    ),
                ),
                S::Call {
                    dst: Some(dst),
                    callee,
                    args,
                    is_try: false,
                    on_err_drops,
                    span,
                    ..
                } if on_err_drops.is_empty() => {
                    c.line(pad, format!("-- call {}..{}", span.start, span.end));
                    (
                        dst,
                        "←",
                        self.call(
                            c,
                            self.index,
                            m.func(*callee),
                            args,
                            observes(*dst),
                            [span.start, span.end],
                        )?,
                    )
                }
                S::BuiltinCall {
                    dst: Some(dst),
                    name,
                    args,
                    on_err_drops,
                    span,
                    ..
                } if on_err_drops.is_empty() => {
                    let key = name
                        .strip_prefix("__modcall_")
                        .ok_or("unsupported builtin")?;
                    let mut choices = m.imported_fns.iter().filter(|i| i.name == key);
                    let import = choices.next().ok_or("missing import")?;
                    if choices.next().is_some() {
                        return Err("ambiguous import".into());
                    }
                    let index = self.ex.module(&import.module)?;
                    let provider = self.ex.modules[index];
                    if self.f.locals[dst.0 as usize].ty != import.ret_ty {
                        return Err("import result slot mismatch".into());
                    }
                    let target = provider
                        .imported_target(import)
                        .or_else(|| provider.imported_word_product(m, import))
                        .ok_or("import signature or record layout mismatch")?;
                    c.line(pad, format!("-- import {}..{}", span.start, span.end));
                    (
                        dst,
                        "←",
                        self.call(
                            c,
                            index,
                            target,
                            args,
                            observes(*dst),
                            [span.start, span.end],
                        )?,
                    )
                }
                S::ForCounted {
                    iv,
                    start: E::Int(0, INDEX, _),
                    end: E::SliceLen { slice, .. },
                    invariants,
                    body,
                    ..
                } if self.f.locals[iv.0 as usize].ty == INDEX && self.schedule.is_none() => {
                    if !c.scope.insert(*iv) {
                        return Err("shadowed caller index".into());
                    }
                    c.line(pad, format!("let {} : Nat := 0", local(*iv)));
                    self.loop_body(c, pad, Test::Range(*iv, *slice), body, invariants)?;
                    c.scope.remove(iv);
                    c.writes.remove(iv);
                    continue;
                }
                S::While {
                    cond,
                    body,
                    guard_len: 0,
                    decreases: None,
                    invariants,
                    ..
                } => {
                    self.loop_body(c, pad, Test::While(cond), body, invariants)?;
                    continue;
                }
                S::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let test = c.expr(m, cond)?;
                    let mut yes = c.nested();
                    let mut no = c.nested();
                    let deeper = format!("{pad}  ");
                    if returning
                        && matches!(then_body.last(), Some(S::Return { .. }))
                        && else_body.is_empty()
                    {
                        self.statements(&mut yes, then_body, &deeper, true)?;
                        self.statements(&mut no, &ss[position + 1..], &deeper, true)?;
                        c.line(
                            pad,
                            format!("if {test} then do\n{}{pad}else do\n{}", yes.text, no.text),
                        );
                        return Ok(());
                    }
                    self.statements(&mut yes, then_body, &deeper, false)?;
                    self.statements(&mut no, else_body, &deeper, false)?;
                    let ids = yes
                        .writes
                        .union(&no.writes)
                        .filter(|id| c.scope.contains(id))
                        .copied()
                        .collect::<Vec<_>>();
                    let join = slots(&ids);
                    c.join(&yes);
                    c.join(&no);
                    c.reads.extend(ids);
                    c.line(pad,format!("let {join} ← if {test} then do\n{}{deeper}pure {join}\n{pad}else do\n{}{deeper}pure {join}",yes.text,no.text));
                    continue;
                }
                S::Return { value: Some(e), .. } if returning && position + 1 == ss.len() => {
                    let value = c.expr(m, e)?;
                    c.line(pad, format!("pure {value}"));
                    return Ok(());
                }
                _ => {
                    return Err(format!(
                        "unsupported statement in {} at {}",
                        self.f.name, position
                    ));
                }
            };
            c.scope.insert(*id);
            let ty = shape(m, self.f.locals[id.0 as usize].ty)?;
            c.line(pad, format!("let {} : {ty} {op} {term}", local(*id)));
        }
        if returning {
            return Err("missing caller return".into());
        }
        Ok(())
    }

    fn loop_body(
        &mut self,
        c: &mut Code,
        pad: &str,
        cond: Test<'_>,
        body: &[S],
        invariants: &[E],
    ) -> Result<()> {
        let mut step = c.nested();
        let test = match cond {
            Test::While(e) => step.expr(self.m, e)?,
            Test::Range(i, xs) => {
                format!("(decide ({} < {}.length))", step.read(i)?, step.read(xs)?)
            }
        };
        for inv in invariants {
            let p = step.expr(self.m, inv)?;
            step.line("    ", format!("requireTrue {p}"));
        }
        let outer = self.schedule.map(|_| std::mem::take(&mut self.ex.used));
        self.statements(&mut step, body, "    ", false)?;
        if let Test::Range(i, xs) = cond {
            // Counted bounds are evaluated once. Only re-read a stable
            // length, and advance under i < length < 2^32.
            if step.writes.contains(&i) || step.writes.contains(&xs) {
                return Err("changing caller range".into());
            }
            step.writes.insert(i);
            let v = local(i);
            step.line("    ", format!("let {v} := {v} + 1"));
        }
        if let (Some(plan), Some(old)) = (self.schedule, outer) {
            let bound = self.ex.table.iter().any(|(&(index, id), binding)| {
                let Some(b) = binding else { return false };
                let m = self.ex.modules[index];
                self.ex.used.packets.contains(&b.slot)
                    && m.functions
                        .iter()
                        .any(|f| f.id.0 == id && format!("{}.{}", m.name, f.name) == plan.provider)
            });
            if !bound {
                return Err("--unroll-loop provider must be used by the scheduled turn".into());
            }
            self.ex.used.include(&old);
        }
        let ids = step
            .writes
            .intersection(&c.scope)
            .copied()
            .collect::<Vec<_>>();
        let carried = slots(&ids);
        let shape = if ids.is_empty() {
            "Unit".into()
        } else {
            ids.iter()
                .map(|id| shape(self.m, self.f.locals[id.0 as usize].ty).map(|s| format!("({s})")))
                .collect::<Result<Vec<_>>>()?
                .join(" × ")
        };
        let captures = step
            .reads
            .intersection(&c.scope)
            .filter(|id| !step.writes.contains(id))
            .copied()
            .collect::<Vec<_>>();
        c.join(&step);
        c.reads.extend(ids);
        let name = format!("{}_turn{}", self.name, self.next);
        self.ex.used.definitions.insert(name.clone());
        self.next += 1;
        let params = binders(self.m, self.f, &captures)?;
        let args = captures
            .into_iter()
            .map(|id| format!(" {}", local(id)))
            .collect::<String>();
        if let Some(plan) = self.schedule {
            let groups = format!(
                "(({} - {}) / {})",
                local(plan.end),
                local(plan.cursor),
                plan.stride * plan.width
            );
            let walk = if plan.split.is_some() {
                writeln!(
                    self.ex.script,
                    "set_option linter.unusedSimpArgs false in
theorem additive (run : Dispatch) (fuel : Nat){params} :
    Schedule.Additive ({name} run fuel{args}) := by
  intro a i
  have z : ∀ x : Word, (0 : Word) + x = x := by intro x; simp
  simp only [{name}, Schedule.plusWord, Option.bind_eq_bind, Option.pure_def, Option.map_bind,
    Option.map_some, Option.map_none, z, apply_ite, Function.comp_def]
theorem split_turn (run : Dispatch) (fuel : Nat){params} (groups : Nat) :
    Schedule.splitRun {} groups ({name} run fuel{args}) = iterate ({name} run fuel{args}) :=
  Schedule.split_eq _ _ _ (additive run fuel{args})",
                    plan.width
                )
                .unwrap();
                writeln!(
                    self.ex.script,
                    "theorem schedule_trace (run : Dispatch) (fuel : Nat){params}
    {{R : Type}} (watch : Schedule.Watch Schedule.State R) (groups : Nat) :
    Schedule.lanes ({name} run fuel{args}) watch {} groups =
      fun f q => Schedule.single ({name} run fuel{args}) watch f (Schedule.project q) :=
  Schedule.project_groups _ watch (additive run fuel{args}) _ _",
                    plan.width
                )
                .unwrap();
                "splitRun"
            } else {
                writeln!(self.ex.script, "theorem schedule_trace (run : Dispatch) (fuel : Nat){params}
    {{R : Type}} (watch : Schedule.Watch ({shape}) R) (groups : Nat) :
    Schedule.batches ({name} run fuel{args}) watch {} groups = Schedule.single ({name} run fuel{args}) watch :=
  Schedule.trace _ _ _ _", plan.width).unwrap();
                "grouped"
            };
            c.line(pad, format!("let {carried} ← Schedule.{walk} {} {groups} ({name} run fuel{args}) fuel {carried}",plan.width));
            return Ok(());
        }
        let env = if self.ex.opening.is_some() {
            "Calls"
        } else {
            "Dispatch"
        };
        writeln!(self.ex.script,
            "def {name} (run : {env}) (fuel : Nat){params} (state : {shape}) : Option (Option ({shape})) := do\n  let {carried} := state\n  if {test} then do\n{}    pure (some {carried})\n  else pure none", step.text).unwrap();
        c.line(
            pad,
            format!("let {carried} ← iterate ({name} run fuel{args}) fuel {carried}"),
        );
        Ok(())
    }
}

// A view at a public boundary must fit the K length type even
// when its implementation reads only a fixed-size prefix.
pub(super) fn domain(f: &IrFunction) -> String {
    let mut guards = String::new();
    for &id in &f.params {
        let v = local(id);
        let n = match f.locals[id.0 as usize].ty {
            VIEW | VIEW32 => format!("{v}.length"),
            INDEX => v,
            _ => continue,
        };
        writeln!(guards, "  requireTrue (decide ({n} < 2^32))").unwrap();
    }
    guards
}

pub(super) fn emit<'a>(
    ex: &mut Export<'a>,
    index: usize,
    m: &'a IrModule,
    f: &'a IrFunction,
    name: &str,
    schedule: Option<&schedule::LoopSchedule>,
) -> Result<String> {
    ex.used.definitions.insert(name.to_owned());
    let mut c = Code::default();
    c.scope.extend(&f.params);
    c.text = domain(f);
    for req in &f.requires {
        let p = c.expr(m, req)?;
        c.line("  ", format!("requireTrue {p}"));
    }
    let mut emitter = Body {
        ex,
        schedule,
        index,
        m,
        f,
        name,
        next: 0,
    };
    emitter.statements(&mut c, &f.body, "  ", true)?;
    if schedule.is_some() && emitter.next != 1 {
        return Err("--unroll-loop needs one modeled step".into());
    }
    Ok(c.text)
}
