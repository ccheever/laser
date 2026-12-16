# LLP 0035 layout graph review — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent packet with the research, proposals, compiler diff, port and measurements. No reviewer saw a peer response.
**Input:** Laser-Batch.0rF8KE/panel/batch.txt, SHA-256 30c657256071f8352d22a8af9a146123e651d620c414d6f7af06c3ec5887939a
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Verdict:** viable as an experiment. The completion operation is a correctness shape, not a speedup: K trails direct Rust on all six primary jobs (+1.7% to +30.5%, every interval excludes zero).

**1. Batching bought no time in either language.** `kkq` vs `kold`: nothing faster; burst +5.2% [2.1, 7.3], retained +2.4% [0.6, 8.2]. `rrq` vs `rold` regresses burst the same way (+4.6% [0.6, 7.4]), so gather/copy/scatter is the cost, not K. K counts are at parity (`kkq` vs `rkq`: −1.3% to +2.0%).

**2. Neither Rust comparison is guarantee- or boundary-matched.**
- **Direct:** the section's +65% [59.7, 76.3] pits `include!`d, inlinable Rust against a generated foreign call returning `Result`, with no ABI arm. Rust at `-O` omits the overflow checks, fuel and trap recovery K carries. Half the inputs are six-row all-duplicate worst cases, a quarter end in status 4 (a host panic), none has distinct children. Conversely, `rrq` is forced through K-shaped row marshalling and is itself +13.1% burst, +10.9% insert against shipping: not best Rust.
- **Boundary:** it prices the interface (`rbq` vs `rrq`: +6.8% to +16.1% on insert, edges, mixed, burst). But the control has no traps, fuel or Lean, its own allocator, and is assembled by unasserted `str.replace`. The `kkq` vs `kbq` residual (+18.0 insert, +9.4 edges, +18.7 mixed, +8.6 burst) mixes guarantee cost, codegen and ring structure.

**3. Atomicity and ownership are asserted, not enforced.**
- **Ownership:** retirement is `rows[1]==1`, a host-supplied count. K verifies only front, origin, shape and consistency, so "alone authorizes" overstates.
- **Commit:** after `consume` it is not certified trap-free: it carries `fuel`, a loop and `trim`'s discarded result. `apply_tickets` has no `requires` tying it to a plan, and `finish_fragment` shows no `Transfer` spanning `complete`→scatter.
- **Model gaps:** `model.rs` never uses origin 9 (the tag `complete` itself emits), never reaches an accepted `flags&8` or status 3, and checks only successor count and first continuation. Transposing `exclusion`/`token`/`line` among six adjacent `u32`s would pass.

**4. The emitter fix is correct but placed too low.** Rebuilding the read-only descriptor from the evaluated temporary is right: no copy, no widened access. But it patches two by-value call sites; `let`, return or field sites where `consistent_with` admits the same coercion stay unpatched and untested. An explicit IR reborrow would cover all. The import test never runs its binary and its negative case accepts any exit 1.

**Ergonomics:** nine dead `let` bindings in `complete`, magic status/flag integers, positional triples; `rows.len/3` failed verification until named.

**Beating Rust:** certify the commit `no_trap` and `no_alloc`, using record rows and contracts so Lean discharges the standalone module's 18 residual checks and fuel is charged once against the n≤6 bound. That adds a guarantee Rust cannot state while deleting runtime work checked Rust still pays; then inline across the boundary with cross-language LTO. `graph.json` reports every backend and alias counter at zero, so proofs appear to buy only check elision today.

**Keep:** reserve-before-consume, K counts, the boundary control as a permanent arm, the emitter fix as a stopgap.

**Blockers:** Exact3 trace and interruption tests, the model gaps, the unattributed residual.

**Decisive test:** rerun the section on rows recorded from burst and mixed, crossing {K, Rust with `overflow-checks=on`} × {opaque `extern "C"`, inlined}, plus K under `force_all_checks`. Pre-declare: proof-elided K within ±3% of checked Rust at the same boundary. Pass: attack the boundary. Fail: codegen is the blocker.
