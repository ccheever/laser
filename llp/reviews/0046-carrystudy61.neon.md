# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrystudy61.txt, SHA-256 020bec8dbb6e34c41ade0780c71e732ac10358d8797169a56055f949974c2745

**1. Beat safe Rust via verified bounds elision and stronger carry.**
The Rust comparison cuts both ways: shipping Rust lacks compact indices and single-pass prep, while tuned Rust (`compute_liveness`) uses stronger carry than K—reusing `previous` whenever `a == i + 1` even on joins/handlers, whereas K's `carry` requires `b == NONE && start == end`. Crucially, safe Rust cannot elide bounds checks on data-driven lookups (`incoming[a]`, `incoming[b]`, `incoming[t]`, `&edges[start..end]`). K's `valid()` already proves all offsets and alignments up front. Turning `valid()` into proof-carrying evidence that elides inner-loop bounds checks—plus stronger carry—lets portable K beat an upgraded safe Rust baseline (compact indices, native `RegSet`, stronger carry, single-pass prep) with identical safety guarantees.

**2. Scalar-packed D-lane inputs risk repeating the 35–38% slowdown.**
Naming input vector lanes via four scalar `u64` parameters forces the C bridge to pack/unpack `kpair` (`ins`/`umov`) around every block and relies on Clang to eliminate transfers across the loop back-edge. Leaving `diff` outside the block also forces scalar extraction. Prefer an explicit, portable 128-bit value type (`u64x2`, lowered to `kpair`) so live rows stay in vector registers across ordinary K loops without lane-shuffling.

**3. Address C-bridge and Lean proof hazards first.**
In `laser-emit-c`, read-write vector operands need `"+w"` (never `"=&w"` earlyclobber) with `vN` removed from clobbers. In `MachineResult.lean`, vector inputs require complete-vector lane checks, `(v, lane)` `Nodup`, and handling the 8-arity cap, which a 256-bit row plus pointers and outputs already strains.

**4. Best next experiment.**
First, measure Ibex3's *adjacent* fallthrough run lengths (not just eligible visits) and benchmark upgraded safe Rust against portable K with stronger carry plus verified bounds elision. Second, in a tiny loop harness, compare scalar-pair D inputs, `u64x2` carriers, and a fallthrough-run block, auditing linked ARM64 assembly for `ins`/`umov`, spills, and guards on the back-edge.
