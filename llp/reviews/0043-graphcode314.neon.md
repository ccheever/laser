# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode314.txt, SHA-256 595e2e829b7bfacab5359d10f47ba0b295179a84695080f7ba4597cb1ce9fec7

### Independent Code Review — LLP 0043.028 (.000 / .001 / .002)

*(Read-only review from the provided packet only; no ratification.)*

Overall, the core design of all three experiments is clean: forwarding keys on `(template, target)` pairs without recursion on the compiler stack, `OperationOrigin` travels with `IrFunction` across reordering, `apply_sites` stages flag writes until full-module validation succeeds, and the existing verifier APIs (`replay_sized`, `apply_lean_mask_fail_closed`) remain backwards-compatible.

Below are the actual findings from the diff, followed by verified invariants and performance analysis.

---

### Findings

#### 1. Verifier reporting: `CageLoad` / `CageStoreBarrier` sites can be counted as approved while forced `unchecked = false`
* **Where:** `crates/laser-verify/src/lean_mask.rs` (`apply_sites`, `apply_stmts_mask`, lines 407–420 and 560–570).
* **Issue:** `apply_stmts_mask` records `CageLoad` and `CageStoreBarrier` `site_id`s in `owned` (so they count toward `total_sites`), but unconditionally stages `pending.push((unchecked, false))` to enforce the fail-closed rule that cage operations are never unchecked. However, `apply_sites` only checks `approved.is_subset(&owned)` and then reports `approved_sites: approved.len() as u32`. If a buggy or tampered Lean mask includes a `CageLoad` or `CageStoreBarrier` `site_id`, `apply_sites` accepts the mask, leaves `unchecked = false` in IR, and falsely reports that site as approved in `LeanFunctionCounts` (and `lean_functions` JSON).
* **Concrete repro:**
  ```rust
  // Given a module with one `cage_load` at site_id 0 and a LeanCheckMask
  // with fn_masks[0].approved_sites = vec![0], approved_sites = 1, total_sites = 1:
  let counts = apply_lean_mask_counted(&mut m, &mask).unwrap(); // currently Ok!
  assert_eq!(counts[0].approved_sites, 1); // reports 1 approved...
  // ...while IrStmt::CageLoad.unchecked is still `false`.
  ```
* **Fix:** Reject any mask that attempts to approve a non-approvable site (consistent with fail-closed validation), by checking `approved.contains(site_id)` in `CageLoad` and `CageStoreBarrier`:
  ```rust
  IrStmt::CageLoad { offset, unchecked, site_id, .. } => {
      if approved.contains(site_id) {
          return Err(format!("Lean approved non-approvable cage site {site_id}"));
      }
      record_site(*site_id, seen)?;
      apply_expr_mask(offset, approved, seen, pending)?;
      pending.push((unchecked, false));
  }
  // Same guard for IrStmt::CageStoreBarrier.
  ```

#### 2. IR validation gap in `template_header`: relies on compact parser for `Slice` element types, scalar `edit` mode, and operation return types
* **Where:** `crates/laser-ir/src/operations.rs` (`template_header`, lines 92–136) and `crates/laser-syntax/src/compact/expressions.rs` (line 106).
* **Issue:** `template_header` checks `Ty::Record(_) if mode == ParamMode::In`, but does not enforce three other RFC 0043.028.001 invariants in IR elaboration:
  1. `Ty::Slice { .. } if name == "Slice" && args.len() == 1` does not check that the slice element is a fixed-width scalar (if `compact::expressions::scalar` accepts `usize`, `fn(Slice[usize]) -> bool` slips through both parser and IR).
  2. `Ty::Scalar(_)` does not check `mode == ParamMode::In`.
  3. `let result = self.resolve_type(ret, ParamMode::In);` is never validated against fixed-width scalars / `Unit` (so non-compact AST or Beam `__kFn` syntax could bypass the "no record results / no borrowed results" rule).
* **Concrete repro (if `scalar("usize")` is true, or via direct AST/Beam):**
  ```text
  fn bad(s: Slice[usize], op: fn(Slice[usize]) -> bool) -> bool:
    return op(s)
  ```
  (Or via non-compact `__kFn[Row, u32]`.)
* **Fix:** Enforce all three checks directly in `template_header`:
  ```rust
  fn is_fixed_scalar(s: ScalarTy) -> bool {
      matches!(
          s,
          ScalarTy::Bool | ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64
              | ScalarTy::I32 | ScalarTy::I64 | ScalarTy::F32 | ScalarTy::F64
      )
  }
  // For result:
  if !matches!(result, Ty::Scalar(s) if s == ScalarTy::Unit || is_fixed_scalar(s)) {
      return Err("operation result must be Unit or a fixed-width scalar");
  }
  // In the input match:
  match input {
      Ty::Scalar(s) if mode == ParamMode::In && is_fixed_scalar(s) => {}
      Ty::Slice { elem, .. } if name == "Slice" && args.len() == 1 && is_fixed_scalar(elem) => {}
      Ty::Record(_) if mode == ParamMode::In => {}
      _ => return Err("expected a fixed-width scalar, scalar slice or Copy record"),
  }
  ```

#### 3. Unused-template error suppressed by any non-error diagnostic
* **Where:** `crates/laser-ir/src/operations.rs` (`finish_instances`, line 236).
* **Issue:** `if self.diags.is_empty()` suppresses the unused-template error whenever *any* diagnostic is present, including warnings, whereas `reject_unresolved` in `elaborate.rs` (line 403) checks `!self.diags.iter().any(|d| d.severity == Severity::Error)`. If a module emits a warning before `finish_instances`, an unused template will silently pass without `LSR0105`.
* **Fix:**
  ```rust
  if !self.diags.iter().any(|d| d.severity == crate::Severity::Error) {
  ```

---

### Checked Invariants & One Unverified Check-Item

* **Silent wrong code / argument evaluation & snapshots:** `lower_call_expr` (`elaborate_calls.rs`) strips only the compile-time slot (`Some(j) != skip`), aligns runtime args 1-to-1 with `concrete.params`, and runs `sequence_before` on prior `ParamMode::In` operands before later argument side effects—preserving value snapshots for indirect Copy records.
* **Target shadowing & forwarding isolation:** Forwarding compares `outer.inputs == expected.inputs && outer.result == expected.result` before substituting `&op.origin.target`, and binds `Binding.target` from `self.fn_by_name[&target]` when elaborating each instance. A local in a forwarding template with the target's spelling cannot hijack the call, and anonymous signatures stay anonymous.
* **Cycle detection & deterministic order:** `order_instances` uses Kosaraju's SCC over `edges` + `callers`, rejecting any SCC containing an instance that has an intra-SCC edge (including self-loops and cycles through ordinary helpers). Sorting by `(a.span.start, &a.name)` before DFS makes instance ordering invariant to call order.
* **Ownership & verifier rollback:** `apply_sites` stages all `*unchecked` / `*requires_unchecked` mutations in `pending` and commits only after checking dense `fn_id == i`, `cutpoints_ok`, site ownership, `approvals == mask.approved_sites`, and `seen_sites.len() == mask.total_sites`.
* **Unverified check-item (regarding the sorting residual regression):** `crate::sizes::visit_calls` is not in this packet. Because `order_instances` reorders *all* functions in any module with templates (and Lean's `checkModuleMaskAux` only exposes `certifiedEns` from earlier functions), verify that `sizes::visit_calls` traverses every call-bearing `IrStmt` variant (e.g. `WithLock.init_call`, `Tailcall` if reachable in K). If any call edge is missed by `visit_calls`, `order_instances` can place a callee after its caller and silently drop its postcondition in Lean.

---

### Challenging Rust Comparisons & Making K Faster While Preserving Guarantees

1. **Where Rust comparisons are often skewed:**
   * **Stateless dispatch parity is real, but inlining is the actual differentiator:** K's static monomorphization of `(template, target)` matches Rust's `F: Fn(T) -> bool` on eliminating indirect calls and vtables. However, Rust's real speed advantage in heap-sift / comparator workloads comes from LLVM inlining tiny comparators and collapsing forwarding chains (`outer -> relay -> leaf -> cmp`) into the hot loop. Without inlining, K pays a direct call per comparison *and* per-relay hop.
   * **Borrowing vs. value-snapshot copies:** Rust's borrow checker forbids `cmp(w, increment(&mut w))`, forcing callers to avoid aliasing and pass `&SpacePick` by reference with zero copying. K's `sequence_before` preserves deterministic left-to-right value semantics by snapshotting `w` before the later edit—which is safer/simpler at the language level, but copies large `Copy` records at call boundaries unless eliminated in codegen.
   * **Proof-carrying check elimination vs. heuristic optimizer:** Rust still emits bounds checks on slice indexing whenever LLVM fails to prove them away (and checked arithmetic requires explicit `.checked_add()`). K's Lean mask (`unchecked = true`) can eliminate *both* bounds and overflow checks soundly, which is an advantage Rust does not have—provided the function split doesn't hide facts from Lean.

2. **Ways K could be faster while preserving all guarantees (determinism, exact semantics, fail-closed Lean verification):**
   * **Hidden `const` pass-by-reference for read-only large `Copy` records (`ParamMode::In`):** Because K's ownership/loan rules already prohibit aliasing an `in` record with an `edit` parameter, and `sequence_before` already snapshots arguments if a later argument mutates the source, codegen can lower `in` record parameters above the register threshold (e.g. `> 16` bytes like `SpacePick` / `Wide`) as `const T*` instead of copying by value on every comparator call—preserving exact value semantics with zero extra copies.
   * **IR-level inlining of acyclic forwarding relays and small pure leaf targets:** Because `order_instances` already proves all operation instances are acyclic, inlining single-call forwarding relays and small pure leaf targets (`by_id`, `by_dist`) before Lean verification (or in a verified IR pass) is guaranteed to terminate and preserve ANF evaluation order. This simultaneously removes call overhead, enables SROA on record fields, and exposes the comparator's body directly to Lean inside the heap-sift loop—reducing `residual_sites` without requiring boilerplate `ensures` on tiny helpers.
   * **Targeted residual burn-down using `lean_functions`:** Use the new per-function `lean_functions` output (`template` + `target` + `residual_sites`) to target hot-loop specializations (like the two spatial-heap sifts and the sorting regression) and eliminate runtime bounds/overflow checks via stronger loop invariants or contracts—giving K a structural speed edge over Rust's unchecked-vs-bounds-checked tradeoff while keeping full memory and arithmetic safety.
