//! @ref LLP 0049.014.003#revision — the only callable operation
//! is the checked parent in the exact prefix of this question.
use super::super::U64;
use super::{
    BOOL, IrFunction, IrStmt, ParamMode, PureExpr, Region, Result, ScalarTy, Ty, U32, condition,
    expr, instructions,
};
use laser_ir::{IrModule, LocalId, ProgramIr};
use laser_syntax::{BinOp, UnaryOp};
use std::collections::BTreeSet;
use std::fmt::Write;

const MODEL: &str = include_str!("../../../../../../lean/LaserCheck/LaserCheck/EditClient.lean");

pub(super) struct Context<'a> {
    client: &'a IrFunction,
    parent: Target<'a>,
    earlier: &'a [Target<'a>],
    module: &'a IrModule,
    project: bool,
    opening: bool,
    sites: Vec<String>,
    ids: Vec<(u32, u32, u32, u32)>,
    dependencies: BTreeSet<usize>,
    slot: usize,
    loops: Vec<String>,
}

impl Context<'_> {
    pub(super) fn name_loop(&mut self, inv: &str, body: &str) -> String {
        let name = format!("client{}Loop{}", self.slot, self.loops.len());
        self.loops.push(format!(
            "def {name}Steps (_hook : K.Hook) (_fuel : Nat) : List K.Cmd := [{body}]\n\
             def {name} (_hook : K.Hook) (_fuel : Nat) : K.Cmd := (K.check {inv} (K.seq ({name}Steps _hook _fuel)))"
        ));
        format!("({name} _hook _fuel)")
    }

    // A missing slot must never be mistaken for a read-only slice.
    pub(super) fn view(&self, i: LocalId) -> Option<bool> {
        match self.client.locals.get(i.0 as usize)?.ty {
            Ty::Slice {
                elem: ScalarTy::U32,
                writable,
            } => Some(writable),
            _ => None,
        }
    }
}

pub(super) fn number(e: &PureExpr) -> Result<String> {
    match e {
        PureExpr::Int(n, U64, _) if u64::try_from(*n).is_ok() => Ok(format!("(K.lit {n})")),
        PureExpr::Cast {
            expr: x,
            to: ScalarTy::U64,
            sign_ext_bits: 0,
            ..
        } if x.ty() == U32 => expr(x),
        PureExpr::Binary {
            op: BinOp::WrapMul,
            lhs,
            rhs,
            ty: U64,
            ..
        } => Ok(format!("(K.wideTimes {} {})", number(lhs)?, number(rhs)?)),
        _ => expr(e),
    }
}

pub(super) fn flag(e: &PureExpr) -> Result<String> {
    match e {
        PureExpr::Local(i, BOOL, _) => Ok(format!("(K.flag {})", i.0)),
        PureExpr::Unary {
            op: UnaryOp::Not,
            expr,
            ty: BOOL,
            ..
        } => Ok(format!("(K.invert {})", condition(expr, true)?)),
        _ => Err("unsupported client predicate".into()),
    }
}

pub(super) fn specific(s: &IrStmt) -> bool {
    use IrStmt::*;
    match s {
        Let { value, .. } | Assign { value, .. } => value.ty() != U32,
        Return { value: Some(v), .. } => v.ty() == U64,
        SliceTail { .. } | SliceTake { .. } | Call { .. } | BuiltinCall { .. } => true,
        _ => false,
    }
}

pub(super) fn statement(ctx: &mut Context<'_>, s: &IrStmt) -> Result<String> {
    use IrStmt::*;
    match s {
        Let { dst, value, .. } | Assign { dst, value, .. } if value.ty() == BOOL => {
            Ok(format!("K.putFlag {} {}", dst.0, condition(value, true)?))
        }
        Let {
            dst,
            value:
                PureExpr::Local(
                    i,
                    Ty::Slice {
                        elem: ScalarTy::U32,
                        writable,
                    },
                    _,
                ),
            ..
        } if ctx.view(*dst) == Some(*writable) && ctx.view(*i) == Some(*writable) => {
            Ok(format!("K.aliasView {} {}", dst.0, i.0))
        }
        Return { value: Some(v), .. } => Ok(format!("K.ret {}", number(v)?)),
        SliceTail {
            dst,
            slice,
            off: n,
            writable,
            ..
        }
        | SliceTake {
            dst,
            slice,
            len: n,
            writable,
            ..
        } if ctx.view(*dst) == Some(*writable)
            && ctx.view(*slice).is_some_and(|edit| !*writable || edit) =>
        {
            Ok(format!(
                "K.part {} {} {} {}",
                matches!(s, SliceTail { .. }),
                dst.0,
                slice.0,
                expr(n)?
            ))
        }
        Call {
            dst: Some(dst),
            callee,
            args,
            is_try: false,
            on_err_drops,
            span,
            ..
        } if !ctx.project && on_err_drops.is_empty() => {
            let target = ctx
                .earlier
                .iter()
                .copied()
                .chain([ctx.parent])
                .find(|(_, f)| f.id == *callee)
                .ok_or("unsupported client command or callee. List dependencies first")?;
            ctx.call(target, *dst, args, (span.start, span.end))
        }
        BuiltinCall {
            dst: Some(dst),
            name,
            args,
            on_err_drops,
            span,
            ..
        } if ctx.project && on_err_drops.is_empty() => {
            let key = name
                .strip_prefix("__modcall_")
                .ok_or("expected an imported call")?;
            let mut imports = ctx.module.imported_fns.iter().filter(|m| m.name == key);
            let import = imports.next().ok_or("missing client import")?;
            if imports.next().is_some() {
                return Err("ambiguous client import".into());
            }
            let target = ctx
                .earlier
                .iter()
                .copied()
                .chain([ctx.parent])
                .find(|(m, f)| {
                    m.imported_target(import)
                        .is_some_and(|g| std::ptr::eq(g, *f))
                })
                .ok_or_else(|| {
                    format!(
                        "unbound import {}.{} in {}.{} at {}..{}",
                        import.module,
                        import.name,
                        ctx.module.name,
                        ctx.client.name,
                        span.start,
                        span.end
                    )
                })?;
            ctx.call(target, *dst, args, (span.start, span.end))
        }
        _ => Err("unsupported client command or callee".into()),
    }
}

// @ref LLP 0049.017.009.000#binding-boundary-after-review
// Identity is module-qualified. FnId alone is local to one IR module.
type Target<'a> = (&'a IrModule, &'a IrFunction);

impl<'a> Context<'a> {
    fn call(
        &mut self,
        (module, target): Target<'a>,
        dst: LocalId,
        args: &[(ParamMode, PureExpr)],
        span: (u32, u32),
    ) -> Result<String> {
        let nested = self
            .earlier
            .iter()
            .position(|(_, f)| std::ptr::eq(*f, target));
        if target.ret_ty != U32 {
            return Err("nested clients must return u32".into());
        }
        if args.len() != target.params.len()
            || self
                .client
                .locals
                .get(dst.0 as usize)
                .is_none_or(|l| l.ty != U32)
        {
            return Err("client call signature mismatch".into());
        }
        let mut slots = vec![];
        let mut views = vec![];
        let mut seen_views = std::collections::BTreeMap::new();
        for ((mode, arg), i) in args.iter().zip(&target.params) {
            let PureExpr::Local(j, ty, _) = arg else {
                return Err("client call needs local arguments".into());
            };
            let param = target
                .locals
                .get(i.0 as usize)
                .ok_or("invalid parameter slot")?;
            if self.project && matches!(ty, Ty::Slice { .. }) {
                let edit = *mode == ParamMode::InOut;
                if seen_views.insert(j.0, edit).is_some_and(|old| old || edit) {
                    return Err("aliased edit argument slot".into());
                }
            }
            if param.mode != *mode
                || param.ty != *ty
                || self
                    .client
                    .locals
                    .get(j.0 as usize)
                    .is_none_or(|l| l.ty != *ty)
            {
                return Err("client call mode mismatch".into());
            }
            let kind = match (*ty, *mode) {
                (U32, ParamMode::In) if nested.is_some() => "scalar",
                (
                    Ty::Slice {
                        elem: ScalarTy::U32,
                        writable: false,
                    },
                    ParamMode::In,
                ) => "read",
                (
                    Ty::Slice {
                        elem: ScalarTy::U32,
                        writable: true,
                    },
                    ParamMode::InOut,
                ) => "edit",
                _ => return Err("client call mode mismatch".into()),
            };
            slots.push(format!(".{kind} {}", j.0));
            views.push(j.0.to_string());
        }
        let order = if nested.is_some() {
            slots.join(", ")
        } else {
            views.join(", ")
        };
        let id = dst.0;
        if self.project {
            let n = self.sites.len();
            self.sites.push(format!(
                "⟨{:?}, {:?}, {:?}, {:?}, {id}, [{}]⟩",
                self.module.name.as_bytes(),
                self.client.name.as_bytes(),
                module.name.as_bytes(),
                target.name.as_bytes(),
                slots.join(", ")
            ));
            self.ids
                .push((self.client.id.0, span.0, span.1, target.id.0));
            if let Some(i) = nested {
                self.dependencies.insert(i);
            }
            if self.opening {
                return Ok(if nested.is_some() {
                    format!("openCall (_imports {n}) _fuel {id} [{order}]")
                } else {
                    format!("K.call (_hooks {n}) {id} [{order}]")
                });
            }
        }
        Ok(match nested {
            Some(slot) => format!("K.Client.enter client{slot} _hook _fuel {id} [{order}]"),
            None => format!("K.call _hook {id} [{order}]"),
        })
    }
}

impl Region<'_> {
    /// The extra clients remain portable. No source identifier or
    /// proof term from the request is interpolated in this output.
    pub fn client_value_input(&self, name: &str, clients: &str) -> Result<String> {
        let targets = clients
            .split(',')
            .map(|id| self.caller(id).map(|(f, _)| (self.module, f)))
            .collect::<Result<Vec<_>>>()?;
        self.emit_clients(name, &targets, false)
    }

    /// Resolve only imports to an earlier declared client or the actual
    /// checked parent. This exports data and no build permission.
    pub fn project_client_input(
        &self,
        program: &ProgramIr,
        name: &str,
        keys: &[&str],
    ) -> Result<String> {
        if program.has_errors()
            || !program.k_sources.contains_key(&self.module.name)
            || !program.modules.iter().any(|m| std::ptr::eq(m, self.module))
        {
            return Err("edit region and clients must belong to the same checked project".into());
        }
        let mut modules = std::collections::BTreeMap::new();
        for m in &program.modules {
            if modules.insert(m.name.as_str(), m).is_some() {
                return Err("ambiguous module".into());
            }
        }
        let mut targets = vec![];
        for &key in keys {
            let (module, func) = key.split_once('.').ok_or("expected module.function")?;
            let m = *modules
                .get(module)
                .ok_or_else(|| format!("missing module {module}"))?;
            let mut fs = m.functions.iter().filter(|f| f.name == func && f.is_pub);
            let f = fs
                .next()
                .ok_or_else(|| format!("missing public function {key}"))?;
            if fs.next().is_some() || !program.k_sources.contains_key(module) {
                return Err("expected unique public K client".into());
            }
            targets.push((m, f));
        }
        self.emit_clients(name, &targets, true)
    }

    fn emit_clients(&self, name: &str, targets: &[Target<'_>], project: bool) -> Result<String> {
        let mut unit = self.edit_parent(name, project)?;
        let caller = self.caller(name)?.0;
        unit.push('\n');
        if !project {
            unit.push_str(
                MODEL
                    .strip_prefix("import LaserCheck.EditOutcome\n")
                    .ok_or("client import")?,
            );
        }
        unit.push_str("\nnamespace Direct\nopen Laser.Edit\n");
        if project {
            unit.push_str(include_str!("open.lean"));
        }
        let mut reached = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for (slot, &(module, f)) in targets.iter().enumerate() {
            let params = crate::region::params(f)?;
            if !seen.insert((&module.name, &f.name))
                || std::ptr::eq(f, caller)
                || !matches!(f.ret_ty, U32 | U64)
                || !f.validated.is_empty()
                || params.len() != f.params.len()
                || !f.requires.is_empty()
                || !f.ensures.is_empty()
                || f.facets.fail_sum.is_some()
                || f.params.iter().enumerate().any(|(i, p)| p.0 as usize != i)
                || f.locals.iter().any(|l| {
                    !matches!(
                        l.ty,
                        U32 | BOOL
                            | Ty::Slice {
                                elem: ScalarTy::U32,
                                ..
                            }
                    )
                })
            {
                return Err("expected distinct K clients with plain u32 inputs and views".into());
            }
            let modes = params
                .iter()
                .zip(&f.params)
                .map(|(p, i)| {
                    if p.slice {
                        if p.edit { ".edit" } else { ".read" }
                    } else if f.locals[i.0 as usize].ty == U32 {
                        ".scalar"
                    } else {
                        ""
                    }
                })
                .collect::<Vec<_>>();
            if modes.contains(&"") {
                return Err("expected u32 client scalars".into());
            }
            let mut ctx = Context {
                client: f,
                parent: (self.module, caller),
                earlier: &targets[..slot],
                module,
                project,
                opening: false,
                sites: vec![],
                ids: vec![],
                dependencies: BTreeSet::new(),
                slot,
                loops: vec![],
            };
            let body = instructions(&f.body, usize::MAX, Some(&mut ctx))?;
            if project {
                if !ctx.loops.is_empty() || ctx.sites.is_empty() {
                    return Err("expected loop-free client with imported calls".into());
                }
                reached.extend(ctx.dependencies.iter().copied());
                let sites = std::mem::take(&mut ctx.sites);
                let ids = std::mem::take(&mut ctx.ids);
                ctx.opening = true;
                let open = instructions(&f.body, usize::MAX, Some(&mut ctx))?;
                if ctx.sites != sites || ctx.ids != ids {
                    return Err("open and closed call sites differ".into());
                }
                writeln!(unit,"def sites{slot} : List Site := [{}]\ndef ids{slot} : List (Nat × Nat × Nat × Nat) := {ids:?}", sites.join(", ")).unwrap();
                writeln!(unit,"def open{slot} (_hooks : Nat → K.Hook) (_imports : Nat → Operation) (_fuel : Nat) : List K.Cmd := [{}]",open.join(",\n    ")).unwrap();
            }
            for item in ctx.loops {
                writeln!(unit, "{item}").unwrap();
            }
            writeln!(
                unit,
                "def client{slot}Code (_hook : K.Hook) (_fuel : Nat) : List K.Cmd := [{}]",
                body.join(",\n    ")
            )
            .unwrap();
            writeln!(
                unit,
                "def client{slot} : K.Client trial caller := ⟨[{}],{},fun h n => K.seq (client{slot}Code h n)⟩",
                modes.join(", "),
                f.ret_ty == U64
            )
            .unwrap();
        }
        // Every dependency points strictly backwards. Every earlier
        // client must be used, hence reachable from the last one.
        if project && reached.len() + 1 != targets.len() {
            return Err("unused or missing client in imported call graph".into());
        }
        unit.push_str("end Direct");
        Ok(unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> ProgramIr {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/crossing/resume/modules/app.lsrk");
        laser_ir::load_k_program(&file).unwrap()
    }

    fn region(p: &ProgramIr) -> Region<'_> {
        let worker = p.modules.iter().find(|m| m.name == "worker").unwrap();
        Region::parse(
            worker,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../examples/crossing/resume/one.lsrm"
            )),
        )
        .unwrap()
    }

    #[test]
    fn read_subviews_need_real_slice_slots() {
        for tail in [false, true] {
            for source in [false, true] {
                let mut p = project();
                let m = p.modules.iter_mut().find(|m| m.name == "provider").unwrap();
                let f = m.functions.iter_mut().find(|f| f.name == "split").unwrap();
                let (dst, src) = f
                    .body
                    .iter_mut()
                    .find_map(|s| match s {
                        IrStmt::SliceTake {
                            dst,
                            slice,
                            writable: false,
                            ..
                        } if !tail => Some((dst, slice)),
                        IrStmt::SliceTail {
                            dst,
                            slice,
                            writable: false,
                            ..
                        } if tail => Some((dst, slice)),
                        _ => None,
                    })
                    .unwrap();
                if source {
                    *src = LocalId(u32::MAX);
                } else {
                    *dst = LocalId(2);
                }
                assert_eq!(
                    region(&p)
                        .project_client_input(&p, "checked", &["provider.split", "app.last"])
                        .unwrap_err(),
                    "unsupported client command or callee"
                );
            }
        }
    }

    #[test]
    fn edit_parent_requires_an_actual_result_slot() {
        for slot in [u32::MAX, 0] {
            let mut p = project();
            let worker = p.modules.iter_mut().find(|m| m.name == "worker").unwrap();
            let guard = worker
                .functions
                .iter_mut()
                .find(|f| f.name == "checked")
                .unwrap();
            let [
                ..,
                IrStmt::Call { dst: Some(dst), .. },
                IrStmt::Return {
                    value: Some(PureExpr::Local(ret, _, _)),
                    ..
                },
            ] = guard.body.as_mut_slice()
            else {
                panic!()
            };
            *dst = LocalId(slot);
            *ret = LocalId(slot);
            assert_eq!(
                region(&p)
                    .project_client_input(&p, "checked", &["provider.split", "app.last"])
                    .unwrap_err(),
                "wrong edit tail call or return"
            );
        }
    }

    #[test]
    fn project_rejects_mixed_graphs_and_malformed_calls() {
        let keys = ["provider.split", "app.last"];
        let base = project();
        let r = region(&base);
        assert!(r.project_client_input(&base, "checked", &keys).is_ok());
        assert!(
            r.project_client_input(&project(), "checked", &keys)
                .unwrap_err()
                .contains("same checked project")
        );
        for (change, expected) in [
            (0, "client call signature mismatch"),
            (1, "client call mode mismatch"),
            (2, "client call mode mismatch"),
            (3, "aliased edit argument slot"),
        ] {
            let mut p = project();
            let app = p.modules.iter_mut().find(|m| m.name == "app").unwrap();
            let body = &mut app
                .functions
                .iter_mut()
                .find(|f| f.name == "last")
                .unwrap()
                .body;
            let args = body
                .iter_mut()
                .find_map(|s| match s {
                    IrStmt::BuiltinCall { args, name, .. } if name.starts_with("__modcall_") => {
                        Some(args)
                    }
                    _ => None,
                })
                .unwrap();
            match change {
                0 => {
                    args.pop();
                }
                1 => args[1].0 = ParamMode::In,
                2 | 3 => {
                    let PureExpr::Local(ref mut i, ..) = args[1].1 else {
                        panic!()
                    };
                    *i = LocalId(if change == 2 { u32::MAX } else { 0 });
                }
                _ => unreachable!(),
            }
            assert_eq!(
                region(&p)
                    .project_client_input(&p, "checked", &keys)
                    .unwrap_err(),
                expected
            );
        }
    }
}
