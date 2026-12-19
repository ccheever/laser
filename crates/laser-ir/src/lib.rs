//! Laser v2 stratified ANF `TypedIR`, Hazelnut total elaboration, 3-level privilege lattice,
//! Tier-0 Laws 1–6 checker, and Bradley–Manna–Sipma `forall` decidability linter.
//!
//! @ref LLP 0011.000#3-canonical-typedir--hazelnut-total-elaboration — TypedIR crate

pub mod aggregates;
pub mod builtins;
mod constants;
mod sizes;
mod validated;
pub mod columns;
#[cfg(test)]
mod validated_tests;
mod operations;
mod constructors;
pub mod drops;
pub mod elaborate;
mod byte_window;
mod elaborate_calls;
mod elaborate_expr;
mod elaborate_stmt;
mod field_edits;
mod field_reads;
mod fixed_fields;
pub mod ir;
pub mod laws;
mod laws_audit;
mod laws_ctrl;
mod k_program;
mod shared_records;
pub use k_program::{k_interface, load_k_host, load_k_kernel_graph, load_k_owner, load_k_program, load_k_selection, native_k_interface};
pub mod module_graph;
mod local_reads;
mod loan_ends;
mod view_origins;
mod loop_writes;
pub use loop_writes::{visit_loop_writes, visit_operand_writes};
mod moves;
mod proof_args;
pub use proof_args::{ProofTraceSchedule, RecordProjection};
mod row_loans;
mod sequence;
pub mod site_ids;
pub mod forward;
pub mod types;

#[cfg(test)]
mod ownership_tests;

pub use aggregates::{Aggregate, TypeDefs};
pub use builtins::{lookup_pure_builtin, pure_builtin_int_bounds, PureBuiltinSpec, PURE_BUILTINS};
pub use drops::insert_explicit_drops;
pub use elaborate::{elaborate_for_width, elaborate_joined_k, elaborate_k, elaborate_source, elaborate_source_with_imports};
pub use ir::*;
pub use laws::check_tier0;
pub use laws_audit::summarize_locks_map;
pub use module_graph::{
    elaborate_program, extract_interface, load_program_dir_with_std, load_program_from_disk,
    load_program_from_disk_with_std, resolve_std_dir, ExportedFn, ExportedRecord, ExportedSum,
    ModuleInterface, ProgramIr,
};
pub use site_ids::{assign_site_ids, collect_module_site_ids};
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;

    // @ref LLP 0034.007#mixed-integer-widths — contracts and runtime
    // comparisons must send the same widths to the verifier.
    #[test]
    fn integer_operands_agree_in_contracts_and_bodies() {
        let src = r#"fn f(in x: u64, in k: u32) -> u64
  requires: ((0 | x) == x)
  ensures: (result == (x | 0))
{
  let y = (0) | x
  let z = (1 | (2 | x)) >> k
  return (~0 & y) | (z & 0)
}
"#;
        let m = elaborate_source("width", src);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let f = &m.functions[0];
        let u64_ty = Ty::Scalar(ScalarTy::U64);
        for expr in [&f.requires[0], &f.ensures[0]] {
            let PureExpr::Binary { lhs, rhs, .. } = expr else {
                panic!("{expr:?}")
            };
            assert_eq!((lhs.ty(), rhs.ty()), (u64_ty, u64_ty));
            let nested = if matches!(**lhs, PureExpr::Binary { .. }) {
                lhs
            } else {
                rhs
            };
            let PureExpr::Binary { lhs, rhs, .. } = &**nested else {
                panic!("{nested:?}")
            };
            assert_eq!((lhs.ty(), rhs.ty()), (u64_ty, u64_ty));
        }
        for bad in [
            src.replace("0 | x", "k | x"),
            src.replace("result == (x | 0)", "result == k"),
            src.replace("x | 0", "x | k"),
            src.replace("(0) | x", "(1 + 2) | x"),
            src.replace("(0) | x", "x | k"),
            src.replace("(0) | x", "k | x"),
            src.replace("(0) | x", "k | 4294967296"),
            src.replace("0 | x", "(-1 | as_i32(k)) | x"),
            src.replace("let y = (0) | x", "var y = x\n  y += k"),
            format!(
                "const SMALL: u32 = 0\n{}",
                src.replace("(0) | x", "SMALL | x")
            ),
        ] {
            let m = elaborate_source("bad", &bad);
            assert!(
                m.diagnostics.iter().any(|d| d.code == "LSR0105"),
                "{bad}\n{:?}",
                m.diagnostics
            );
        }
    }

    #[test]
    fn accepts_valid_slab_scan_and_computes_ibsl_layout() {
        let src = r#"slab MessageRow {
  id: u64
  channel_id: u32
  score: f64
  author_off: u32
  author_len: u32
}

pub fn filter_messages(
  in slab: SlabView[MessageRow],
  in channel: u32,
  in min_score: f64,
  out out_ids: Slice[u64],
) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: out_ids.len >= slab.len
  ensures: result <= slab.len
{
  var count: u32 = 0
  for i in 0 .. slab.len {
    invariant count <= i
    let row = slab.at(i)
    if (row.channel_id == channel) && (row.score >= min_score) {
      out_ids.set(count, row.id)
      count += 1
    }
  }
  return count
}
"#;
        let m = elaborate_source("slab_scan", src);
        assert!(!m.has_errors(), "unexpected diags: {:?}", m.diagnostics);
        let row = &m.records[0];
        // id: 0..8, channel_id: 8..12, score: 16..24, author_off: 24..28, author_len: 28..32 -> 32B (8B-aligned)
        assert_eq!(row.size, 32);
        assert_eq!(row.align, 8);
        assert_eq!(row.fields[2].offset, 16);
    }

    #[test]
    fn enforces_laws_1_to_6_and_bms_linter_in_one_pass() {
        let bad = r#"record BadViewHolder {
  escaped: Slice[u8]
}

fn bad_view_return(in x: Slice[u8]) -> Slice[u8] {
  return x
}

fn bad_no_gc(inout vm: IbexRealm, move raw: Own[ByteBuf], inout alloc: AllocCap) -> HostArenaLease
  facets: no_gc
{
  return lease_arena(inout vm, move raw, inout alloc)
}

fn bad_bms(in a: Slice[u32], in n: u32) -> bool
  requires: forall i where (0 <= i) && (i + 1 < n) => a.at(i) <= a.at(i + 1)
{
  return true
}

fn bad_linear_leak(move f: FrameBuffer[u64]) -> u32 {
  return 0
}
"#;
        let m = elaborate_source("bad_laws", bad);
        let codes: Vec<&str> = m.diagnostics.iter().map(|d| d.code).collect();
        assert!(codes.contains(&"LSR1001"), "missing Law 1/2 escaped view: {codes:?}");
        assert!(codes.contains(&"LSR1002"), "missing Law 1a missing project root: {codes:?}");
        assert!(codes.contains(&"LSR1006"), "missing Law 3 no_gc calling may_gc: {codes:?}");
        assert!(codes.contains(&"LSR2012"), "missing BMS guard arith: {codes:?}");
        assert!(codes.contains(&"LSR2014"), "missing BMS body a[i+1]: {codes:?}");
        assert!(codes.contains(&"LSR1005"), "missing Law 4 linear leak: {codes:?}");
    }

    #[test]
    fn enforces_named_args_and_catches_swapped_labels() {
        let src = r#"fn target(in a: u32, in b: u32) -> u32 {
  return a + b
}

fn caller() -> u32 {
  let x = target(1, 2)
  let y = target(b: 1, a: 2)
  return x + y
}
"#;
        let m = elaborate_source("named", src);
        let codes: Vec<&str> = m.diagnostics.iter().map(|d| d.code).collect();
        assert!(codes.contains(&"LSR0108"), "expected missing named arg: {codes:?}");
        assert!(codes.contains(&"LSR0109"), "expected swapped named arg: {codes:?}");

        // Imported-module calls MUST also enforce arity (`LSR0106`), mode (`LSR0107`),
        // labels (`LSR0109`), and argument types (`LSR0105`), and call-scoped temp `.as_slice()`
        // MUST release its Shared lock after a first-class-returning call (`LLP 0017.001`).
        let mut sources = std::collections::BTreeMap::new();
        sources.insert(
            "lib".to_string(),
            "pub fn helper(inout dst: MutSlice[u8], in pos: u32, in src: Slice[u8]) -> u32 { return pos }\n"
                .to_string(),
        );
        sources.insert(
            "app".to_string(),
            r#"use lib.{helper}
fn consume(in s: Slice[u8]) -> u32 { return s.len }
fn ok_temp_as_slice() -> u32 {
  var a: FixedArray[u8, 4] = fixed_new()
  let n: u32 = consume(a.as_slice())
  a.set(0, 1)
  return n
}
fn bad_imported_calls(inout buf: MutSlice[u8]) -> u32 {
  var p: u32 = 0
  let r1: u32 = helper(inout buf: buf, inout pos: p)
  return r1
}
"#
            .to_string(),
        );
        let prog = elaborate_program(&sources);
        let app = prog.modules.iter().find(|m| m.name == "app").unwrap();
        let app_codes: Vec<&str> = app.diagnostics.iter().map(|d| d.code).collect();
        assert!(app_codes.contains(&"LSR0106"), "missing arity check LSR0106: {app_codes:?}");
        assert!(app_codes.contains(&"LSR0107"), "missing mode check LSR0107: {app_codes:?}");
        assert!(app_codes.contains(&"LSR0109"), "missing label check LSR0109: {app_codes:?}");
        assert!(
            !app_codes.contains(&"LSR1003"),
            "call-scoped temp as_slice must release lock: {:?}",
            app.diagnostics
        );
    }

    #[test]
    fn distinguishes_linear_protocol_tokens_from_affine_raii_and_enforces_dag_hygiene() {
        use std::collections::BTreeMap;
        // 1. Affine RAII (`Own[ByteBuf]`, `Arena[T]`) auto-drops on early `fail`, while
        //    linear protocol token (`FrameBuffer`) MUST still be explicitly consumed!
        let src = r#"sum E { Bad }

fn affine_auto_drops(move buf: Own[ByteBuf], in flag: bool) -> u32
  facets: fail[E]
{
  if flag {
    fail E.Bad
  }
  return 1
}

fn affine_use_after_move(move buf: Own[ByteBuf], inout alloc: AllocCap) -> u32 {
  free_buf(move buf, inout alloc)
  free_buf(move buf, inout alloc)
  return 0
}
"#;
        let m = elaborate_source("raii", src);
        // `affine_auto_drops` must have ZERO errors; `affine_use_after_move` must fire LSR1005!
        let errs: Vec<(&str, &str)> = m
            .diagnostics
            .iter()
            .map(|d| (d.code, d.message.as_str()))
            .collect();
        assert_eq!(errs.len(), 1, "expected only use-after-move error, got: {errs:?}");
        assert_eq!(errs[0].0, "LSR1005");

        // 2. Cyclic imports (`LSR0201`) and unused imports (`LSR0202`) caught in `elaborate_program`!
        let mut cyc = BTreeMap::new();
        cyc.insert("a".into(), "use b.{B}\npub record A { x: u32 }\n".into());
        cyc.insert("b".into(), "use a.{A}\npub record B { y: u32 }\n".into());
        let p = elaborate_program(&cyc);
        assert!(
            p.diagnostics.iter().any(|d| d.code == "LSR0201"),
            "expected cyclic import error LSR0201"
        );
        assert!(
            p.modules.iter().any(|m| m.diagnostics.iter().any(|d| d.code == "LSR0202")),
            "expected unused import error LSR0202"
        );
    }

    #[test]
    fn inserts_explicit_droplocal_with_uniform_move_and_compositional_linearity() {
        // 1. Uniform-move rule (`LLP 0014 §1.1`): moving an AffineRaii local on only ONE branch
        //    inserts an explicit `DropLocal` on the sibling non-moving branch (zero drop flags!),
        //    and an early `fail` drops it before `Fail`!
        let src = r#"sum E { Bad }

fn branch_move(move buf: Own[ByteBuf], in take: bool, in abort: bool, inout alloc: AllocCap) -> u32
  facets: fail[E]
{
  if abort {
    fail E.Bad
  }
  if take {
    free_buf(move buf, inout alloc)
  } else {
    let x: u32 = 1
  }
  return 0
}
"#;
        let m = elaborate_source("drops_test", src);
        assert!(!m.has_errors(), "unexpected errors: {:?}", m.diagnostics);
        let f = &m.functions[0];
        // First `if abort` must contain `DropLocal(buf)` right before `Fail`!
        let IrStmt::If { then_body: abort_then, .. } = &f.body[0] else {
            panic!("expected abort if");
        };
        assert!(
            matches!(abort_then.as_slice(), [IrStmt::DropLocal { .. }, IrStmt::Fail { .. }]),
            "expected DropLocal before Fail, got: {abort_then:?}"
        );
        // Second `if take` moves `buf` in `then`, so `else` MUST end with `DropLocal(buf)`!
        let IrStmt::If { then_body, else_body, .. } = &f.body[1] else {
            panic!("expected take if");
        };
        assert!(
            !then_body.iter().any(|s| matches!(s, IrStmt::DropLocal { .. })),
            "moving branch must not drop `buf`: {then_body:?}"
        );
        assert!(
            matches!(else_body.last(), Some(IrStmt::DropLocal { .. })),
            "non-moving branch must end with explicit DropLocal (zero drop flags): {else_body:?}"
        );

        // 2. Compositional linearity (`LLP 0014 §1.1 #3`): an `Arena[T]` whose element record `T`
        //    holds a `LinearProtocol` field (`HostArenaLease`) is ITSELF `LinearProtocol` on
        //    normal paths — letting it fall out of scope MUST fail Tier 0 (`LSR1005`) and MUST
        //    NEVER silently elaborate a normal-path `DropLocal`!
        let bad_lin_container = r#"record LeaseBox {
  lease: HostArenaLease
}

fn leak_linear_arena(move boxes: Arena[LeaseBox]) -> u32 {
  return 0
}
"#;
        let m2 = elaborate_source("comp_lin", bad_lin_container);
        assert!(
            m2.diagnostics.iter().any(|d| d.code == "LSR1005"),
            "expected LSR1005 for unconsumed Arena[LeaseBox], got: {:?}",
            m2.diagnostics
        );
        assert!(
            !m2.functions[0].body.iter().any(|s| matches!(s, IrStmt::DropLocal { .. })),
            "must NEVER silently insert DropLocal on a container holding LinearProtocol!"
        );

        // 3. `LLP 0015.001 §2` (Fable Pass 2 #3): a live `LinearProtocol` resource CANNOT remain
        //    live across a propagating fallible `try` call (`LSR1005`), while an `AffineRaii`
        //    arena populates `on_err_drops` explicitly on the `IrStmt::Call`!
        let lin_try = r#"sum E { Bad }
fn may_fail(in x: u32) -> u32
  facets: fail[E]
{
  if x == 0 { fail E.Bad }
  return x
}

fn bad_lin_across_try(move f: FrameBuffer[u64], in x: u32) -> u32
  facets: fail[E]
{
  let v: u32 = try may_fail(x)
  discard(move f)
  return v
}

fn ok_arena_across_try(in x: u32) -> u32
  facets: fail[E]
{
  var a: Arena[u32] = arena_new(4096)
  let _ok: bool = a.push(1)
  let v: u32 = try may_fail(x)
  return v +% a.len
}
"#;
        let m3 = elaborate_source("lin_try_test", lin_try);
        assert!(
            m3.diagnostics
                .iter()
                .any(|d| d.code == "LSR1005" && d.message.contains("fallible `try` call")),
            "expected LSR1005 for linear token live across `try`, got: {:?}",
            m3.diagnostics
        );
        // Verify `ok_arena_across_try` populated `on_err_drops = [a]` on the `try may_fail(x)` Call!
        let ok_fn = m3.functions.iter().find(|f| f.name == "ok_arena_across_try").unwrap();
        let has_err_drop = ok_fn.body.iter().any(|s| match s {
            IrStmt::Call { on_err_drops, .. } => !on_err_drops.is_empty(),
            _ => false,
        });
        assert!(has_err_drop, "expected explicit on_err_drops on try Call in TypedIR!");
    }
}

#[cfg(test)]
mod fixed_arrays {
    use super::*;

    #[test]
    fn fixed_length_and_read_only_storage_are_enforced() {
        let source = "const SIZE: u64 = 10000\nfn f() -> u32 {\n  var a: FixedArray[u32, SIZE] = fixed_new()\n  a.set(1, 3)\n  return a.at(1)\n}\n";
        let check = |s: &str| elaborate_source("array", s);
        let valid = check(source);
        assert!(!valid.has_errors(), "{:?}", valid.diagnostics);
        for size in ["0", "1048577", "4294967297"] {
            let m = check(&source.replace("10000", size));
            assert!(
                m.diagnostics.iter().any(|d| d.code == "LSR0102"),
                "{size} {:?}", m.diagnostics
            );
        }
        let wrong = check(&source.replace("[u32, SIZE]", "[Slice[u32], SIZE]"));
        assert!(wrong.diagnostics.iter().any(|d| d.code == "LSR0102"));
        for stmt in ["a.set(1, 3)", "let view = a.as_mut_slice()"] {
            let m = check(&source.replace("var a", "let a").replace("a.set(1, 3)", stmt));
            assert!(
                m.diagnostics.iter().any(|d| d.code == "LSR1003"),
                "{stmt} {:?}", m.diagnostics
            );
        }
    }
}

#[cfg(test)]
mod constant_tests;

#[cfg(test)]
mod operation_tests;
