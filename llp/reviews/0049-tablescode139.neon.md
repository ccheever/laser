# LLP 0049.015.000, Byte tables — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/tablescode139.txt, SHA-256 b5c10b99ef8cc60aa31184ff4f90ea316ce0c1b862bb4752c70349af41274ee9

### Independent Review — Typed Register Byte Tables (LLP 0049.015.000)

**Correctness & Encoding**
Arm64 `TBL`/`TBX` encoding (`w &&& 0xbfe08c00 == 0x0e000000`), modulo-32 wrap, snapshot evaluation, `.8b` upper-zeroing (including `tbx`), and read/write masks agree across `lanes.rs`, `RegionCredits.lean`, and `EditOutcome.lean`. Checking every implicit successor against the private bank (`v0..v7, v16..v31`) closes the `v7→v8` wrap hole, and the exhaustive `llvm-mc` and hardware tests give strong ISA coverage.

**Formal Remapping (`program.rs`)**
`Program::witness()` is sound for `n ≤ 24`: any acyclic set of disjoint chains embeds contiguously on `v16..v31, v0..v7` without touching `v8..v15`. However, `witness()` relies on an unasserted `n ≤ 24` comment (if exceeded, `(16 + placed) % 32` silently assigns `v8..v15`, yielding a misleading downstream register error). Unit tests cover self-loops and conflicts, but miss multi-node cycles (`{a,b}` + `{b,a}`), >8-formal chains (the RFC revision’s motivating case), and `out` formals inside `{...}`.

**Proof, Admission & Linkage Boundaries**
1. **Stale `diagnose.py` digests**: Adding `.table` to emitted Lean changed `row.lsrm`’s digest (`f5711ab7…` → `34afe524…` in `run.py`), so `diagnose.py` will now reject its own pinned questions.
2. **Unproved mask setup**: `Order.lean` proves only `(trial.words.drop 19).take 4` under precondition `s.q 16 = order`. Although `lookup.lsrm`’s 12-instruction setup does produce `0x0f0b0e0a_0d090c08_07030602_05010400`, neither the setup nor the `drop 19` offset is proved end-to-end.
3. **Orphaned Lean facts**: `TableFacts.lean` is only text-spliced by `run.py` (not imported by `LaserCheck`), leaving it unchecked by `lake build`, and it omits a `tableMiss`/short-upper lemma for reusable `tbx` proofs.

**Numerical Validity & Challenging Rust/Expert**
Concurrent workspace noise invalidates these timings (`lookup/repeat = 1.004 [0.9996, 1.0104]` at 640×384). Also, `lookup/split`, `split/four`, and `rsplit` pairs are absent from the pasted summary, preventing attribution of `tbl` versus split widening chains.

Even with noise, `lookup` beats `four` (10–17%) and `expert` (7–12%), while trailing `paired`/`tuned` by 4–9% at 48×32 and ~1.5% at 1920×1088. The bottleneck is clear in `lookup.lsrm`: **every row call** executes a 9-op dependent scalar chain + `movi` + 2 cross-domain `ins` (~15+ cycles) to synthesize `v16`, whereas Rust/LLVM uses a 1-instruction constant load (hoisted across rows in `tuned`).

**Concrete Fixes**
1. Explicitly check `n > 24` in `Program::witness()`; add tests for 2-node cycles, 9-formal chains, and `out` in `{...}`.
2. Update `diagnose.py` digests; import `TableFacts.lean` into `LaserCheck` and add `tableMiss`.
3. Prove the `v16` setup in `Order.lean` to discharge `s.q 16 = order`.
4. Re-run timings in isolation and report `split`/`rsplit` pairs.
5. To surpass `paired`/`tuned` with equal guarantees: add a verified read-only 128-bit constant load (or hoistable constant binding) and test 8-pixel unrolling to remove per-row mask synthesis. Rust stays selected.
