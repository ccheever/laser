# LLP 0049.014.001, Edit outcomes — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/scanproof134.txt, SHA-256 0d46c3b2b6897bc8f3ca034ea6388f9a7b8f457281efab47a73fd719abe7f7f8

**Assessment: The RFC’s claims survive the implementation; no blockers for the private-proof scope.**

The implementation meets—and on `scan` exceeds—the RFC’s revision targets. Both `Direct.AllEdits` (`Equivalent`) and `Direct.ConnectedTo` (`Connected`) are proved for `scan`/`extend` against the compiler-emitted questions using only standard Lean axioms (`propext`, `Classical.choice`, `Quot.sound`; `propext` alone for `matchedImage`/`decoded`) and the same `Laser.Edit.simulate` rule.

### Semantic & Soundness Audit
- **Quoting (`edits.rs` / `K`)**: Parameter modes, view order, checked vs. wrapping `u32` arithmetic, short-circuiting `conj`/`disj`, bounds, and read-only guard prefixes are faithfully quoted. Swapping operands for `Ge`/`Gt` is sound because expressions are pure and `K.cmp` is strict. `K.check` enforces loop invariants on taken iterations only, matching Pilot.
- **Arm64 model (`EditOutcome.lean`)**: All 40 `scan` words decode independently (`decoded`) with accurate encodings, callee-saved exclusions (`d < 16`, `vec` excluding `v8..v15`), writeback hazard guards (`d != a`, `r != b`), opaque upper bits on `W` count inputs (`.partialW` until `.narrow`), and explicit word-bounds plus write-permission (`j = edit`) checks on every memory op. `Arm.Q` uses one 4-word representation with exact byte, halfword, `ext`, widening, and modular semantics.
- **Proof (`ScanProof.lean`)**: `Prefix.machine` quantifies over arbitrary initial vector registers `q`, arbitrary heap contents, zero lengths, all `len % 4` remainders, and potentially overlapping `row`/`prev`, comparing the entire final `Heap` extensionally. `Prefix.routes` and `Prefix.verified` match `extend`’s guard exactly against `Prefix.spec`/`Prefix.expect` with a non-vacuous entry witness (`emptyInput`) and unchanged heap on rejection.
- **Binding & Controls**: `run.py` binds `body`, `question`, and `image` BLAKE3 digests to `test-region --exact-body --caller`. `controls.py` confirms both equivalent-change acceptance (`checked`) and rejection of guard, portable-IR, and machine-word mutations (`cap`, `early`, `kscan`, `ktail`, `tailmask`).

### Blockers
- None within the private-proof scope.

### Workload Relation & Overclaim Check
- No overclaim in the code or proof, provided scope stays explicit: only single-row `extend`/`scan` is proved. The surrounding workload (`construct`’s row-0 loop, slice splitting, and row iteration; `query`’s 2D lookup) remains unproved, though `Prefix.readResult` provides a clean composition hook.
- The RFC’s pre-implementation boundary text now lags the implementation (the full `scan` proof closed).

### Future Work (Non-Blocking)
- Extend `driver_tests.py` stale-evidence checks to `SCAN` (currently `SLIDE` only).
- Prove `construct` and `query` on top of `Prefix.readResult`.
- Keep explicit trust boundaries: hand-written Arm64 ISA model, compiler guard/ABI lowering, logical-to-physical non-aliasing, and absence of production selection.
