# LLP 0035 layout graph review — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent packet with the research, proposals, compiler diff, port and measurements. No reviewer saw a peer response.
**Input:** Laser-Counts.rPuGc8/panel/counts.txt, SHA-256 4a793d71a7116759d5490b27313dedebbe5ec06381240146f806cd3d2e9a586a
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Assessment: Exact3 Page Counts & Paired Field Guards**

**Material Findings**

1. **Compiler panic risk in paired field guards (Correctness/Scope):** In `field_reads.rs`, `projection()` checks only `Local(_, Ty::Record(_))` and `ty.is_int()`, omitting eligibility rules (copyability, non-`out` parameter, non-projected local). If `self.read()` skips an ineligible root, `live[&a]` / `live[&b]` panics. Guard with `live.get(&a).zip(live.get(&b))` and add a negative test. Otherwise, the one-hop, short-circuit-safe lowering and `checks.rs` defining-projection lookup are narrow and sound under a trusted compiler.
2. **Ownership and failure paths (Page counts):** Co-locating `Counts` in Rust's `Pages` shifts K from owning count storage to owning transition policy and queue order. Valid-use failure paths (`Place` revalidation before `take_fragment`, staged `Writes` before `complete`, `Transfer` unwind guards, non-destructive cache eviction) hold under release-abort and test-unwind. However, `complete`'s 9-parameter positional bitmask and raw tags remain an unverified manual K/Rust contract.
3. **Ergonomics and syntax:** Paired field guards remove six proof-only locals without new syntax or codegen regressions (matching instructions observed). `fragment_counts.lsrk` reads cleanly, but `LayoutGraph`'s manual flag packing and `RefCell` wrapping remain the dominant authoring friction.
4. **Comparison fairness:** Observed crossover timings (`summary.csv`) cleanly isolate placement—page beats table by 21.8–23.9% on `section`, 5.3–7.2% on `burst`, and −393 KB idle (`*-payload.log`)—and show K's deficit lies in the graph (+24.3% burst, +28.4% mixed, +18.8% edges) rather than count transitions (+4.5% burst, ~0% elsewhere). However, comparing non-inlined C-ABI K (`RefCell`, `Session`, 140 emitted checks in `graph.json`) against inlineable Rust (`rrp`) confounds boundary overhead with K codegen. Ranks 5/27 are also pointwise, not simultaneous.

**Making K Faster Without Weakening Guarantees**
Emit target-feature-matched LLVM ThinLTO bitcode for `certify no_alloc, no_trap` exports and closed-owner methods (cache-keyed by target flags), paired with checked shared receivers for read-only owner methods. This removes cross-ABI and `RefCell` overhead while preserving every Lean proof and runtime trap check.

**Decisions & Next Experiment**
- **Keep changes?** Keep page placement; keep paired field guards **after** fixing the `live[&a]` panic. Keep shipping Rust in production.
- **Storage direction?** Commit to page-local counts (table as control only), accepting that K owns policy rather than page memory.
- **Decisive next experiment:** Put `graph-r.rs` behind the identical out-of-line C/session ABI as `LayoutGraph` (and test fused space-hold + `fragment_new` in both) to split the +24–28% graph gap into boundary cost versus K codegen/checks.
- **Confidence:** High on placement and the `field_reads.rs` bug (observed in logs, CSV, and diff); moderate on graph-gap attribution (inferred, pending boundary isolation).
