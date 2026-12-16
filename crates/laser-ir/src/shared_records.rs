//! @ref LLP 0043.017#nominal-closure — provider slots are meaningful
//! only in their own table. Validate against the resolved client graph.
use crate::*;
use laser_syntax::Span;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn admitted(m: &IrModule) -> BTreeSet<RecordId> {
    plain_records(&m.records, &m.aggregate_order, true)
}

// @ref LLP 0043.028.001#eligibility-after-layout — local operation
// arguments use the same checked layout without requiring publication.
pub(crate) fn plain_records(
    records: &[RecordDef], order: &[Aggregate], shared_only: bool,
) -> BTreeSet<RecordId> {
    let mut ready = BTreeSet::new();
    for &item in order {
        let Aggregate::Record(id) = item else {
            continue;
        };
        let Some(r) = RecordDef::resolved(records, id) else {
            continue;
        };
        if (!shared_only || r.is_pub || r.defining_mod.is_some())
            && r.layout_kind == LayoutKind::Default
            && r.ownership == OwnershipKind::Copy
            && !r.fields.is_empty()
            && matches_layout(records, r, &ready)
        {
            ready.insert(id);
        }
    }
    ready
}

// Recheck the fixed-width layout before sharing or emitting it. A repeated
// child only depends on its previously checked size and alignment.
fn matches_layout(records: &[RecordDef], r: &RecordDef, ready: &BTreeSet<RecordId>) -> bool {
    use ScalarTy::{Bool, F32, F64, I32, I64, U8, U32, U64};
    let mut fields = BTreeSet::new();
    let mut end = 0u64;
    let mut max = 1;
    for f in &r.fields {
        let (size, align) = match f.ty {
            Ty::Scalar(s @ (Bool | F32 | F64 | I32 | I64 | U8 | U32 | U64)) => s.size_align(),
            Ty::Record(id) if ready.contains(&id) => {
                let child = &records[id.0 as usize];
                (child.size, child.align)
            }
            _ => return false,
        };
        max = max.max(align);
        let offset = end.next_multiple_of(u64::from(align));
        if !fields.insert(&f.name)
            || u64::from(f.offset) != offset
            || f.size != size
            || f.align != align
        {
            return false;
        }
        end = offset + u64::from(size);
    }
    r.align == max && u64::from(r.size) == end.next_multiple_of(u64::from(max))
}

pub(crate) fn validate(m: &IrModule) -> Result<(), String> {
    if !m.closed_calls
        || !m
            .records
            .iter()
            .any(|r| r.is_pub || r.defining_mod.is_some())
    {
        return Ok(());
    }
    let ready = admitted(m);
    for r in &m.records {
        if (r.is_pub || r.defining_mod.is_some()) && !ready.contains(&r.id) {
            return Err(format!("{}: invalid shared layout for {}", m.name, r.name));
        }
    }
    Ok(())
}

pub(crate) fn check(m: &mut IrModule, imports: &[(ModuleInterface, Vec<String>, Span)]) {
    if !m.closed_calls {
        return;
    }
    let ready = admitted(m);
    let mut local = BTreeMap::new();
    for r in &m.records {
        if r.is_pub && !ready.contains(&r.id) {
            m.diagnostics.push(Diagnostic {
                code: "LSR0203", severity: Severity::Error, span: r.span,
                message: format!("public record {} needs a nonempty Copy layout with fixed-width numbers, bool or public record fields", r.name),
                hint: None,
            });
        }
        if r.defining_mod.is_some() && ready.contains(&r.id) {
            local.insert(r.name.as_str(), r);
        }
    }
    let empty = BTreeMap::new();
    for (iface, syms, span) in imports {
        // @ref LLP 0034.002#mixed-imports-in-k-callers — only the
        // synthetic callback edge uses the bridge's own flat wire layout
        // check. Neither endpoint can be a native K module name.
        if m.name == "@caller" && iface.name == "@script" && iface.native_slots.is_none() {
            continue;
        }
        let slots = iface.native_slots.as_ref().unwrap_or(&empty);
        if !consistent(iface, slots, syms, &local) {
            m.diagnostics.push(Diagnostic {
                code: "LSR0203",
                severity: Severity::Error,
                span: *span,
                message: format!(
                    "inconsistent imported layout for {}.{}",
                    iface.name,
                    syms.join(", ")
                ),
                hint: None,
            });
        }
    }
}

// One name maps to exactly one slot per table. The client has already
// solved the layout in dependency order, so a cyclic provider cannot agree.
fn consistent(
    iface: &ModuleInterface,
    slots: &BTreeMap<RecordId, ExportedRecord>,
    syms: &[String],
    local: &BTreeMap<&str, &RecordDef>,
) -> bool {
    let mut ids = BTreeMap::new();
    for (&id, r) in slots {
        if iface.record_names.get(id.0 as usize) != Some(&r.name)
            || ids.insert(&r.name, id).is_some()
        {
            return false;
        }
    }
    let mut todo = Vec::new();
    for sym in syms {
        if let Some(r) = iface.records.get(sym) {
            let Some(&id) = ids.get(sym) else {
                return false;
            };
            // Both forms here refer to the same provider's slots.
            if r.defining_mod != iface.name || !r.same_declaration(&slots[&id]) {
                return false;
            }
            todo.push(id);
        }
        if let Some(f) = iface.functions.get(sym) {
            for ty in f.params.iter().map(|p| p.2).chain([f.ret_ty]) {
                if let Some(id) = ty.k_record_dependency() {
                    todo.push(id);
                }
            }
        }
    }
    let mut seen = BTreeSet::new();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            continue;
        }
        let Some(src) = slots.get(&id) else {
            return false;
        };
        let Some(dst) = local.get(src.name.as_str()) else {
            return false;
        };
        if dst.defining_mod.as_ref() != Some(&src.defining_mod)
            || dst.size != src.size
            || dst.align != src.align
            || dst.layout_kind != src.layout_kind
            || dst.fields.len() != src.fields.len()
            || src.offsets.len() != src.fields.len()
        {
            return false;
        }
        for (i, ((name, ty), field)) in src.fields.iter().zip(&dst.fields).enumerate() {
            if name != &field.name || src.offsets[i] != field.offset {
                return false;
            }
            match (*ty, field.ty) {
                (Ty::Record(a), Ty::Record(b)) => {
                    if !slots
                        .get(&a)
                        .and_then(|r| local.get(r.name.as_str()))
                        .is_some_and(|r| r.id == b)
                    {
                        return false;
                    }
                    todo.push(a);
                }
                (Ty::Scalar(a), Ty::Scalar(b)) if a == b => {}
                _ => return false,
            }
        }
    }
    true
}
