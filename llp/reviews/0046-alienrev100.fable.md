# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienrev100.txt, SHA-256 a3c659c85e755bfe1fe8296be1a7a4c1093528c25f6f98fcc783de17b5ffb167

**Go for all eight revised trials as diagnostics and controlled measurements only. No guard removal, syntax, call ABI, pass or worker; nothing ratified.** Packet only: linked RFCs, prior reviews, hash and Rust sources unseen.

1. **001 Go.** Units confirmed: `valid` bounds successors in words, packed `solve` indexes `incoming[a>>2]` in rows. `chain` is stride one, so row-width mutations are vacuous there; add `swaps`.
2. **002 Go.** Compute per-visit expected origins (`tail(i)`) in the Rust harness, outside Pilot, or both sides share an evaluator. `step(kill:,usebits:)` is a natural binding-only site.
3. **003 Go.** Today's reader takes words and digest from `laser` on both sides, substitutes only `name.` operands (no scalar or width cases) and covers stereo and tile only.
4. **004 Go on deferral.** Confirmed: v0, v1 and x0–x4 stay live. `exchange` is one word; two expanded sites cost 4 words, a shared call at least 5.
5. **005 Go on source count; expect withdrawal.** Every supplied length test is an `or`-combined public sentinel guard; `solve` mixes u32/u64 and packed needs `len>>2`, both outside the binder.
6. **006 Go on inventory only.** In `swaps` three statements depend on `T`; validation needs only `a.len`.
7. **007 Go on inspection.** 36 of 51 checks survive; measure those before a 40-byte record. Through Clang, projection can probably only match Rust.
8. **008 Go, checked cells only.** Four-word `solve` consumes `valid` as a plain Boolean, so the discharged row is empty this round; say so. Fallthrough rows reach `step` with no guarded load.

**Material blockers**
- Independence: one author, one date, one packet and a prior reviewer sharing my model name. Agreement is correlated.
- No Rust source, compiler version or flags supplied, so "matched" is unverifiable. The measurement script is truncated inside `inspect`, which 007 depends on.
- Missing: Mini React and Dashboard edge mix (fallthrough share decides 008) and current elision status of `incoming[a>>2]`, `links[node]` and `a[p]`.
- Transfer table: K never beats inline Rust (1.000 to 1.638); 0.80 is against libyuv's wrapper. The unexplained store-order effect implicates layout.
- Report safe, tuned-safe and shipping Rust separately; where shipping uses `unsafe` it is a ceiling with weaker guarantees.

**Where K can beat Rust with equal guarantees**
- Validate-once content facts: safe Rust rechecks `links[node]`, `a[p]` and successor loads every iteration; an independently checked derivation removes them.
- Hoist per-call conditions to the batch caller (0.47 ns at 16 pixels).
- A proven overlapping final vector block instead of scalar tails (1.097 at 975 pixels), given disjoint buffers.
