# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/reusecode87.txt, SHA-256 0bdbc59a95d0cc58a4c8c5935330ac861f3047b25758f9d559a871a4b4a37f2e

### Concrete Defects (by Severity)
- **High — `slot` mutability and post-loop blind spot (`columns.rs`)**: `project()` neither checks `!v.locals[slot].is_mut` nor forbids `S::Assign` to `slot`, and returns immediately after the first `While`. Reassigning `slot` after the loop would validate `laser_covered == l_{slot}.len` against the wrong slice.
- **High — Benchmark link-hash mismatch (`caller_bench.rs`)**: `field_link()` hashes `leaf.driver`, not the compiled `{prefix}\n{adapter}` unit. Edits in `adapter` or `caller_bench.py`'s `local_entry()` bypass `LASER_ROW_INNER` pairing.
- **Medium — Partial `validated::recheck` (`validated.rs`)**: `recheck()` reruns only `call_errors()`, omitting validator `leaf` and formal-immutability checks if IR changes post-elaboration.
- **Low — Fragile instrumentation and parser (`emit_stmt.rs`, `caller_bench.py`)**: `observe_row` fires on any `Assign` to `cursor` (fails closed, but brittle if `cursor` is reused); `local_entry()`'s brace counter ignores C strings/comments.

### Prioritized Corrections
1. In `columns::project`/`plan`, require `!v.locals[slot].is_mut`, reject writes to `slot`, and forbid/check post-loop `slot`/`cursor` mutations.
2. Hash the exact compiled C units (`{prefix}\n{adapter}`) in `caller_bench.rs`.
3. Have `validated::recheck` re-verify validator `leaf` and parameter invariants.
4. Add unit tests for multi-lane (stride 4), `len == 0`, and unaligned-length buggy validators.

### Component Review & Limitations
- **Loan stability & call paths**: Lexical `Facts` intersection plus `laser_outer` entry disjointness soundly keep validated immutable slices stable across calls (`twice`).
- **C predicates**: Short-circuiting `laser_covered == l_i` (`u32`) avoids `uint64_t` overflow in `laser_covered + stride`; `UINT64_MAX` poisoning fails closed without preempting K `false`/traps.
- **Lean (`RegionFields.lean`)**: `Observed.coverage` is sound, but `Run.observed` remains an assumed premise over one static snapshot. C emission, `laser_covered` semantics, aliasing, and hardware memory remain in the TCB.
- **Tests**: Strong aliasing, path, and tamper tests, but only 1-lane/stride-2 coverage.

### Simpler Sound Route
Replace `columns::project` pattern-matching and duplicate `observe_row` C instrumentation with a **typed table-validation combinator** (or plan-emitted validator): one pass, direct Lean `Observed` correspondence, zero duplicate checks.

### Rust Comparisons & How K Can Beat Rust
Comparing `reused` against shipping/specialized Rust penalizes K with a redundant C audit (unless Clang coalesces it), `laser_outer`/`laser_inner` marshaling, and `check_local` overhead that single-unit Rust avoids. Conversely, safe Rust (`matched`) cannot elide data-dependent indirect index checks (`data[link]`) without `unsafe`. To beat Rust with equal guarantees, K should: (1) drop the duplicate audit via one verified validator pass, (2) inline across the caller–kernel boundary to remove FFI/frame overhead, and (3) exploit Lean-backed elimination of indirect bounds/alignment branches inside the hot loop.

### Missing Evidence
No benchmark measurements (`audit`, `shorter`, `move`, `total`, `live_field_*`, short/long graphs, stack/allocations, both link layouts) and no disassembly confirming whether Clang coalesces `observe_row`.
