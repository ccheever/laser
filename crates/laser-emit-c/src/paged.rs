//! Private, checked host trial for a directory of blocks of 256 initialized records.
//! @ref LLP 0034.000#where-this-grows — lend one closed provider per call.
//! No ordinary ABI, cached object, allocator, or alternate storage inside a call.
use crate::emit::{CEmitter, EmitOptions};
use laser_ir::*;
use laser_syntax::ParamMode;

pub(crate) const VIEW: &str = r#"
typedef struct { uint8_t *data; size_t capacity; } LaserPageBlock;
typedef struct { const LaserPageBlock *blocks; uint32_t len; } LaserPageView;
static LASER_ALWAYS_INLINE uint8_t *laser_page_slot(const LaserPageView *view, uint32_t i, size_t stride) {
    return view->blocks[i >> 8].data + (i & 255u) * stride;
}
"#;

// @ref LLP 0035.000#combined-owner — check the actual operand at every
// access, including through helpers. A scalar declaration alone doesn't
// establish that the destination of a store is writable.
fn borrow(f: &IrFunction, id: LocalId, write: bool) -> Option<ScalarTy> {
    let l = f.locals.get(id.0 as usize)?;
    let Ty::Slice { elem, writable } = l.ty else {
        return None;
    };
    if !l.is_param
        || l.id != id
        || l.is_mut != writable
        || !f.params.contains(&id)
        || !crate::owner::slice_parameter(elem, writable, l.mode, true)
        || (write && !writable)
    {
        return None;
    }
    Some(elem)
}

// @ref LLP 0034.005#temporary-arrays-in-paged-owners — an inline array
// stays in its caller. It never becomes a page, a slice or a host message.
fn scratch(f: &IrFunction, id: LocalId, write: bool) -> Option<ScalarTy> {
    let l = f.locals.get(id.0 as usize)?;
    let Ty::FixedArray { elem, len } = l.ty else {
        return None;
    };
    if l.id != id
        || elem == ScalarTy::Unit
        || len == 0
        || l.is_project
        || l.is_param != f.params.contains(&id)
        || (write && !l.is_mut)
    {
        return None;
    }
    match (l.is_param, l.mode) {
        (false, ParamMode::In) => Some(elem),
        (true, ParamMode::In) if !l.is_mut => Some(elem),
        (true, ParamMode::InOut) if l.is_mut => Some(elem),
        _ => None,
    }
}

fn fixed(ty: Ty) -> bool {
    matches!(ty, Ty::FixedArray { .. })
}

// Check nested values too. Only the explicit cases for initialization,
// indexing and private calls may consume an array in this closed subset.
fn ordinary(f: &IrFunction, id: LocalId) -> bool {
    f.locals
        .get(id.0 as usize)
        .is_some_and(|l| l.id == id && !fixed(l.ty))
}

fn value_ok(f: &IrFunction, v: &PureExpr) -> bool {
    use PureExpr::*;
    !fixed(v.ty())
        && match v {
            Local(id, ty, _) => ordinary(f, *id) && f.locals[id.0 as usize].ty == *ty,
            SliceLen { slice: id, .. } | ContainerLen { container: id, .. } => ordinary(f, *id),
            FieldGet { base: x, .. } | Cast { expr: x, .. } | Unary { expr: x, .. } => {
                value_ok(f, x)
            }
            Binary { lhs, rhs, .. } => value_ok(f, lhs) && value_ok(f, rhs),
            RecordLit { fields, .. } => fields.iter().all(|x| value_ok(f, x)),
            Int(..) | Float(..) | Bool(..) | Byte(..) | ByteStr(..) | RomRef { .. } => true,
            _ => false,
        }
}

fn indexed_arguments(
    m: &IrModule,
    f: &IrFunction,
    live: &[LocalId],
    callee: FnId,
    args: &[(ParamMode, PureExpr)],
) -> bool {
    let Some(target) = m.functions.get(callee.0 as usize) else {
        return false;
    };
    let indexed_ty = |ty| matches!(ty, Ty::FixedArray { .. } | Ty::Slice { .. });
    let mut uses = std::collections::HashMap::new();
    target.params.len() == args.len()
        && target.params.iter().zip(args).all(|(id, (mode, arg))| {
            let Some(param) = target.locals.get(id.0 as usize) else {
                return false;
            };
            let PureExpr::Local(actual, ty, _) = arg else {
                return !indexed_ty(param.ty) && !indexed_ty(arg.ty()) && value_ok(f, arg);
            };
            let Some(local) = f.locals.get(actual.0 as usize) else {
                return false;
            };
            if !indexed_ty(param.ty) && !indexed_ty(*ty) && !indexed_ty(local.ty) {
                return value_ok(f, arg);
            }
            // Two shared arguments can coincide. Neither may alias an edit.
            let edit = *mode == ParamMode::InOut;
            if *mode != param.mode
                || local.ty != *ty
                || uses
                    .insert(*actual, edit)
                    .is_some_and(|prior| edit || prior)
            {
                return false;
            }
            match param.ty {
                Ty::FixedArray { .. } => {
                    live.contains(actual)
                        && *ty == param.ty
                        && scratch(target, *id, edit).is_some()
                        && scratch(f, *actual, edit).is_some()
                }
                // @ref LLP 0035.001#borrowed-rows — lend a writable slice
                // read-only using the ordinary emitter's descriptor conversion.
                Ty::Slice { elem, writable } => {
                    param.ty.consistent_with(*ty)
                        && borrow(target, *id, writable) == Some(elem)
                        && borrow(f, *actual, writable) == Some(elem)
                }
                _ => false,
            }
        })
}

fn admitted(
    m: &IrModule,
    f: &IrFunction,
    body: &[IrStmt],
    ctor: Option<FnId>,
    mut live: Vec<LocalId>,
) -> bool {
    let result = |id: LocalId| {
        f.locals
            .get(id.0 as usize)
            .filter(|l| l.id == id && !l.is_param)
            .map(|l| l.ty)
    };
    let value_ok = |v| value_ok(f, v);
    let ordinary = |id: &LocalId| ordinary(f, *id);
    let indexed = |live: &[LocalId], id, write| {
        borrow(f, id, write).or_else(|| scratch(f, id, write).filter(|_| live.contains(&id)))
    };
    body.iter().all(|s| match s {
        IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
            let Some(l) = f.locals.get(dst.0 as usize) else {
                return false;
            };
            if fixed(l.ty) {
                if ctor.is_none()
                    || l.is_param
                    || l.id != *dst
                    || !matches!(value, PureExpr::FixedZero { .. })
                    || value.ty() != l.ty
                {
                    return false;
                }
                if matches!(s, IrStmt::Let { .. }) && !live.contains(dst) {
                    live.push(*dst);
                    return true;
                }
                return matches!(s, IrStmt::Assign { .. }) && l.is_mut && live.contains(dst);
            }
            // Slice identity is stable for the whole call. Rebinding would
            // invalidate the disjointness check on helper arguments.
            !matches!(l.ty, Ty::Slice { .. }) && value_ok(value)
        }
        IrStmt::Return { value, .. } => value.as_ref().is_none_or(value_ok),
        IrStmt::FieldAssign { base, value, .. } => ordinary(base) && value_ok(value),
        IrStmt::ArenaGet {
            arena, dst, index, ..
        } => ordinary(arena) && ordinary(dst) && value_ok(index),
        IrStmt::ArenaSet {
            arena,
            index,
            value,
            ..
        } => ordinary(arena) && value_ok(index) && value_ok(value),
        IrStmt::Break(_) | IrStmt::Continue(_) => true,
        IrStmt::SliceReadLe {
            dst,
            slice,
            index,
            width,
            signed,
            ..
        } => {
            let ty = match (*width, *signed) {
                (2 | 4, false) => ScalarTy::U32,
                (2 | 4, true) => ScalarTy::I32,
                (8, false) => ScalarTy::U64,
                _ => return false,
            };
            ctor.is_some()
                && value_ok(index)
                && borrow(f, *slice, false) == Some(ScalarTy::U8)
                && result(*dst) == Some(Ty::Scalar(ty))
        }
        IrStmt::SliceLoad {
            slice, dst, index, ..
        } => {
            ctor.is_some()
                && index.ty() == Ty::Scalar(ScalarTy::U32)
                && value_ok(index)
                && indexed(&live, *slice, false)
                    .is_some_and(|elem| result(*dst) == Some(Ty::Scalar(elem)))
        }
        IrStmt::SliceStore {
            slice,
            value,
            index,
            ..
        } => {
            ctor.is_some()
                && index.ty() == Ty::Scalar(ScalarTy::U32)
                && value_ok(index)
                && value_ok(value)
                && indexed(&live, *slice, true).is_some_and(|elem| value.ty() == Ty::Scalar(elem))
        }
        IrStmt::ArenaPush {
            dst, arena, value, ..
        } => {
            ctor.is_some()
                && ordinary(arena)
                && dst.as_ref().is_none_or(ordinary)
                && value_ok(value)
        }
        IrStmt::ArenaPop { dst, arena, .. } => ctor.is_some() && ordinary(arena) && ordinary(dst),
        IrStmt::Call {
            dst,
            callee,
            args,
            on_err_drops,
            ..
        } => {
            Some(*callee) != ctor
                && dst.as_ref().is_none_or(ordinary)
                && on_err_drops.is_empty()
                && (ctor.is_none() || indexed_arguments(m, f, &live, *callee, args))
        }
        IrStmt::BuiltinCall {
            dst,
            name,
            args,
            on_err_drops,
            ..
        } => {
            dst.as_ref().is_none_or(ordinary)
                && on_err_drops.is_empty()
                && lookup_pure_builtin(name).is_some()
                && args.iter().all(|(_, v)| value_ok(v))
        }
        // Each arm sees only declarations that dominate its entry.
        IrStmt::If {
            cond,
            then_body,
            else_body,
            ..
        } => {
            value_ok(cond)
                && admitted(m, f, then_body, ctor, live.clone())
                && admitted(m, f, else_body, ctor, live.clone())
        }
        IrStmt::ForCounted {
            iv,
            start,
            end,
            body,
            ..
        } => {
            ordinary(iv)
                && value_ok(start)
                && value_ok(end)
                && admitted(m, f, body, ctor, live.clone())
        }
        IrStmt::While { cond, body, .. } => {
            value_ok(cond) && admitted(m, f, body, ctor, live.clone())
        }
        _ => false,
    })
}

/// Emit a private C header. The host lends ceil(len/256) live, disjoint
/// blocks, exclusively for edits. Each holds 256 records, except that the
/// last may end at the logical length. No address may escape.
/// The only admitted arena operations are length and checked indexed access.
/// This experiment retains all dynamic checks, including proven ones.
pub fn emit_checked_pages(module: &IrModule) -> Result<String, String> {
    check(module, None)?;
    let mut e = CEmitter::new(
        module,
        EmitOptions {
            header_inline: true,
            force_all_checks: true,
            symbol_prefix: "laser_paged_".into(),
            ..Default::default()
        },
    );
    e.paged = true;
    e.emit_c_unit();
    Ok(e.c)
}

pub(crate) fn check(module: &IrModule, ctor: Option<FnId>) -> Result<(), String> {
    if module.has_errors()
        || !module.externs.is_empty()
        || !module.imported_fns.is_empty()
        || !module.imported_roms.is_empty()
    {
        return Err("page trial needs a checked, self-contained module".into());
    }
    // @ref LLP 0034.005#paged-numeric-rows — no independent allocation
    // or borrowed field may be copied into a page.
    let mut numeric = vec![None; module.records.len()];
    let mut plain = |ty| match ty {
        Ty::Scalar(_) => true,
        Ty::Record(id) if ctor.is_some() => {
            crate::owner::numeric_row(id, module, &mut numeric).is_ok()
        }
        Ty::Record(id) => {
            module.record(id).size > 0
                && module
                    .record(id)
                    .fields
                    .iter()
                    .all(|f| matches!(f.ty, Ty::Scalar(_)))
        }
        _ => false,
    };
    let mut seen = false;
    for f in &module.functions {
        if ctor.is_some() && f.export_abi {
            return Err("paged owners have a private ABI".into());
        }
        if Some(f.id) == ctor {
            // The owner constructor has a separate straight-line admission check.
            for l in &f.locals {
                match l.ty {
                    Ty::Arena(id) if plain(Ty::Record(id)) => seen = true,
                    // Only arena elements can contain nested records.
                    Ty::Record(id)
                        if plain(l.ty)
                            && module
                                .record(id)
                                .fields
                                .iter()
                                .any(|f| matches!(f.ty, Ty::Record(_))) =>
                    {
                        return Err(format!("nested persistent field {} needs an arena", l.name));
                    }
                    ty if plain(ty) => (),
                    _ => {
                        return Err(
                            "paged owners support private numeric records and their arenas".into(),
                        );
                    }
                }
            }
            continue;
        }
        if !plain(f.ret_ty)
            || !admitted(module, f, &f.body, ctor, f.params.clone())
            || f.name.starts_with("test_")
        {
            return Err(format!("unsupported function {} in page trial", f.name));
        }
        // Limit declared temporary storage, including helper formals. This
        // does not estimate compiler spills or the stack of an entire call tree.
        const SCRATCH_LIMIT: u32 = 4096;
        let mut remaining = SCRATCH_LIMIT;
        for (i, l) in f.locals.iter().enumerate() {
            if ctor.is_some()
                && let Ty::FixedArray { elem, len } = l.ty
            {
                if l.id.0 as usize != i || scratch(f, l.id, false).is_none() {
                    return Err(format!(
                        "unsupported temporary array {} in {}",
                        l.name, f.name
                    ));
                }
                remaining = remaining
                    .checked_sub(elem.size_align().0.saturating_mul(len))
                    .ok_or_else(|| {
                        format!(
                            "paged temporary arrays exceed {SCRATCH_LIMIT} bytes in {}",
                            f.name
                        )
                    })?;
                continue;
            }
            if ctor.is_some() && matches!(l.ty, Ty::Slice { .. }) {
                if borrow(f, l.id, false).is_none() {
                    return Err(format!("unsupported slice {} in {}", l.name, f.name));
                }
                continue;
            }
            if let Ty::Arena(id) = l.ty {
                if l.is_param
                    && matches!(l.mode, ParamMode::In | ParamMode::InOut)
                    && plain(Ty::Record(id))
                {
                    if ctor.is_none() {
                        seen = true;
                    }
                    continue;
                }
            }
            if !plain(l.ty) {
                return Err(format!(
                    "expected a value or borrowed record arena in {}",
                    f.name
                ));
            }
        }
    }
    if !seen {
        return Err("no borrowed record arena".into());
    }
    Ok(())
}

// A projection may assign local temporaries. Only admit calls through
// read-only formals so no alias of another receiver field can be edited.
pub(crate) fn read_only(m: &IrModule, f: &IrFunction, body: &[IrStmt]) -> bool {
    let local = |id: &LocalId| !f.locals[id.0 as usize].is_param;
    body.iter().all(|s| match s {
        IrStmt::Let { dst, .. } | IrStmt::Assign { dst, .. } | IrStmt::ArenaGet { dst, .. } => {
            local(dst)
        }
        IrStmt::SliceLoad { dst, slice, .. } | IrStmt::SliceReadLe { dst, slice, .. } => {
            local(dst) && f.locals[slice.0 as usize].mode == ParamMode::In
        }
        IrStmt::FieldAssign { base, .. } => local(base),
        IrStmt::If {
            then_body,
            else_body,
            ..
        } => read_only(m, f, then_body) && read_only(m, f, else_body),
        IrStmt::ForCounted { iv, body, .. } => local(iv) && read_only(m, f, body),
        IrStmt::While { body, .. } => read_only(m, f, body),
        IrStmt::Call {
            callee, dst, args, ..
        } => {
            let target = m.func(*callee);
            dst.as_ref().is_none_or(local)
                && args.iter().all(|(mode, _)| *mode == ParamMode::In)
                && target
                    .params
                    .iter()
                    .all(|id| target.locals[id.0 as usize].mode == ParamMode::In)
        }
        IrStmt::BuiltinCall { dst, name, .. } => {
            dst.as_ref().is_none_or(local) && lookup_pure_builtin(name).is_some()
        }
        IrStmt::Return { .. } | IrStmt::Break(_) | IrStmt::Continue(_) => true,
        _ => false,
    })
}

pub(crate) fn host_bindings(fields: &[(usize, &str)]) -> (String, String) {
    use std::fmt::Write;
    let mut counts = String::new();
    let (mut names, mut cases, mut steps) = (String::new(), String::new(), String::new());
    for &(i, field) in fields {
        writeln!(counts, "    n += laser_page_count(&slot->f{i});").unwrap();
        writeln!(names, "            {field:?} => {i},").unwrap();
        writeln!(cases, "        case {i}: a = &slot->f{i}; break;").unwrap();
        writeln!(
            steps,
            "    if (slot->f{i}.len) {{ laser_page_release(&slot->f{i}); return true; }}"
        )
        .unwrap();
    }
    (
        include_str!("pages_host.c.in")
            .replace("$CASES", &cases)
            .replace("$COUNTS", &counts)
            .replace("$STEPS", &steps),
        include_str!("pages.rs.in").replace("$NAMES", &names),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile(body: &str) -> IrModule {
        let k = format!(
            "record Item:\n\tx: u32\n\n@export_abi\npub fn change(edit a: Arena[Item], i: u32) -> bool:\n\tfacets no_gc, fuel\n{body}\n"
        );
        let m = elaborate_source("loan", &laser_syntax::compact::lower(&k).unwrap());
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        m
    }

    #[test]
    fn page_loan_rejects_mutation_of_the_descriptor_even_in_nested_code() {
        for body in [
            "\tif i!=0:\n\t\ta.clear()\n\treturn true",
            "\treturn a.push(Item(x: i))",
            "\treturn a.pop()",
            "\treturn a.fill(i, Item(x: i))",
        ] {
            assert!(emit_checked_pages(&compile(body)).is_err());
        }
    }

    #[test]
    fn standalone_loan_still_rejects_extra_buffers() {
        let temp = compile("\tvar tmp: FixedArray[u32, 6]=fixed_new()\n\ttmp[0]=i\n\treturn true");
        assert!(emit_checked_pages(&temp).is_err());
        let src = "record Item:\n\tx: u32\n@export_abi\npub fn get(a: Arena[Item], b: Slice[u32]) -> u32:\n\tlet v=a.at(0)\n\treturn v.x+b[0]\n";
        let m = elaborate_source("loan", &laser_syntax::compact::lower(src).unwrap());
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let err = emit_checked_pages(&m).unwrap_err();
        assert!(err.contains("unsupported function get"), "{err}");
    }

    #[test]
    fn page_loan_preserves_checks_and_never_hoists_a_contiguous_base() {
        let m = compile("\tfor j in 0..<i:\n\t\tlet v=a.at(j)\n\t\ta[j]=v\n\treturn true");
        let s = emit_checked_pages(&m).unwrap();
        let code = s.split("uint32_t laser_paged_change(").last().unwrap();
        assert_eq!(code.matches("laser_page_slot(").count(), 2);
        assert!(code.matches("LASER_TRAP_BOUNDS").count() >= 2);
        assert!(!code.contains("laser_arena_buf"));
        let ordinary = crate::emit_module(&m, EmitOptions::default());
        assert!(!ordinary.c_source.contains("LaserPageView"));
    }
}
