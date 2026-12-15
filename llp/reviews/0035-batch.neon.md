# LLP 0035 layout graph review — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent packet with the research, proposals, compiler diff, port and measurements. No reviewer saw a peer response.
**Input:** Laser-Batch.0rF8KE/panel/batch.txt, SHA-256 30c657256071f8352d22a8af9a146123e651d620c414d6f7af06c3ec5887939a
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Verdict**: Experimental viability is **not yet met**. Keep the emitter fix and verification harness, but hold the bounded completion ABI—it regresses key workloads without closing the core performance gap.

### Prioritized Findings

1. **P0 — Missing Host Transfer Guard (`src/owner.rs`)**: Unlike `publish` and `schedule`, `finish_fragment` invokes `self.0.complete(...)` and updates host counts/retirement without `self.transfer()`. An unwind between queue commit and `self.2.set`/`dir.take_fragment` leaves `Store` unpoisoned and desynchronized from the K queue. Furthermore, `model.rs` only verifies successor count and first continuation, leaving Exact3 trace and interruption semantics unproven.

2. **P1 — Bounded Completion Regresses Performance (`timing/summary.csv`)**: Replacing `Writes::stage` produced zero wins and regressed `burst` (+5.2% `kkq` vs `kold`; +4.6% `rrq` vs `rold`) and `retained` (+2.4% `kkq`). Gathering/scattering into a flat 18-word `rows` slice plus `plan_tickets`'s $O(n^2)$ loop costs more than it saves. `kkq` trails `rrq` by 19–31% on `edges`/`insert`/`burst`/`mixed` and +65.1% in isolated `section` (469 vs 279 µs). Because `kkq` vs `rkq` is ~0–2%, count-transition language is not the bottleneck; the gap splits between FFI overhead (`rbq` vs `rrq`: +7–16%) and K's graph/checks (`kkq` vs `kbq`: +9–19%).

3. **P2 — Ergonomics & Syntax Friction (`queue.lsrk`, `fragment_batch.lsrk`)**: `complete` takes 7 positional arguments with bit-flags, magic tags/status codes, and untyped `(id, count, tickets)` triples in `Slice[u32]`. K syntax forces dummy bindings (`let committed=...`, `let consumed=...`), mixes `rows[at]` with `next.at(i)`, and required naming `let n=rows.len/3` to pass Lean's cutpoint check.

4. **P3 — Emitter Fix Is Sound (`emit_stmt.rs`)**: `value_argument` constructs a zero-copy read-only C compound literal from `_ca_{tid}` for local and imported `ParamPassing::Value` calls, preserving mutability isolation and contract guards. Minor gap: indirect calls, `ConstPtr` passing, and the paged backend remain uncovered.

### Fairness of Both Rust Comparisons & How to Beat Rust

- **Direct Rust (`rrq`/`original`) is unfair to K**: `rrq` gets intra-crate Rust ThinLTO inlining, while `kkq` crosses an opaque C-FFI barrier (+7–16% in `rbq` vs `rrq`) with fuel and 162/349 emitted runtime checks (`graph.json`: 0 backend-guarded loops). `original` also differs algorithmically (12.6k vs 8.6k allocations on `edges`, where `kkq` beats `original` by -20.7%).
- **ABI Control (`kbq`/`rbq`) is also unfair to K**: `abi.py` strips fuel, trap/recovery machinery, and Lean/runtime checks, hardcodes 1 slot, and retains Rust's allocator/representation (`new=1688` vs `10192` bytes).
- **Beating Rust without weakening guarantees**: (1) Discharge the 162/349 checks via Lean proofs and backend loop-guarding, and enable Clang/rustc cross-language LLVM ThinLTO to erase the FFI barrier; (2) coarsen the boundary—batch multiple completions per FFI call (or host flat directory slots in K) to eliminate per-fragment gather/scatter and round-trips, extending `edges`'s layout win; (3) fast-path `n <= 2` in `plan_tickets`.

### Keep, Blockers & Decisive Next Test

- **Keep**: `emit_stmt.rs` fix + `effects.rs`/`storage_tests.rs` tests; `model.rs` oracle; paired benchmark harness.
- **Blockers**: Missing `Transfer` guard in `finish_fragment`; `burst`/`retained` regressions; unrun Exact3 interruption tests; fragile positional-triple ABI (typed record slice remains Draft).
- **Decisive Next Test**: Add a `finish_fragment` unwind test, then run a 2×2 ablation on `section`, `mixed`, and `burst` toggling cross-language LLVM ThinLTO and check/fuel elision against `rbq`/`rrq` to isolate boundary cost from check/codegen cost before redesigning the batch boundary.
