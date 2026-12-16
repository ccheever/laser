# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrydraft61.txt, SHA-256 d37a01d5b8cbc10cedd613e9d3122d08dbcd3747e282617d45249afa068050d5

**1. Direction & loop-edge control (0046.038/.039):**
Scalarizing vectors across K boundaries (`u64` inputs, 8-word record return, scalar `diff`) surrenders back-edge placement to Clang `-O3`. Worse, `machine.rs` emits a `"memory"` clobber whenever `read_bytes() != 0`, forcing reloads across pure-read blocks. The unbranched Clang prototype does not predict persistence across a branch/merge at median run lengths 3–4; inspecting host binaries checks luck, not author control.

**2. Tied-input & proof-boundary safety (0046.038):**
Lean's `agree` verifies instruction semantics from symbolic inputs, leaving C lowering unverified. Combining multiple `register ... __asm__` locals initialized by `kpair` literals with `"+&w"` carries known Clang hazards: register clobbers during argument evaluation, duplicate output/clobber handling when a tied vector also appears in `results`, and unverified alignment between partial-lane kills and earlyclobber semantics.

**3. Attribution & the separating comparison:**
0046.039 bundles layout, schedule, FFI/preflight, and SIMD changes. The comparison that best separates *missing author control* from a *weaker algorithm, schedule, or placement* is a matched-algorithm ladder on identical `[u64; 4]` rows, `u32` indices, carry-through-joins, and zero conversion:
- **Portable K vs. matched Safe Rust** isolates bounds-check and representation overhead.
- **Pinned K vs. an identical-schedule Arm64 asm/intrinsics reference** on the exact same branched loop separates missing K control (back-edge moves, `"memory"`-clobber reloads, unpack/repack) from whether the authored SIMD schedule/placement even beats scalar carry at run length 3–4.

**4. Beating Rust with the same guarantees:**
Shipping and compact Rust win on `[u64; 4]` value rows (one bounds check per four words), join/handler carry, prep-time `first` accumulation, and no FFI/preflight—not SIMD. K can beat optimized safe Rust with equal safety by: (a) using a verified witness from `valid(graph, edges)` to elide inner-loop `incoming[a]`/`edges[k]` bounds checks that safe Rust cannot prove away; (b) adopting a typed vector carrier or authored loop region with paired `ldp`/`stp` and no `"memory"` clobber on pure loads; and (c) eliminating conversion/preflight in-process.
