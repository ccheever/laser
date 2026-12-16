# LLP 0038, Resuming after an edit (first version) — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first version of the experiment. Review predates the corresponding two-layout measurements. The research records the follow-up.
**Input:** Laser-ScanAgain.QM2Iya/panel/textgaps.txt, SHA-256 ec02d1a5c4160cadeecce9ceff2aad97a88bbf8d2c4777cda198eeb2b7b1d843

**Recommendation: revise.** Keep the patch as an experiment behind the Rust fallback, but hold the LLP 0038 text until the points below are answered. No language RFC is justified yet.

**Correctness.** I traced `normal_gap` by hand and found no defect:
- Loads stay in bounds, both cuts land on ASCII, and each neighbouring piece ends or starts on a 33..127 byte.
- The copied span satisfies `Before (glyph a :: gap)`, and total work is linear.
- The weak spot is test reach: `check_gaps` runs only on handcrafted inputs. Point the pending arbitrary-byte run at `normal_gap` directly.

**Ownership.** Sound: one allocation that never grows, the full loan on borrow, no escape. The only waste is the `resize(…, 0)` zero-fill before overwriting.

**Performance.** An identical-binary duplicate reads +28.7 [+2.0, +46.9] on one row, so only large effects count.
- **Versus prior K:** the gain is real, 22–94% faster on the ten new shapes.
- **Versus independent Rust:** `spread` only reaches parity, and `edges` and `late_multi` are 8–11× slower. `normal_clean` is still scalar over the whole window, and gap search starts only after a dirty verdict.
- **Versus matched Rust:** K never credibly wins. `equiv.rs::clean` has an ASCII fast path that `normal_clean` lacks, so the comparison is not matched; the two rows above show the largest gaps (+49% to +76%).
- **Stack versus Vec:** stack is about 10–30% faster on the single-edit 4 KB rows, in both stack columns. This contradicts the stated Vec preference. The likely cause is whole-result `from_utf8`; stack validates only K-written bytes with equal guarantees.
- **Short titles:** K is 50–68% slower than shipping on the section rows for `controls`, `zero`, `blank`, `arabic` and `runs`.
- **Provenance:** the displayed `extra.py` asserts 36 rounds and prints 11 columns, but the table has five pairs and nine columns. The plan also omits `stackrust`, the control for stack versus Vec.

**Proof reach.** `resume` is a thin induction.
- Nothing lifts `lane` to 16 lanes, blocks to `Before`, or covers the gap's anchor arithmetic; `room` covers only the window.
- If "17 existing postconditions" means `normal_gap` has none, add ordering and a ≥60-byte span; Rust currently rechecks dynamically.
- `lane` rests on a native `bv_decide` axiom.

**Syntax.**
- `NormalWindow` is reused with inverted meaning (may-change versus unchanged) plus a `(len, len)` sentinel. Use a distinct record or an optional.
- The fuel `for` with break guards hides the loop variant. The assembly carries four induction variables, a dead `start<=end` compare and an unreachable fuel exit.

**What could beat Rust.**
- One fused K entry: a single vector pass that makes the clean decision with carried state and emits a batch of cuts.
- Cross-language inlining instead of three or more out-pointer calls per title.
- Compiler-derived trip counts, which is where the loop-proof friction belongs.
- Later, a proven UTF-8-preserving writer so validation can be skipped. This is the only RFC candidate, and it is premature until the writer refines the model.

**Direction.** Get a production title-length histogram before more tuning. Add a safe SWAR Rust comparator, since the NEON arm is `unsafe` and compiled outside Exact3.
