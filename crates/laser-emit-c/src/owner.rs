//! Opt-in persistent K owners. The public boundary is a generated Rust module.
//! Private C entry points share the translation unit and the ordinary Beam ABI.
//! @ref LLP 0014#11-explicit-typedir-droplocal-compositional-linearity--self-contained-cancellation-consumers — transfer cleanup from the initializer to the slot.
use crate::{
    EmitOptions, EmittedBundle, ParamPassing, c_param_passing,
    emit::CEmitter,
    ffi::{assert_row_layout, c_ty, rust_abi_ty, scalar_tag},
    is_valid_symbol_prefix,
    names::{c_field, rust_field},
};
use laser_ir::*;
use laser_syntax::{ParamMode, compact::HostOwner};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

type Result<T> = std::result::Result<T, String>;

struct Field<'a> {
    local: &'a LocalDecl,
    shared: Option<u64>,
}

fn scalar(ty: Ty) -> bool {
    matches!(ty, Ty::Scalar(s) if s != ScalarTy::Unit)
}

// @ref LLP 0043.015.004#preserve-signed-words — the ordinary owner
// wrapper already represents i64 slices. Keep paged methods separate.
pub(crate) fn slice_parameter(
    elem: ScalarTy,
    writable: bool,
    mode: ParamMode,
    paged: bool,
) -> bool {
    (!paged || elem != ScalarTy::I64)
        && matches!(
            elem,
            ScalarTy::U8
                | ScalarTy::U32
                | ScalarTy::I32
                | ScalarTy::U64
                | ScalarTy::I64
                | ScalarTy::F32
                | ScalarTy::F64
        )
        && matches!(
            (mode, writable),
            (ParamMode::In, false) | (ParamMode::InOut, true)
        )
}

// @ref LLP 0043.032.000#revision-for-implementation — never widen
// the input boundary or erase an owner message's issuing route.
fn check_result(r: &RecordDef, owner: &HostOwner, m: &IrModule) -> Result<()> {
    let name = &r.name;
    if !name.starts_with(|c: char| c.is_ascii_uppercase())
        || !is_valid_symbol_prefix(name)
        || owner.records.contains(name)
        || (r.defining_mod.is_none() && !owner.local_records.contains(name))
        || m.records.iter().any(|other| other.id != r.id && other.name == *name)
        || m.sums.iter().any(|s| s.name == *name)
        || matches!(
            name.as_str(),
            "Self" | "Result" | "Ok" | "Err" | "Some" | "None" | "Option" | "Default"
                | "LaserError" | "LaserRawTag" | "LaserSlice" | "LaserMutSlice"
                | "Session" | "Error" | "Route" | "Arc" | "NonNull" | "Layout" | "Drop"
                | "PageStats" | "Retirement" | "Iterator"
        )
    {
        return Err(format!("reserved or ambiguous owner result name {name}"));
    }
    if r.ownership != OwnershipKind::Copy
        || !matches!(r.layout_kind, LayoutKind::Default | LayoutKind::ReprC)
        || r.fields.is_empty()
        || !r.fields.iter().all(|f| {
            matches!(
                f.ty,
                Ty::Scalar(
                    ScalarTy::Bool | ScalarTy::U8 | ScalarTy::U32 | ScalarTy::I32
                        | ScalarTy::U64 | ScalarTy::I64 | ScalarTy::F32 | ScalarTy::F64
                )
            )
        })
    {
        return Err(format!(
            "owner result {name} requires a nonempty plain Copy record of fixed-width scalar fields"
        ));
    }
    let mut c = BTreeSet::new();
    let mut rust = BTreeSet::new();
    for i in 0..r.fields.len() {
        if !c.insert(c_field(r, i)) || !rust.insert(rust_field(r, i)) {
            return Err(format!("ambiguous field names in owner result {name}"));
        }
    }
    check_row_layout(r, &m.records).map_err(|_| format!("invalid owner result layout for {name}"))
}

fn stored(ty: Ty, m: &IrModule) -> bool {
    match ty {
        Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Handle(_) => true,
        Ty::Pool(id) | Ty::Arena(id) | Ty::Record(id) => {
            let r = m.record(id);
            r.size > 0
                && r.align <= 8
                && r.fields
                    .iter()
                    .all(|f| scalar(f.ty) || matches!(f.ty, Ty::Handle(_)))
        }
        _ => scalar(ty),
    }
}

// @ref LLP 0034.005#nested-arena-values — the new private row case
// admits only scalar leaves. Copy alone also admits views and handles.
// Check each reachable layout once, children first. An explicit stack
// keeps the admission check independent of source nesting depth.
pub(crate) fn numeric_row(root: RecordId, m: &IrModule, seen: &mut [Option<bool>]) -> Result<()> {
    let mut work = vec![(root, false)];
    while let Some((id, finish)) = work.pop() {
        let i = id.0 as usize;
        let row = m
            .records
            .get(i)
            .filter(|r| r.id == id)
            .ok_or_else(|| format!("unknown arena record {i}"))?;
        if !finish {
            match seen[i] {
                Some(true) => continue,
                Some(false) => return Err(format!("cyclic arena record {}", row.name)),
                None => seen[i] = Some(false),
            }
            work.push((id, true));
            for field in &row.fields {
                match field.ty {
                    Ty::Record(inner) => work.push((inner, false)),
                    ty if scalar(ty) => {}
                    _ => {
                        return Err(format!(
                            "{}.{} is not a plain numeric field",
                            row.name, field.name
                        ));
                    }
                }
            }
            continue;
        }
        check_row_layout(row, &m.records)?;
        seen[i] = Some(true);
    }
    Ok(())
}

fn check_row_layout(row: &RecordDef, records: &[RecordDef]) -> Result<()> {
    let invalid = || format!("invalid private arena layout for {}", row.name);
    if row.ownership != OwnershipKind::Copy || row.fields.is_empty() {
        return Err(invalid());
    }
    // Match the IR's natural layout but reject overflow instead of
    // accepting a saturated size. Nested alignment was checked first.
    let mut align = if row.layout_kind == LayoutKind::SlabIbslV1 {
        8
    } else {
        1
    };
    let mut end = 0u32;
    for field in &row.fields {
        let (size, a) = ty_size_align(field.ty, records);
        if size == 0 || !a.is_power_of_two() || a > 8 {
            return Err(invalid());
        }
        let offset = end.checked_next_multiple_of(a).ok_or_else(invalid)?;
        if (field.offset, field.size, field.align) != (offset, size, a) {
            return Err(format!(
                "invalid field layout for {}.{}",
                row.name, field.name
            ));
        }
        end = offset.checked_add(size).ok_or_else(invalid)?;
        align = align.max(a);
    }
    if row.align != align || end.checked_next_multiple_of(align) != Some(row.size) {
        return Err(invalid());
    }
    Ok(())
}

fn literal(v: &PureExpr) -> bool {
    match v {
        PureExpr::Int(n, Ty::Scalar(s), _) => {
            s.bounds().is_some_and(|(lo, hi)| (lo..=hi).contains(n))
        }
        PureExpr::Byte(..) | PureExpr::Bool(..) | PureExpr::Float(..) => true,
        PureExpr::RecordLit { fields, .. } => fields.iter().all(literal),
        PureExpr::Local(_, Ty::Handle(_), _) => true,
        _ => false,
    }
}

fn storage_type(ty: Ty, m: &IrModule, paged: bool) -> String {
    if paged && matches!(ty, Ty::Arena(_)) {
        "LaserPageView".into()
    } else {
        c_ty(ty, m)
    }
}

// @ref LLP 0043.013#host-slots — a fixed receiver is initialized in
// its final slot. No other initializer may produce or use its value.
fn fixed_initializers(
    paged: bool,
    init: &IrFunction,
    fields: &[Field<'_>],
    body: &[IrStmt],
) -> Result<()> {
    use ScalarTy::*;
    let mut bytes = 0u32;
    let mut pending = std::collections::BTreeSet::new();
    for field in fields {
        let Ty::FixedArray { elem, len } = field.local.ty else {
            continue;
        };
        if paged
            || field.shared.is_some()
            || len == 0
            || !matches!(elem, U8 | U32 | I32 | U64 | I64 | F32 | F64)
            || !pending.insert(field.local.id)
        {
            return Err("invalid persistent owner array".into());
        }
        bytes = len
            .checked_mul(elem.size_align().0)
            .and_then(|n| bytes.checked_add(n))
            .filter(|n| *n <= 4096)
            .ok_or("owner arrays exceed 4096 bytes in total")?;
    }
    for (index, local) in init.locals.iter().enumerate() {
        if local.id.0 as usize != index
            || (matches!(local.ty, Ty::FixedArray { .. }) && !pending.contains(&local.id))
        {
            return Err("invalid initializer local or temporary owner array".into());
        }
    }
    for stmt in body {
        let dst = match stmt {
            IrStmt::Let { dst, .. }
            | IrStmt::PoolNew { dst, .. }
            | IrStmt::PoolInsert { dst, .. }
            | IrStmt::ArenaNew { dst, .. } => dst,
            _ => continue,
        };
        let ty = init
            .locals
            .get(dst.0 as usize)
            .ok_or("invalid initializer destination")?
            .ty;
        match stmt {
            IrStmt::Let {
                value: value @ PureExpr::FixedZero { .. },
                ..
            } => {
                if value.ty() != ty || !pending.remove(dst) {
                    return Err("invalid or duplicate fixed owner initializer".into());
                }
            }
            _ if matches!(ty, Ty::FixedArray { .. }) => {
                return Err("expected zero initialization for owner array".into());
            }
            _ => {}
        }
    }
    if !pending.is_empty() {
        return Err("missing fixed owner initializer".into());
    }
    Ok(())
}

// @ref LLP 0044.008#revision-for-reuse — do not publish or even
// touch a slot until construction cannot fail. Pools retain their
// ordinary temporary cleanup path, including any arenas beside them.
fn arena_slots(
    paged: bool,
    init: &IrFunction,
    fields: &[Field<'_>],
    body: &[IrStmt],
) -> Result<BTreeMap<LocalId, usize>> {
    let mut slots = BTreeMap::new();
    if paged {
        return Ok(slots);
    }
    let mut expected = BTreeMap::new();
    for (i, field) in fields.iter().enumerate() {
        let elem = match field.local.ty {
            Ty::Arena(id) => Ty::Record(id),
            Ty::ArenaScalar(s) => Ty::Scalar(s),
            Ty::ArenaHandle(id) => Ty::Handle(id),
            _ => continue,
        };
        let id = field.local.id;
        if field.shared.is_some() || expected.insert(id, elem).is_some() {
            return Err("duplicate or shared owner arena".into());
        }
        slots.insert(id, i);
    }
    for stmt in body {
        match stmt {
            IrStmt::ArenaNew {
                dst,
                elem,
                budget_bytes,
                ..
            } => {
                if expected.remove(dst) != Some(*elem)
                    || !matches!(budget_bytes, PureExpr::Int(n, Ty::Scalar(ScalarTy::U32), _) if u32::try_from(*n).is_ok())
                {
                    return Err("invalid owner arena initializer".into());
                }
            }
            IrStmt::Let { dst, .. }
            | IrStmt::PoolNew { dst, .. }
            | IrStmt::PoolInsert { dst, .. }
                if slots.contains_key(dst) =>
            {
                return Err("unexpected owner arena assignment".into());
            }
            _ => {}
        }
    }
    if !expected.is_empty()
        || init.locals.iter().any(|l| {
            matches!(l.ty, Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_))
                && !slots.contains_key(&l.id)
        })
    {
        return Err("missing or temporary owner arena".into());
    }
    // Validate the same descriptors for a mixed constructor, but
    // keep local ownership until the last fallible operation succeeds.
    if body
        .iter()
        .any(|s| matches!(s, IrStmt::PoolNew { .. } | IrStmt::PoolInsert { .. }))
    {
        slots.clear();
    }
    Ok(slots)
}

struct Constructor {
    create: String,
    release: String,
    direct: bool,
}

// Only straight-line construction. In particular no hidden moves, external calls,
// borrows, preconditions, or dependencies on an already running session.
fn constructor(
    paged: bool,
    m: &IrModule,
    init: &IrFunction,
    fields: &[Field<'_>],
    opts: EmitOptions,
) -> Result<Constructor> {
    let Some((
        IrStmt::Return {
            value: Some(PureExpr::Bool(true, _)),
            ..
        },
        body,
    )) = init.body.split_last()
    else {
        return Err("expected terminal return true in owner initializer".into());
    };
    if !init.params.is_empty()
        || init.ret_ty != Ty::Scalar(ScalarTy::Bool)
        || !fields.iter().any(|f| f.shared.is_none())
    {
        return Err("invalid owner initializer signature or empty receiver".into());
    }
    fixed_initializers(paged, init, fields, body)?;
    let slots = arena_slots(paged, init, fields, body)?;
    let direct = !slots.is_empty();
    let mut e = CEmitter::new(m, opts);
    if direct {
        // @ref LLP 0044.008#hot-reuse — init writes every descriptor
        // field. Only the inline payload needs clearing on a retired slot.
        e.c.push_str("    if (slot->phase == @Retired) {\n");
        for i in slots.values() {
            writeln!(
                e.c,
                "        memset(&slot->f{i}.inline_buf, 0, sizeof(slot->f{i}.inline_buf));"
            )
            .unwrap();
        }
        e.c.push_str("    }\n");
    }
    let mut drops = vec![];
    let mut release = String::new();
    let mut fallible = false;
    let mut rows = vec![None; m.records.len()];
    for l in &init.locals {
        if matches!(l.ty, Ty::FixedArray { .. }) {
            continue;
        }
        if !stored(l.ty, m) {
            match l.ty {
                Ty::Arena(id) => numeric_row(id, m, &mut rows)
                    .map_err(|why| format!("unsupported persistent local {}: {why}", l.name))?,
                _ => return Err(format!("unsupported persistent local {}", l.name)),
            }
        }
        if slots.contains_key(&l.id) {
            continue;
        }
        writeln!(
            e.c,
            "    {} l_{} = {{0}};",
            storage_type(l.ty, m, paged),
            l.id.0
        )
        .unwrap();
    }
    for stmt in body {
        let guard = match stmt {
            IrStmt::Let { value: PureExpr::FixedZero { .. }, .. } => continue,
            IrStmt::Let { value, .. } if literal(value) => None,
            IrStmt::PoolNew { dst, cap: PureExpr::Int(n, ..), .. } if *n > 0 && u32::try_from(*n).is_ok() => Some((dst, "cap")),
            IrStmt::PoolInsert { dst, value, .. } if literal(value) => Some((dst, "gen")),
            IrStmt::ArenaNew { dst, elem, budget_bytes, .. } if direct => {
                let budget = e.emit_checked_expr(budget_bytes, init, 1);
                e.init_arena("    ", &format!("slot->f{}", slots[dst]), *elem, &budget);
                continue;
            }
            // The paged descriptor starts empty, with no stale self-pointers or allocation.
            IrStmt::ArenaNew { budget_bytes: PureExpr::Int(0, ..), .. } if paged => continue,
            IrStmt::ArenaNew { .. } if paged => return Err("paged backing needs arena_new(0)".into()),
            IrStmt::ArenaNew { budget_bytes: PureExpr::Int(n, ..), .. } if u32::try_from(*n).is_ok() => None,
            IrStmt::Return { .. } => return Err("early return in owner initializer".into()),
            IrStmt::DropLocal {local, ..} => {
                if drops.contains(local) {
                    return Err("duplicate cleanup in owner initializer".into());
                }
                let i = fields.iter().position(|f| f.local.id == *local && f.shared.is_none())
                    .ok_or("temporary container in owner initializer")?;
                let drop_fn = match fields[i].local.ty {
                    Ty::Arena(_) if paged => "laser_page_drop",
                    Ty::Pool(_) => "laser_pool_drop",
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) => "laser_arena_drop",
                    _ => return Err("unsupported owner destructor".into()),
                };
                writeln!(release, "    {drop_fn}(&slot->f{i});").unwrap();
                drops.push(*local);
                continue;
            }
            _ => return Err("owner export requires literal initializers, arena_new, positive pool_new or insertion of a literal record".into()),
        };
        e.emit_stmts(std::slice::from_ref(stmt), init, 1);
        if let Some((id, member)) = guard {
            fallible = true;
            writeln!(e.c, "    if (!l_{}.{member}) goto refused;", id.0).unwrap();
        }
    }
    for (i, f) in fields.iter().enumerate() {
        if f.shared.is_some() {
            continue;
        }
        if matches!(
            f.local.ty,
            Ty::Pool(_) | Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_)
        ) && !drops.contains(&f.local.id)
        {
            return Err("missing owner cleanup".into());
        }
        if slots.contains_key(&f.local.id) {
            continue;
        }
        if matches!(f.local.ty, Ty::FixedArray { .. }) {
            writeln!(e.c, "    slot->f{i} = ({}){{0}};", c_ty(f.local.ty, m)).unwrap();
            continue;
        }
        // LaserPool and LaserArena have relocatable inline storage. On this path
        // the slot takes the single owning copy and consumes its DropLocal.
        writeln!(e.c, "    slot->f{i} = l_{};", f.local.id.0).unwrap();
    }
    e.c.push_str(if direct {
        "    slot->phase = @Live;\n    return 0;\n"
    } else {
        "    slot->ready = true;\n    return 0;\n"
    });
    if fallible {
        e.c.push_str("refused:\n");
        e.emit_explicit_drops(&drops, init, 1);
        e.c.push_str("    return 4;\n");
    }
    Ok(Constructor {
        create: e.c,
        release,
        direct,
    })
}

pub(crate) fn function<'a>(m: &'a IrModule, name: &str) -> Result<&'a IrFunction> {
    m.functions
        .iter()
        .find(|f| f.name == name && !f.is_pub && !f.export_abi && f.requires.is_empty())
        .ok_or_else(|| format!("missing private {name} or unsupported method preconditions"))
}

/// Build both halves together. A host binding cannot safely mix with an
/// independently cached ordinary module or a differently shaped owner.
pub fn emit_owner(m: &IrModule, owner: &HostOwner, opts: EmitOptions) -> Result<EmittedBundle> {
    emit_storage(m, owner, opts, false).map(|(bundle, _)| bundle)
}

/// Closed native provider for Copy records. Ordinary arena bindings and the
/// Sunfish cache never carry page descriptors.
/// @ref LLP 0034.000#where-this-grows — choose backing outside the inner loop.
pub fn emit_paged_owner(
    m: &IrModule,
    owner: &HostOwner,
    mut opts: EmitOptions,
) -> Result<EmittedBundle> {
    if opts.guard_loops || opts.guard_sums || opts.audit_deleted_checks || opts.external_rt_h {
        return Err("paged owners require the standalone checked emitter".into());
    }
    opts.force_all_checks = true;
    emit_storage(m, owner, opts, true).map(|(bundle, _)| bundle)
}

// @ref LLP 0035.002#small-results-from-exclusive-owner-calls — keep
// both hosts in lockstep with the private status and value transport.
pub(crate) fn packed_result(ty: Ty, exclusive: bool) -> Option<&'static str> {
    match ty {
        Ty::Scalar(ScalarTy::U32) => Some("Ok(pair as u32)"),
        Ty::Scalar(ScalarTy::Bool) if exclusive => {
            Some("match pair as u32 { 0 => Ok(false), 1 => Ok(true), _ => Err(Error::Trap) }")
        }
        _ => None,
    }
}

pub(crate) fn emit_storage(
    m: &IrModule,
    owner: &HostOwner,
    opts: EmitOptions,
    paged: bool,
) -> Result<(EmittedBundle, String)> {
    let tag = &owner.tag;
    if m.has_errors()
        || !m.externs.is_empty()
        || opts.header_inline
        || !opts.static_internal
        || !is_valid_symbol_prefix(tag)
        || !is_valid_symbol_prefix(&opts.symbol_prefix)
    {
        return Err("expected a standalone native owner without external calls".into());
    }
    let init = function(m, &format!("{tag}construct"))?;
    if paged {
        crate::paged::check(m, Some(init.id))?;
    }
    let mut page_fields = Vec::new();
    let mut fields = vec![];
    let (mut shared, mut individual, mut reset) = (String::new(), String::new(), String::new());
    for (i, (name, start)) in owner.fields.iter().enumerate() {
        let local = init
            .locals
            .iter()
            .find(|l| l.name == format!("{tag}state_{name}"))
            .ok_or_else(|| format!("missing initializer for {name}"))?;
        fields.push(Field {
            local,
            shared: *start,
        });
        if paged && matches!(local.ty, Ty::Arena(_)) {
            page_fields.push((i, name.as_str()));
        }
        let declaration = format!("    {} f{i};\n", storage_type(local.ty, m, paged));
        if let Some(n) = start {
            let width = match local.ty {
                Ty::Scalar(ScalarTy::U32) if u32::try_from(*n).is_ok() => 32,
                Ty::Scalar(ScalarTy::U64) => 64,
                _ => return Err("expected an in-range unsigned session counter".into()),
            };
            shared.push_str(&declaration);
            writeln!(reset, "    s->f{i} = UINT{width}_C({n});").unwrap();
        } else {
            individual.push_str(&declaration);
        }
    }
    let Constructor {
        create,
        release,
        direct,
    } = constructor(paged, m, init, &fields, opts.clone())?;
    let mut results = Vec::new();
    let mut rust = String::new();
    let mut c = String::new();
    let mut ffi = String::new();
    let mut methods = String::new();
    for name in &owner.records {
        if paged
            && matches!(
                name.as_str(),
                "PageStats" | "Retirement" | "Iterator" | "Option" | "Some" | "None"
            )
            || !name.starts_with(|c: char| c.is_ascii_uppercase())
            || matches!(
                name.as_str(),
                "Session"
                    | "Error"
                    | "Route"
                    | "Self"
                    | "Arc"
                    | "NonNull"
                    | "Layout"
                    | "Result"
                    | "Ok"
                    | "Err"
                    | "Default"
                    | "Drop"
            )
        {
            return Err(format!("reserved or unsupported Rust record name {name}"));
        }
        let r = m
            .records
            .iter()
            .find(|r| r.name == format!("{tag}type_{name}"))
            .ok_or("missing private record")?;
        if r.fields.is_empty() || !r.fields.iter().all(|f| scalar(f.ty)) {
            return Err("opaque host messages require plain scalar fields".into());
        }
        let raw = format!("__Raw{}", r.id.0);
        writeln!(
            rust,
            "#[derive(Clone)] pub struct {name} {{ route: Route, raw: {raw} }}
#[derive(Clone,Copy,Default,PartialEq)] #[repr(C)] struct {raw} {{"
        )
        .unwrap();
        for (i, f) in r.fields.iter().enumerate() {
            writeln!(rust, "    f{i}: {},", rust_abi_ty(f.ty, m)).unwrap();
        }
        writeln!(rust, "}}
const _: () = assert!(core::mem::size_of::<{raw}>() == {} && core::mem::align_of::<{raw}>() == {});", r.size,r.align).unwrap();
        for (i, f) in r.fields.iter().enumerate() {
            writeln!(
                rust,
                "const _: () = assert!(core::mem::offset_of!({raw}, f{i}) == {});",
                f.offset
            )
            .unwrap();
        }
    }
    let message = |rid| {
        let name = m.record(rid).name.strip_prefix(&format!("{tag}type_"))?;
        owner.records.iter().any(|r| r == name).then_some(name)
    };
    let boundary = |ty| -> Result<(String, String)> {
        if scalar(ty) {
            let t = rust_abi_ty(ty, m);
            return Ok((t.clone(), t));
        }
        if let Ty::Record(rid) = ty
            && let Some(name) = message(rid)
        {
            return Ok((name.to_string(), format!("__Raw{}", rid.0)));
        }
        Err("expected a scalar or one of this owner's private messages (plain records are result-only)".into())
    };
    // @ref LLP 0017.000#11-decision-1--sound-inoutout-lowering-ownership-rules-trap-semantics--byte-range-export-disjointness — one exclusive receiver and disjoint outputs.
    for (j, name) in owner.methods.iter().enumerate() {
        if matches!(
            name.as_str(),
            "new" | "create" | "destroy" | "restart" | "self" | "Self" | "super" | "crate" | "_"
        ) {
            return Err(format!("reserved host method {name}"));
        }
        if paged && matches!(name.as_str(), "page_stats" | "retire") {
            return Err(format!("reserved paged method {name}"));
        }
        let f = function(m, &format!("{tag}call_{name}"))?;
        let params: Vec<_> = f.params.iter().map(|id| &f.locals[id.0 as usize]).collect();
        if params.len() < fields.len() {
            return Err("missing receiver fields".into());
        }
        let mut call = vec![];
        for (i, field) in fields.iter().enumerate() {
            let arg = params[i];
            if arg.mode != ParamMode::InOut
                || arg.ty != field.local.ty
                || arg.name != owner.fields[i].0
            {
                return Err(format!("invalid receiver for {name}"));
            }
            let base = if field.shared.is_some() { "s" } else { "slot" };
            call.push(format!("&{base}->f{i}"));
        }
        let (mut cs, mut rs, mut api, mut args, mut checks) = (
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        );
        for (i, p) in params[fields.len()..].iter().enumerate() {
            let key = format!("arg_{}", p.name);
            let ct = c_ty(p.ty, m);
            if let Ty::Slice { elem, writable } = p.ty {
                // A descriptor exists only for this call. Neither stored state
                // nor messages contain views. Rust enforces exclusive outputs.
                if !slice_parameter(elem, writable, p.mode, paged) {
                    return Err("unsupported owner slice or mode".into());
                }
                let (borrow, desc, ptr) = if writable {
                    ("&mut ", "LaserMutSlice", "as_mut_ptr")
                } else {
                    ("&", "LaserSlice", "as_ptr")
                };
                let element = rust_abi_ty(Ty::Scalar(elem), m);
                write!(cs, ", {ct} a{i}").unwrap();
                write!(rs, ", a{i}: super::ffi::{desc}<{element}>").unwrap();
                write!(api, ", {key}: {borrow}[{element}]").unwrap();
                writeln!(
                    checks,
                    "        if {key}.len() > i32::MAX as usize {{ return Err(Error::Bounds); }}"
                )
                .unwrap();
                write!(
                    args,
                    ", super::ffi::{desc} {{ptr: {key}.{ptr}(), len: {key}.len() as u32}}"
                )
                .unwrap();
                call.push(format!("a{i}"));
                continue;
            }
            if p.mode != ParamMode::In {
                return Err("expected value parameter".into());
            }
            // @ref LLP 0043.040.000#revised-gate — describe the actual
            // rejected parameter. Never suggest dismantling a routed message.
            let (public, raw) = boundary(p.ty).map_err(|reason| {
                if let Ty::Record(id) = p.ty {
                    let row = m.record(id);
                    // The signature has already resolved this name. Sibling
                    // owner providers expose only public record declarations.
                    // Bound the suggested signature by 64 scalar slots,
                    // counting slot, output and both words of each slice.
                    let args = &params[fields.len()..];
                    let slices = args.iter().filter(|a| matches!(a.ty, Ty::Slice { .. })).count();
                    let slots = 2 + (args.len() - 1) + slices + row.fields.len();
                    if message(id).is_none() && row.fields.len() <= 4 && slots <= 64
                        && check_result(row, owner, m).is_ok()
                    {
                        let fields = row.fields.iter().filter_map(|field| {
                            let Ty::Scalar(s) = field.ty else { return None };
                            Some(format!("{}: {}", field.name, scalar_tag(s)))
                        }).collect::<Vec<_>>().join(", ");
                        return format!(
                            "method `{name}`, parameter `{}: {}`: {reason}. Pass the fields ({fields}) as separate scalar parameters and construct `{}` inside the method.",
                            p.name, row.name, row.name
                        );
                    }
                }
                reason
            })?;
            if scalar(p.ty) {
                write!(cs, ", {ct} a{i}").unwrap();
                write!(rs, ", a{i}: {raw}").unwrap();
                write!(api, ", {key}: {public}").unwrap();
                write!(args, ", {key}").unwrap();
                call.push(format!("a{i}"));
            } else {
                write!(cs, ", const {ct} *a{i}").unwrap();
                write!(rs, ", a{i}: *const {raw}").unwrap();
                write!(api, ", {key}: &{public}").unwrap();
                write!(args, ", &{key}.raw").unwrap();
                writeln!(checks,"        if !Arc::ptr_eq(&{key}.route, &self.route) {{ return Err(Error::WrongSession); }}").unwrap();
                call.push(match c_param_passing(p.ty, p.mode, &m.records) {
                    ParamPassing::ByVal => format!("*a{i}"),
                    ParamPassing::ConstPtr => format!("a{i}"),
                    _ => return Err("mutable message".into()),
                });
            }
        }
        // @ref LLP 0043.032.000#result-delivery — the paired C
        // implementation writes a typed, initialized result after checks.
        let (public, raw, result) = match f.ret_ty {
            Ty::Record(id) if message(id).is_none() => {
                let r = m.record(id);
                if !results.contains(&id) {
                    check_result(r, owner, m)?;
                    results.push(id);
                }
                let ty = format!("values::{}", r.name);
                (ty.clone(), ty, "value".to_string())
            }
            ty => {
                let (public, raw) = boundary(ty)?;
                let result = if scalar(ty) {
                    "value".to_string()
                } else {
                    format!("{public} {{ route: self.route.clone(), raw: value }}")
                };
                (public, raw, result)
            }
        };
        // The generated state is private and !Sync. A trap can still poison
        // this session. No Rust reference into its storage is ever exposed.
        let receiver = if paged && crate::paged::read_only(m, f, &f.body) {
            "&self"
        } else {
            "&mut self"
        };
        let ct = c_ty(f.ret_ty, m);
        let target = format!("{}{}", opts.symbol_prefix, f.name);
        let list = call.join(", ");
        if let Some(decode) = packed_result(f.ret_ty, receiver == "&mut self") {
            let hint = if receiver == "&self" {
                "    #[inline]\n"
            } else {
                ""
            };
            writeln!(
                c,
                "uint64_t @method{j}(@State *s, uint32_t i{cs}) {{
    if (i >= s->count) return UINT64_C(3) << 32;
    if (s->poisoned) return UINT64_C(5) << 32;
    @Slot *slot = &s->slots[i];
    if ($CLOSED) return UINT64_C(1) << 32;
    {ct} out = 0;
    if ({target}({list}, &out) != LASER_OK) {{ s->poisoned = true; return UINT64_C(5) << 32; }}
    return out;
}}"
            )
            .unwrap();
            writeln!(
                ffi,
                "    #[link_name = \"@method{j}\"] fn method{j}(p: *mut c_void, i: u32{rs}) -> u64;"
            )
            .unwrap();
            writeln!(
                methods,
                "{hint}    pub fn r#{name}({receiver}, index: u32{api}) -> Result<{public}, Error> {{
{checks}        let pair = unsafe {{ method{j}(self.state.as_ptr(), index{args}) }};
        status((pair >> 32) as u32)?;
        {decode}
    }}"
            )
            .unwrap();
            continue;
        }
        writeln!(
            c,
            "uint32_t @method{j}(@State *s, uint32_t i{cs}, {ct} *out) {{
    if (i >= s->count) return 3;
    if (s->poisoned) return 5;
    @Slot *slot = &s->slots[i];
    if ($CLOSED) return 1;
    if ({target}({list}, out) != LASER_OK) {{ s->poisoned = true; return 5; }}
    return 0;
}}"
        )
        .unwrap();
        writeln!(ffi,"    #[link_name = \"@method{j}\"] fn method{j}(p: *mut c_void, i: u32{rs}, out: *mut {raw}) -> u32;").unwrap();
        if matches!(f.ret_ty, Ty::Record(id) if results.contains(&id)) {
            methods.push_str("    #[inline]\n");
        }
        writeln!(
            methods,
            "    pub fn r#{name}({receiver}, index: u32{api}) -> Result<{public}, Error> {{
{checks}        let mut value = {raw}::default();
        status(unsafe {{ method{j}(self.state.as_ptr(), index{args}, &mut value) }})?;
        Ok({result})
    }}"
        )
        .unwrap();
    }
    let mut emitter = CEmitter::new(m, opts.clone());
    if paged {
        emitter.paged = true;
        emitter.page_constructor = Some(init.id);
    }
    let mut bundle = emitter.try_finish(&results)?;
    let mut schema = Vec::new();
    if !results.is_empty() {
        schema.extend(["owner-out-v1", m.name.as_str()]);
        rust.push_str("pub mod values {\n");
        for id in &results {
            let r = m.record(*id);
            writeln!(rust, "    pub use super::super::ffi::{};", r.name).unwrap();
            assert_row_layout(&mut c, r, m);
            schema.extend([r.defining_mod.as_deref().unwrap_or(""), r.name.as_str()]);
            for field in &r.fields {
                let Ty::Scalar(s) = field.ty else { unreachable!() };
                schema.extend([field.name.as_str(), scalar_tag(s)]);
            }
            schema.push("");
        }
        rust.push_str("}\n");
    }
    let route = if owner.records.is_empty() {
        "()"
    } else {
        "Arc<()>"
    };
    if paged {
        let (storage_c, storage_rs) = crate::paged::host_bindings(&page_fields);
        c.push_str(&storage_c);
        rust.push_str(&storage_rs);
    }
    // @ref LLP 0044.008#revision-for-reuse — the state byte is private
    // to these paired artifacts. A retired slot is closed, even after
    // a second destroy. Begin never resets it to virgin.
    let (flag, live, closed, retire) = if direct {
        (
            "uint8_t phase",
            "slot->phase == @Live",
            "slot->phase != @Live",
            "slot->phase = @Retired",
        )
    } else {
        (
            "bool ready",
            "slot->ready",
            "!slot->ready",
            "slot->ready = false",
        )
    };
    let prelude = if direct {
        "enum { @Virgin = 0, @Live = 1, @Retired = 2 };\n_Static_assert(sizeof(uint8_t) == sizeof(bool) && _Alignof(uint8_t) == _Alignof(bool), \"owner flag layout\");\n"
    } else {
        ""
    };
    let native = include_str!("owner.c.in")
        .replace("$SHARED", &shared)
        .replace("$FIELDS", &individual)
        .replace("$RESET", &reset)
        .replace("$CREATE", &create)
        .replace("$RELEASE", &release)
        + &c;
    let native = prelude.to_owned()
        + &native
            .replace("$FLAG", flag)
            .replace("$CLOSED", closed)
            .replace("$LIVE", live)
            .replace("$RETIRE", retire);
    let wrapper = include_str!("owner.rs.in")
        .replace("$ROUTE", route)
        .replace("$RECORDS", &rust)
        .replace("$FFI", &ffi)
        .replace("$METHODS", &methods);
    // Bind layout and signatures to both artifacts, so stale pairs fail to link.
    // @ref LLP 0043.016#pairing-and-use — identical C can represent
    // distinct nominal origins. Frame every part for the new graph case.
    let imported = m.records.iter().filter_map(|r| {
        r.defining_mod.as_deref().map(|origin| [origin, r.name.as_str()])
    });
    let graph = !schema.is_empty() || imported.clone().next().is_some();
    let mut hash = 0xcbf29ce484222325u64;
    let parts = [native.as_str(), wrapper.as_str(), &bundle.c_source, &bundle.rust_ffi];
    for part in parts.into_iter().chain(schema).chain(imported.flatten()) {
        let len = (part.len() as u64).to_le_bytes();
        let frame = if graph { &len[..] } else { &[] };
        for b in frame.iter().chain(part.as_bytes()) {
            hash = (hash ^ u64::from(*b)).wrapping_mul(0x100000001b3);
        }
    }
    let prefix = format!("{}host{tag}{hash:016x}_", opts.symbol_prefix);
    bundle.c_source.push_str(&native.replace('@', &prefix));
    bundle.rust_ffi.push_str(&wrapper.replace('@', &prefix));
    Ok((bundle, prefix))
}
