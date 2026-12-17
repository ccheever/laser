# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/compcode94.txt, SHA-256 5aad617c2fe6200d96a51d174ab5891f4390de078a262528e7852996312fe81a

### Concrete Blockers & Issues

1. **Trace/witness desync on unknown calls to `record_result` callees**
   - *Files/Functions:* `crates/laser-verify/src/witness_ctrl.rs` (call lowering), `crates/laser-verify/src/witness.rs` (`serialize_module`), `crates/laser-verify/src/record_args.rs` (`pack_record_results`), `crates/laser-pilot/src/trace_sched.rs` (`projected_source`).
   - *Blocker:* `VarMap::pack` puts a call destination `d` into `record_calls` whenever `callee` is earlier and `result_hint.is_some()`, and `pack_record_results` inserts `d` into `vmap.records` (not `local_var`). If `callee` also has a projected record parameter and a call site fails `accepts_args(args)`, `callee_is_known` becomes `false`: `witness_ctrl.rs` emits `(havoc ((dv lo hi)))` and later `FieldGet` emits `(var dv u32)`. Because `d` is not in `tracked_locals`, Pilot records no oracle event on the unknown call and suppresses the opaque read on `FieldGet` (`projected_source` is `Some`), desynchronizing `--eval-trace` replay.
   - *Fix:* Only project `d` when its call is known (or record the singleton field in Pilot on unknown calls whose `dst` is in `records`), and add a `--eval-trace` test for a `record_result` callee with a rejected record argument.

2. **Direct slice indexing by `RecordId.0`**
   - *File/Function:* `crates/laser-verify/src/record_args.rs` (`pack_record_results`).
   - *Blocker:* `records[record.0 as usize].fields[0].name` bypasses `RecordDef::resolved(records, record)` (used elsewhere), risking panic or wrong field names if `RecordId.0` differs from slice index.
   - *Fix:* Return the resolved `&RecordDef` from `singleton` and use `def.fields[0].name`.

3. **Zero test coverage for `record_result` end-to-end**
   - *Files:* `crates/laser-ir/src/elaborate_expr.rs`, `crates/laser-verify/src/record_args.rs`, `crates/laser-verify/src/witness_stmt.rs`, `crates/laser-pilot/src/lib.rs`.
   - *Gap:* No tests exercise `result.<field>` elaboration, `pack_record_results`, `complete_result` rejection of partially unsupported `ensures`, `Return` record-literal tracing, or loop-carried `record_calls` invalidation.
   - *Fix:* Add positive, negative (incomplete `ensures`, reassigned/non-temp destination, wrong nominal record, loop reuse), and `--eval-trace` tests.

4. **Minor issues**
   - `crates/laser-syntax/src/compact/expressions.rs` (`operation_type`): dead `scalar` closure.
   - `crates/laser-verify/src/record_args.rs` (`select_actual_fields`): does not recurse through `PureExpr::Cast` (completeness gap).
   - `crates/laser-pilot/src/region/flow/claims/preserve.rs` (`transfer`): `bit(N) - bit(VECTOR)` assumes `N < 64` and `lane(q, i)` assumes `i < 2`; add explicit guards/assertions.
