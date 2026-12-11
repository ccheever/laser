# Panel Review — LLP 0017 / LLP 0017.000 (Pass 1): Astra (`gpt-6-astra`, `max`)

- **Family:** OpenAI Codex (Astra)
- **Provider / Runtime:** `codex exec -m gpt-6-astra -c model_reasoning_effort="max" --sandbox read-only`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0017-phase-35-reassessment-and-rfc.pass1.panel-input.md); zero visibility into other panel seats.

---

I recommend revising five fundamental points. These are **[inferred] review judgments** from the frozen drafts.

1. **Law 3 does not establish safety across the proposed FFI boundary (§1.2–1.3).** Preventing Beam from returning or storing a slice does not prevent an `extern fn` from retaining its pointer, mutating borrowed storage, or invoking a callback that invalidates its owner. `no_gc`, `no_alloc`, and `no_trap` do not express these obligations. This matters because the RFC’s lifetime guarantee depends on assumptions that its proposed audit does not explicitly capture.

   Initially expose only audited host wrappers with explicit retention, mutation, ownership, and callback contracts. Record these as trusted memory-safety assumptions alongside the facet assumptions. A transitive `ffi` effect would help make this boundary visible.

2. **The promised bounds-check elimination exceeds what the proposed Octagon facts establish (§1.2).** With three independently varying quantities, `off + len <= slice.len` is not an octagonal constraint: octagons represent constraints involving at most two variables with coefficients ±1. Particular cases can still be proved from stronger bounds or constants. Likewise, `dst.len == len` does not itself prove subsequent indices safe.

   The acknowledged residual check is a valid fallback, but it does not establish the blanket zero-trap library gates. Keep checked slicing, provide a fallible path for routines that must reject invalid ranges without trapping, and demonstrate elimination for particular kernels. Do not expand the verifier merely to preserve a general “100% deletion” promise.

3. **The mandatory Phase 3.5 bundle is broader than the prerequisite for TCB work (§2).** The reported soundness defect becomes bundled with application ownership changes, linking, library development, and agent-experiment repairs. These introduce substantial new semantics immediately before the proposed freeze. The load-bearing assumption—that useful Phase 4 work requires a nearly feature-complete `TypedIR`—does not hold.

   Ship the `inout` repair and ABI regressions first, with necessary compiler decomposition. Begin Phase 4 against an explicitly versioned, supported IR subset. Schedule library extraction, host-loop migration, and authoring experiments independently; extend validation coverage as features arrive. Neither Beam-owned `main()` nor comprehensive protocol libraries should be prerequisites for starting soundness closure.

4. **The observed bug distribution supports attention to Edge 3, but does not select a custom lift-back validator (§1.6; research Crack 5).** Two discovered emitter defects and zero observed verifier miscompilations do not establish comparative residual risk without comparable coverage. More importantly, per-block equivalence alone does not establish mutable-parameter ABI correctness across function and module boundaries—the motivating `inout` failure.

   Start with expanded differential generation and independent ABI conformance checks. Give the translation-validator pilot a concrete feasibility gate: reject both documented miscompilations, including cross-module mutable-parameter failures, using explicitly defined calling and memory semantics. Keep Edge 2 moving while that feasibility is established. The interim tests improve bug detection; they do not remove either edge from the TCB.

5. **The bakeoff is suitable for discovering friction, but insufficient for validating Goal #1 as written (§1.5).** Two agents from the same model family leave model differences and stochastic variation unresolved. The tasks also directly exercise Laser’s proposed library and container advantages, while Rust’s dependency policy is unspecified. Repairing the compiler during measurement changes the treatment being compared. Requiring every two-turn difficulty to be fixed also creates an unbounded prerequisite for Phase 4.

   Treat the first two tasks as an exploratory pilot. Predeclare library access, acceptance criteria, budgets, and exact model/version; run repeated independent trials with frozen toolchains for comparative claims. Separate repair experiments from measurement, and use bounded triage instead of mandatory fixes for every threshold crossing.

My choices for the directional decisions are:

| Decision | Choice | Confidence |
|---|---|---:|
| **1 — Mutable parameter ABI / `restrict`** | Adopt `MutPtr` for mutable value parameters. Keep `MutSlice` by value only with immutable descriptor semantics. Omit `restrict` initially, including in function definitions. | **97/100** |
| **2 — Sub-slices and fixed-array views** | Adopt lexical views with owner-root borrow tracking. Preserve checked or fallible slicing and prove check deletion where the existing domain supports it. | **95/100** |
| **3 — Externs, entry point, tooling** | Keep host-owned `main()` and resource-driving machinery initially. Add narrow audited externs with a transitive `ffi` effect and multi-module `check`/`test`; defer mandatory host-loop migration. | **88/100** |
| **4 — Compiler splits and `std`** | Do the splits and extract existing tested helpers. The four modules are reasonable organizational boundaries, with HTTP/JSON contracts limited to demonstrated behavior; broader protocol coverage needs separate justification. | **92/100** |
| **5 — Agent bakeoff** | Run the two-task friction pilot, then repeated frozen trials for comparative conclusions. Bound the resulting repair work. | **96/100** |
| **6 — Phase 4 priorities** | Choose lighter Edge 3 coverage first plus a bounded translation-validator pilot, while continuing Edge 2. Establish the validator’s ABI and memory coverage before committing to the larger architecture. | **84/100** |
