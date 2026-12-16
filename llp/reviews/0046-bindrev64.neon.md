# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindrev64.txt, SHA-256 a25fe1f5e951c53dc4adbe854991f70149543177847c5b1edc4451848b490661

**Correctness review:** No correctness blockers remain in the revised 0046.042 changes. `check_reverse_exports` closes the round-1 foreign-boundary aliasing gap on both `--portable-blocks` and `--prove-asm`; `Proved::inputs` binds every emitted variant to its proved words, edits, and lanes; and `portable.rs` rejects cursor or parameter mutations inside the step. One minor defense-in-depth nit: `assembly.rs` sets `check_reverse_exports` only when `proof.is_some()`, so non-proved `--asm` still relies on `--force-all-checks` rather than checking `variants` directly.

**Challenging the Rust comparisons:**
- **ABI and wrapper tax:** K pays for an out-of-line assembly call, SIMD-struct marshaling (`result.v[i][j]`), runtime disjointness checks on every `@export_abi` entry, and a retained leaf extent guard even when the caller already validated the span. Optimized and shipping Rust inline the loop, keep state in registers across the caller, and get LLVM `noalias` statically from `&`/`&mut`.
- **Schedule ceiling:** The proved kernel processes one 4-word row per trip with fixed control flow, whereas LLVM can unroll, software-pipeline, or fuse the loop with surrounding solver logic.
- **Boundary asymmetry:** Benchmarking K across `@export_abi` against internal Rust calls charges K for foreign-boundary overlap checks that Rust only pays if exposed over `extern "C"` with matching runtime guards.

**How K could beat Rust with the same guarantees:**
1. **Unroll/pipeline in Lean:** Extend `Reverse.lean` to prove 2x/4x unrolled or software-pipelined multi-row bodies (with a proved tail) to hide NEON `ldp`/`stp` latency where LLVM's scheduler is conservative.
2. **Discharge leaf guards via caller proofs:** Let the caller's Lean mask prove `valid lo hi` once so internal calls enter a proved-precondition leaf without re-checking bounds and stride.
3. **Remove call/marshal overhead:** Emit proved inline assembly or keep `v0..v3` live across caller loops instead of packing and unpacking `result.v` per call.
4. **Amortize export checks:** Pay `check_reverse_exports` once at the outer solver entry, relying on lexical loans for internal batch calls.
