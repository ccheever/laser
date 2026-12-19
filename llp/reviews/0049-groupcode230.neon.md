# LLP 0049.017.012.000, Several source steps per visit — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/groupcode230.txt, SHA-256 75ac247c380ea2d64d2e96aff7b181fc3bd4b2b57ffd5f0788519225748a7297

### Code Review (vs `6171b7474`)

**Verdict: No code blocker.** The diff is clean, scoped, and preserves the trusted kernel boundary.

**Soundness & Correctness**
- **ARM64 encoding/semantics:** `decodeWord` (`0x54000002`/`0x54000003`) correctly maps `b.hs` (`lower=false`) and `b.lo` (`lower=true`) to `.less v k` against `cmp wA, #k` (unshifted 12-bit unsigned immediate). `flag` resets to `.unset` on both edges, matching `decision.rs` (`Self::Fresh => Self::Missing`), preventing stale-flag reuse or `csel`-interleaved guards.
- **Proofs (`sum.lean`, `cursor.lean`, `group.lean`):** `Sums.canonical` is sound for 32-bit wrapping arithmetic. `Group.walk_ok` and `Group.checked_run` properly enforce termination (`used → n < total` on backedges), non-underflowing interval splits (`lo < k ≤ hi`, `0 < lo` before `one`), zero remainder at `exit` (`hi == 0`), and full-width carry projection (`fits_ok`). No new axioms or regressions.

**Coverage, Maintenance & Ambiguity**
- **Completeness boundaries (sound, conservative):** `Sums.binary` only folds subtraction by literals, not general `x - y`. `check` is bounded by depth 256 and `charge 256` per term. At 1.78s / 615MB for 4-way unrolling, deeper `csel` trees or wider unrolls will scale poorly without pure data selects.
- **Maintenance:** Removing the old single-step `induct.lean` theorems in favor of `Group` avoids dead proof code.

**Meaningful Negative Controls**
1. Guard/body mismatch (`cmp w1, #3; b.hs` with 4-way body) and `cmp w1, #0`.
2. Zero-progress backedge and premature exit (`hi > 0`).
3. Missing carry reduction at `done` or mismatched split at `entry`/backedge.
4. `cmp w1, w2` or intervening `csel`/clobber before `b.lo`/`b.hs`.

**Challenging Rust & How K Can Beat It**
Scalar 4-way `ldr`/`csel` will trail LLVM-vectorized Rust (and possibly `ldp`-scheduled unrolled Rust) on long slices. Compare against both order-constrained and unrestricted vectorized Rust across short, odd, and long lengths. With the same guarantees, K can beat Rust by modeling `ldp` and NEON 4-lane ops as 4-step `Group` bodies with proven lane-wise equivalence and associative reduction—eliminating LLVM's vector-prologue overhead on short tails while matching peak throughput on long inputs.
