# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweeptest63.txt, SHA-256 7b2a225d8b38a9a6f472810bdb57933ee01217401021d81f2e05c8b16ca18fe6

**Substantive Correctness & Interpretation Flaws**

1. **Confounded benchmark & RFC violation (`sweep.py`)**: `grouped()` strips `certify no_alloc`, and `--asm` forces checks (so `portable` adds `--force-all-checks` to match), violating the RFC’s “release mode without instrumented fuel.” This penalizes `exact`’s outer loop and run scanner, explaining why `exact` is 24–29% slower than unsplit `carry` and 23–33% slower than split Rust, so `exact/portable` (0.753–0.768) only beats a slowed baseline. *Fix:* decouple `--asm` from forced checks, keep `certify no_alloc`, and use identical release check elimination across all variants.
2. **Disconnected Lean proof (`Sweep.lean`)**: `execute` never decodes `code`, steps a PC, or models flat memory or cursors; it folds `Op` over pre-sliced `List Columns` against a hand-written `transfer` (not K IR). Wrong branch offsets or pointer arithmetic in `code` would not falsify `complete`. *Fix:* formalize semantics over decoded `code` words with explicit PC/branch transitions and disjoint word-addressed memory, linking `transfer` to K IR.
3. **Checker/codegen hardening (`mod.rs`)**: `validate()` omits bounds assertions on column/lane counts (`Terms` IDs assume ≤4 columns, ≤8 lanes), and `render()` emits `.text` without `.previous`. *Fix:* assert 1..=4 columns and 1..=4 pairs in `validate()`, and restore the assembler section.

**Challenging the Rust Comparisons**
Split Rust (`sweep_compare.rs` + non-LTO `sweep_call.c`) is handicapped: each run pays redundant slice checks, two non-inlined calls (`apply_run` → `reference_sweep`), a `hand` branch, and two 64-byte `memcpy`s; `compiled` lacks `restrict` and is `noinline`; `MODE 0` zips four `rchunks_exact` iterators instead of inline `[u64; 4]` rows or `std::arch::aarch64` NEON. Flat Rust (`walk_graph.rs`) still pays bounds checks on indirect `incoming[t/4]` loads and scalar joins.

**How K Can Beat Rust (Same Guarantees)**
- Restore release check elimination in `solve` and the scanner.
- Eliminate per-run call/pack/guard overhead: inline the verified loop (keeping `v0..v3` live across joins) or gate dispatch by minimum run length, discharging `sweep`’s guards from `solve`’s proven bounds.
- Use `valid()` proofs to eliminate checked indirect `incoming`/`edges` loads safely, and vectorize join/handler rows.
