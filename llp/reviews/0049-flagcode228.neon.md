# LLP 0049.017.012.000, Selecting values across decisions — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/flagcode228.txt, SHA-256 d914543723f1a47cc11788a8ad5001c92f04898f084d94801e8d46054bd4237b

**Code Review (diff vs `7c966ffe9`)**

- **Path-sensitive flags & helper joins:** `check_paths` tracks `Missing`/`Fresh`/`Split` per physical path, resets on helper entry, unwinds innermost-first on `leave` (including taken exits), and charges both symbolic continuations to the 1024-step budget without adding physical predecessors.
- **ABI W projection & shared transformer:** `Decision.apply` is shared by `machineWith` and `explore`. `compareW`/`compareLow` prove 32-bit Z-flag equivalence, `.select` clips results, `wzr` maps to `0`, and `guard out.isNone` blocks post-output decisions.
- **Independent decoding:** `decodeDecision` fixes all non-operand bits for `cmp` (imm12/reg) and `csel` (`eq`/`ne`), restricting registers to `w0..w15` (plus `wzr` as select source).
- **Neutral identities:** `E.combine` and `E.combine_eval` soundly reduce `+0`, `-0`, `^0`, and `|0` while excluding `0 - x` and `& 0`.
- **Loop boundaries:** `cycleFor` and `check_paths` both initialize `0` and `cut.pc` to `.unset`/`Missing`, preventing flag inheritance across loop cuts.
- **Maintainability:** In `decision.rs::State::enter`, `if writes` short-circuits before `if !reads`. This is safe for `cmp`/`csel`, but a latent hazard if a future instruction both reads and writes `nzcv`.
- **Acceptance blockers:** No correctness bug in the diff, but acceptance is blocked on pending experiments: (1) independent mutation/negative tests (`CSINC`/`CSINV`/`CMN`/shifted/X forms, stale flags, missing helper exports, early exits), (2) accumulator-vs-contribution and `match_key` proofs under the frozen checker, and (3) verified mixed-data speedup with no 0%/100% regression.

**Rust Comparisons & How K Can Beat Rust**

- Comparing scalar K to auto-vectorized iterator Rust (8.4x) conflates branch misprediction with NEON SIMD width. Adding scalar branchless Rust (vectorization disabled) isolates the branch, but still leaves the main gap unaddressed; without a shipping counterpart, only matched-width comparisons are fair.
- With the same guarantees, K can beat scalar Rust via tight `csel`/latency scheduling and multi-accumulator unrolling, and match or beat optimized iterator Rust by extending the Lean model to verified NEON lane reductions (leveraging associative `+`/`^` identities).
