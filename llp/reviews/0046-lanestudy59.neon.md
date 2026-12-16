# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanestudy59.txt, SHA-256 a1d763cd145c8fc90533eca0ce59b4183df4fd2c38a8f28960cb1a26b00eba8e

### Challenging the Rust Comparisons
Beating checked-row Rust (`rows_scalar`, -2.3–3.5%) is artificial: it prices a per-row ABI boundary shipping Rust inlines away. Against real baselines, `live_kcombo` trails shipping Rust by 4.6–5.1% and `live_rustborrow` by 6.9–7.8%, costing 1.9–3.2% in analysis. With four bounds branches, stack-passed `out_ret`, and call overhead per row, fixing one transfer cannot beat an inlined loop. To beat Rust with identical guarantees, K must eliminate the `umov`/scalar-store tax *and* amortize the boundary—batching traversal-ordered updates per call with hoisted guards and in-register state.

### Reviewing Both Control Levels
- **Level 1 (Vector-lane outputs):** `MachineResult.lean` already recovers D lanes (`Lanes.scalar?`), preserving ownership, comparison-before-publication, and low proof cost. *Challenge:* Clang may still emit `umov` or spills when lowering lanes into struct fields, and call frequency remains unchanged.
- **Level 2 (Exact stores to result base):** Guarantees exact `stp q` scheduling and zero moves. *Challenge:* Consumes a base register (risking a stack reload), expands the TCB to store decoding and read-before-write proofs, and still leaves per-row calls intact.

### Recommended Hybrid Design
Ship **Level 1 for contiguous 16-byte field pairs** first (binding `v` registers and emitting vector stores via typed overlays), reusing existing Lean lane recovery. Add **constrained Level 2** only if Clang refuses `stp q`: pass a dedicated disjoint `out` register (pointing to scratch storage in comparison mode), whitelist constant-offset `stp/str q/x`, and verify complete non-overlapping 64-byte coverage via a bitmask plus a `reads_done` phase flag (mirroring `out.loads`). This preserves ownership, keeps Lean verification linear, and adds zero extra files or disk bloat.

### Minimum Evidence on Ibex3
1. **Paired benchmarks** (M, D, both link orders) vs. shipping Rust and `live_rustborrow` across `live`, `analysis`, `emit`; require 95% CI <1.000 on `live_direct_*`.
2. **Linked disassembly** confirming two `stp q`, zero `umov`, ≤104B size.
3. **Verification & cost:** Lean proof, 100% M/D input and C-output parity (including reg-255 self-edge), zero extra allocations, plus compile-time and disk deltas.
