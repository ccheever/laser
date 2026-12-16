//! Canonical structural IR hashing for Sunfish CAS keys (`LLP 0020.000 §1.1`).
//! Split out of `lib.rs` to keep every source file cleanly under 1,050 LOC.

use std::fmt::Write as _;

use laser_ir::*;

/// Hash aggregate layouts AND compositional ownership kinds so any payload/ownership edit
/// invalidates Sunfish CAS even when byte size is unchanged (`LLP 0031.000` Step 16.2).
pub(crate) fn hash_aggregates(module: &IrModule, public_only: bool, out: &mut String) {
    // @ref LLP 0040.001.000#calls-with-an-explicit-shared-declaration
    // A public signature can depend on a record imported from a third
    // module. Its declaration and layout are dependencies of every caller.
    let mut exposed = std::collections::BTreeSet::new();
    if public_only && module.closed_calls {
        for f in module.functions.iter().filter(|f| f.is_pub || f.export_abi) {
            for ty in f
                .params
                .iter()
                .map(|id| f.locals[id.0 as usize].ty)
                .chain([f.ret_ty])
            {
                if let Some(id) = ty.k_record_dependency() {
                    exposed.insert(id);
                }
            }
        }
        // @ref LLP 0043.017#observable-identity — a declaration can be
        // shared even when no function mentions it. Walk parents first.
        for &item in module.aggregate_order.iter().rev() {
            let Aggregate::Record(id) = item else { continue };
            let r = module.record(id);
            if r.is_pub || r.export_abi || exposed.contains(&id) {
                for field in &r.fields {
                    if let Ty::Record(child) = field.ty {
                        exposed.insert(child);
                    }
                }
            }
        }
    }
    // The provider may list the same direct imports in any order.
    // Keep private IR in slot order since its instructions use those IDs.
    let mut records = module.records.iter();
    let mut shared = Vec::new();
    if !exposed.is_empty() {
        shared.extend(
            module
                .records
                .iter()
                .take_while(|r| r.defining_mod.is_some()),
        );
        shared.sort_by_key(|r| (&r.defining_mod, &r.name));
        records = module.records[shared.len()..].iter();
    }
    for r in shared.into_iter().chain(records) {
        if public_only && !r.is_pub && !r.export_abi && !exposed.contains(&r.id) {
            continue;
        }
        if let Some(origin) = &r.defining_mod {
            let _ = writeln!(out, "from:{origin:?}");
        }
        let _ = writeln!(
            out,
            "rec:{}:{:?}:sz={}:al={}:{:?}",
            r.name, r.layout_kind, r.size, r.align, r.ownership
        );
        // @ref LLP 0040.001.000#schema-only-revision — the module header
        // names the provider. ABI visibility alone grants no K imports.
        if r.layout_request.is_some() {
            out.push_str("  asserted-layout\n");
        }
        if r.is_pub {
            out.push_str("  public-record\n");
        }
        for f in &r.fields {
            let _ = write!(out, "  f:{}:", f.name);
            if public_only {
                public_type(module, f.ty, out);
            } else {
                let _ = write!(out, "{:?}", f.ty);
            }
            let _ = writeln!(out, ":off={}", f.offset);
        }
    }
    for s in &module.sums {
        if public_only && !s.is_pub {
            continue;
        }
        let _ = writeln!(
            out,
            "sum:{}:sz={}:al={}:{:?}",
            s.name, s.size, s.align, s.ownership
        );
        for v in &s.variants {
            let _ = writeln!(out, "  v:{}:{}:{:?}", v.tag, v.name, v.fields);
        }
    }
}

pub(crate) fn hash_stmt_canonical(st: &IrStmt, out: &mut String) {
    match st {
        IrStmt::Let { dst, value, .. } => {
            let _ = write!(out, "let(l{},", dst.0);
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::Assign { dst, value, .. } => {
            let _ = write!(out, "set(l{},", dst.0);
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::SliceLoad {
            dst,
            slice,
            index,
            unchecked,
            ..
        } => {
            let _ = write!(out, "sload(l{},l{},u={},", dst.0, slice.0, unchecked);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::SliceStore {
            slice,
            index,
            value,
            unchecked,
            ..
        } => {
            let _ = write!(out, "sstore(l{},u={},", slice.0, unchecked);
            hash_pure_canonical(index, out);
            out.push(',');
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::SliceTail {
            dst,
            slice,
            off,
            writable,
            unchecked,
            ..
        } => {
            let _ = write!(out, "stail(l{},l{},w={writable},u={unchecked},", dst.0, slice.0);
            hash_pure_canonical(off, out);
            out.push_str(");");
        }
        IrStmt::SliceTake {
            dst,
            slice,
            len,
            writable,
            unchecked,
            ..
        } => {
            let _ = write!(out, "stake(l{},l{},w={writable},u={unchecked},", dst.0, slice.0);
            hash_pure_canonical(len, out);
            out.push_str(");");
        }
        IrStmt::ArenaAsSlice {
            dst,
            arena,
            writable,
            ..
        } => {
            let _ = write!(out, "aas(l{},l{},w={writable});", dst.0, arena.0);
        }
        IrStmt::FixedAsSlice {
            dst,
            array,
            field,
            writable,
            ..
        } => {
            if let Some(i) = field {
                let _ = write!(out, "field({i});");
            }
            let _ = write!(out, "fas(l{},l{},w={writable});", dst.0, array.0);
        }
        IrStmt::If {
            cond,
            then_body,
            else_body,
            ..
        } => {
            out.push_str("if(");
            hash_pure_canonical(cond, out);
            out.push('{');
            for s in then_body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("}{");
            for s in else_body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("});");
        }
        IrStmt::ForCounted {
            iv,
            start,
            end,
            invariants,
            body,
            ..
        } => {
            let _ = write!(out, "for(l{},", iv.0);
            hash_pure_canonical(start, out);
            out.push(',');
            hash_pure_canonical(end, out);
            out.push_str(",inv[");
            for inv in invariants {
                hash_pure_canonical(inv, out);
                out.push(';');
            }
            out.push_str("]{");
            for s in body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("});");
        }
        IrStmt::While {
            cond,
            guard_len,
            invariants,
            decreases,
            body,
            ..
        } => {
            out.push_str("while(");
            if *guard_len != 0 {
                let _ = write!(out, "guard={guard_len},");
            }
            hash_pure_canonical(cond, out);
            out.push_str(",inv[");
            for inv in invariants {
                hash_pure_canonical(inv, out);
                out.push(';');
            }
            out.push_str("],dec[");
            if let Some(d) = decreases {
                hash_pure_canonical(d, out);
            }
            out.push_str("]{");
            for s in body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("});");
        }
        IrStmt::FieldAssign {
            base,
            record,
            nested,
            field_idx,
            value,
            ..
        } => {
            let _ = write!(out, "fset(l{},r{}.{},", base.0, record.0, field_idx);
            for (parent, i) in nested {
                let _ = write!(out, "r{}.{},", parent.0, i);
            }
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::SliceEqAt {
            dst,
            slice,
            index,
            needle,
            unchecked,
            ..
        } => {
            let _ = write!(out, "seq(l{},l{},u={unchecked},n={needle:?},", dst.0, slice.0);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::SliceReadLe {
            dst,
            slice,
            index,
            width,
            signed,
            unchecked,
            ..
        } => {
            let _ = write!(out, "srle(l{},l{},w={width},s={signed},u={unchecked},", dst.0, slice.0);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::V128LoadU {
            dst,
            slice,
            index,
            width,
            unchecked,
            ..
        } => {
            let tag = if *width == 32 { "v256load" } else { "vload" };
            let _ = write!(out, "{tag}(l{},l{},u={unchecked},", dst.0, slice.0);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::V128Or { dst, lhs, rhs, .. } => {
            let _ = write!(out, "vor(l{},", dst.0);
            hash_pure_canonical(lhs, out);
            out.push(',');
            hash_pure_canonical(rhs, out);
            out.push_str(");");
        }
        IrStmt::V128AllAscii { dst, val, .. } => {
            let _ = write!(out, "vascii(l{},", dst.0);
            hash_pure_canonical(val, out);
            out.push_str(");");
        }
        IrStmt::ArenaNew {
            dst,
            elem,
            budget_bytes,
            ..
        } => {
            let _ = write!(out, "anew(l{},{elem:?},", dst.0);
            hash_pure_canonical(budget_bytes, out);
            out.push_str(");");
        }
        IrStmt::ArenaPush {
            dst, arena, value, ..
        } => {
            let _ = write!(out, "apush({dst:?},l{},", arena.0);
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::ArenaPop { dst, arena, .. } => {
            let _ = write!(out, "apop(l{},l{});", dst.0, arena.0);
        }
        IrStmt::ArenaClear { arena, .. } => {
            let _ = write!(out, "aclear(l{});", arena.0);
        }
        IrStmt::ArenaFill {
            dst,
            arena,
            count,
            value,
            ..
        } => {
            let _ = write!(out, "afill({dst:?},l{},", arena.0);
            hash_pure_canonical(count, out);
            out.push(',');
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::ArenaGet {
            dst,
            arena,
            index,
            unchecked,
            ..
        } => {
            let _ = write!(out, "aget(l{},l{},u={unchecked},", dst.0, arena.0);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::ArenaSet {
            arena,
            index,
            value,
            unchecked,
            ..
        } => {
            let _ = write!(out, "aset(l{},u={unchecked},", arena.0);
            hash_pure_canonical(index, out);
            out.push(',');
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::PoolNew { dst, elem, cap, .. } => {
            let _ = write!(out, "pnew(l{},r{},", dst.0, elem.0);
            hash_pure_canonical(cap, out);
            out.push_str(");");
        }
        IrStmt::PoolInsert {
            dst, pool, value, ..
        } => {
            let _ = write!(out, "pins(l{},l{},", dst.0, pool.0);
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::PoolGet {
            dst, pool, handle, ..
        } => {
            let _ = write!(out, "pget(l{},l{},", dst.0, pool.0);
            hash_pure_canonical(handle, out);
            out.push_str(");");
        }
        IrStmt::PoolUpdate {
            pool,
            handle,
            value,
            ..
        } => {
            let _ = write!(out, "pupd(l{},", pool.0);
            hash_pure_canonical(handle, out);
            out.push(',');
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::PoolRemove {
            dst, pool, handle, ..
        } => {
            let _ = write!(out, "prem({dst:?},l{},", pool.0);
            hash_pure_canonical(handle, out);
            out.push_str(");");
        }
        IrStmt::PoolIsLive {
            dst, pool, handle, ..
        } => {
            let _ = write!(out, "plive(l{},l{},", dst.0, pool.0);
            hash_pure_canonical(handle, out);
            out.push_str(");");
        }
        IrStmt::CageLoad {
            dst,
            cage,
            offset,
            unchecked,
            ..
        } => {
            let _ = write!(out, "cload(l{},l{},u={unchecked},", dst.0, cage.0);
            hash_pure_canonical(offset, out);
            out.push_str(");");
        }
        IrStmt::CageStoreBarrier {
            cage,
            offset,
            value,
            unchecked,
            ..
        } => {
            let _ = write!(out, "cstore(l{},u={unchecked},", cage.0);
            hash_pure_canonical(offset, out);
            out.push(',');
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::WithLock {
            root,
            mutable,
            binding,
            init_call,
            out_dst,
            body,
            ..
        } => {
            let _ = write!(out, "with(l{},m={mutable},b=l{},o={out_dst:?},", root.0, binding.0);
            if let Some(ic) = init_call {
                hash_stmt_canonical(ic, out);
            }
            out.push('{');
            for s in body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("});");
        }
        IrStmt::Match {
            scrutinee,
            sum,
            arms,
            ..
        } => {
            let _ = write!(out, "match(s{},", sum.0);
            hash_pure_canonical(scrutinee, out);
            out.push('{');
            for a in arms {
                let _ = write!(out, "arm({:?},{:?}):", a.variant, a.bindings);
                for s in &a.body {
                    hash_stmt_canonical(s, out);
                }
            }
            out.push_str("});");
        }
        IrStmt::Tailcall {
            callee_name,
            callee_id,
            args,
            ..
        } => {
            let _ = write!(out, "tcall({callee_name},{callee_id:?},");
            for (m, a) in args {
                let _ = write!(out, "{m:?}:");
                hash_pure_canonical(a, out);
                out.push(',');
            }
            out.push_str(");");
        }
        IrStmt::Give { value, .. } => {
            out.push_str("give(");
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::Fail { value, .. } => {
            out.push_str("fail(");
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::Break(_) => out.push_str("brk;"),
        IrStmt::Continue(_) => out.push_str("cont;"),
        IrStmt::Call {
            dst,
            callee,
            args,
            is_try,
            on_err_drops,
            requires_unchecked,
            ..
        } => {
            let _ = write!(
                out,
                "call({dst:?},f{},try={is_try},ru={requires_unchecked},drops={on_err_drops:?},",
                callee.0
            );
            for (m, a) in args {
                let _ = write!(out, "{m:?}:");
                hash_pure_canonical(a, out);
                out.push(',');
            }
            out.push_str(");");
        }
        IrStmt::BuiltinCall {
            dst,
            name,
            args,
            on_err_drops,
            requires_unchecked,
            ..
        } => {
            let _ = write!(
                out,
                "bcall({dst:?},{name},ru={requires_unchecked},drops={on_err_drops:?},"
            );
            for (m, a) in args {
                let _ = write!(out, "{m:?}:");
                hash_pure_canonical(a, out);
                out.push(',');
            }
            out.push_str(");");
        }
        IrStmt::SwitchInt {
            scrutinee,
            arms,
            default,
            ..
        } => {
            out.push_str("switch(");
            hash_pure_canonical(scrutinee, out);
            out.push('{');
            for a in arms {
                let _ = write!(out, "case({:?}):", a.values);
                for st in &a.body {
                    hash_stmt_canonical(st, out);
                }
            }
            out.push_str("def:");
            for st in default {
                hash_stmt_canonical(st, out);
            }
            out.push_str("});");
        }
        IrStmt::DropLocal { local, .. } => {
            let _ = write!(out, "drop(l{});", local.0);
        }
        IrStmt::Return { value, .. } => {
            out.push_str("ret(");
            if let Some(v) = value {
                hash_pure_canonical(v, out);
            }
            out.push_str(");");
        }
    }
}

pub(crate) fn hash_pure_canonical(e: &PureExpr, out: &mut String) {
    match e {
        PureExpr::Int(n, ty, _) => {
            let _ = write!(out, "i({n}:{ty:?})");
        }
        PureExpr::Float(v, ty, _) => {
            let _ = write!(out, "f({:016x}:{ty:?})", v.to_bits());
        }
        PureExpr::Bool(b, _) => {
            let _ = write!(out, "b({b})");
        }
        PureExpr::Byte(b, _) => {
            let _ = write!(out, "u8({b})");
        }
        PureExpr::RomRef {
            defining_mod,
            name,
            len,
            ..
        } => {
            let _ = write!(out, "rom({defining_mod}::{name}:{len})");
        }
        PureExpr::Local(l, _, _) => {
            let _ = write!(out, "l{}", l.0);
        }
        PureExpr::SliceLen { slice, .. } => {
            let _ = write!(out, "len(l{})", slice.0);
        }
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            let _ = write!(out, "ctor({:?}", e.ty());
            if let PureExpr::SumLit { variant, .. } = e {
                let _ = write!(out, ".{variant}");
            }
            for field in fields {
                out.push(',');
                hash_pure_canonical(field, out);
            }
            out.push(')');
        }
        PureExpr::FieldGet {
            base, field_idx, ..
        } => {
            out.push_str("fg(");
            hash_pure_canonical(base, out);
            let _ = write!(out, ".{field_idx})");
        }
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            unchecked,
            ..
        } => {
            let _ = write!(out, "bin({op:?},u={unchecked},");
            hash_pure_canonical(lhs, out);
            out.push(',');
            hash_pure_canonical(rhs, out);
            out.push(')');
        }
        PureExpr::ByteStr(bs, _) => {
            let _ = write!(out, "bs({bs:?})");
        }
        PureExpr::ContainerLen { container, .. } => {
            let _ = write!(out, "clen(l{})", container.0);
        }
        PureExpr::Unary {
            op,
            expr,
            ty,
            unchecked,
            ..
        } => {
            let _ = write!(out, "un({op:?}:{ty:?},u={unchecked},");
            hash_pure_canonical(expr, out);
            out.push(')');
        }
        PureExpr::Cast {
            expr,
            to,
            sign_ext_bits,
            ..
        } => {
            let _ = write!(out, "cast({to:?},sext={sign_ext_bits},");
            hash_pure_canonical(expr, out);
            out.push(')');
        }
        PureExpr::ResultVal(ty, _) => {
            let _ = write!(out, "res({ty:?})");
        }
        PureExpr::WhenIs {
            scrutinee,
            sum,
            variant,
            bindings,
            body,
            ..
        } => {
            let _ = write!(out, "when(s{}.v{}:{bindings:?},", sum.0, variant);
            hash_pure_canonical(scrutinee, out);
            out.push(',');
            hash_pure_canonical(body, out);
            out.push(')');
        }
        PureExpr::Forall {
            vars, guard, body, ..
        } => {
            let _ = write!(out, "forall({vars:?},");
            hash_pure_canonical(guard, out);
            out.push(',');
            hash_pure_canonical(body, out);
            out.push(')');
        }
        PureExpr::FixedZero { elem, len, .. } => {
            let _ = write!(out, "fzero({elem:?},{len})");
        }
        PureExpr::Hole { expected, .. } => {
            let _ = write!(out, "hole({expected:?})");
        }
        PureExpr::ErrorWrap {
            inner,
            expected,
            actual,
            ..
        } => {
            let _ = write!(out, "err({expected:?}!={actual:?},");
            hash_pure_canonical(inner, out);
            out.push(')');
        }
    }
}

// Numeric slots are internal to a module. The shared K declaration is
// identified by its defining sibling and the exported name.
pub(crate) fn public_type(module: &IrModule, ty: Ty, out: &mut String) {
    // @ref LLP 0043.021#borrow-across-a-call — arena-only dependencies also carry an origin.
    if let Some(id) = ty.k_record_dependency() {
        let r = module.record(id);
        if module.closed_calls && (r.is_pub || r.defining_mod.is_some()) {
            // @ref LLP 0043.025.002#imported-declarations — the same
            // nominal element can be passed by value, read or edited.
            match ty {
                Ty::Arena(_) => out.push_str("arena-of-"),
                Ty::SlabView(_) => out.push_str("rows-of-"),
                Ty::RowEdit(_) => out.push_str("edit-rows-of-"),
                _ => {}
            }
            let _ = write!(out, "record({:?},{:?})", r.origin(&module.name), r.name);
            return;
        }
    }
    let _ = write!(out, "{ty:?}");
}
