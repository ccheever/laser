# LLP 0038, Paint positions — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first paint position port, its draft and measurements. LLP 0038 records subsequent changes.
**Input:** Laser-Projection.cHcodH/panel/paint.txt, SHA-256 bc0a3306a872a70436d7eb1e67c037b3693fd6eb340b738880fc5746fbd032a1

**Verdict:** keep as an experiment, but revise it. The evidence does not justify a language sub-RFC now; do local repairs, then optimize in the integrated pass. You can proceed to the next section once the required fixes in findings 1, 2 and 4 land. The parity gate fails, so replacing Rust is not in question.

**1. Equivalence holds on my trace, but the tests miss the state K carries (required).**
I traced all four transitions against the pinned loops and found no divergence. The gaps are in the evidence:
- **Uniform blank style:** every blank in `paint_tests` shares one style, and no case runs non-blank → place → blank. By my reading, a mutant testing `cell&PRE_WRAP` instead of `state&PRE_WRAP` survives.
- **One break per matrix case:** carry of `follows`, `visited` and hanging across breaks is tested on one paragraph, one mode, `[true;4]`.
- **Unasserted substitutions:** `is_outside_line_breaking()` became `is_place()`/`is_empty_inline()` with no equivalence check, and the `prior_*` reference loops are not in the packet.
- **Proofs cover bounds only:** four mutants kept 44/44. Add `ensures` for `result>=1`, MARK plans ⇒ `gap&MARKED`, and `HANG_SPACE` ⇒ prior `PENDING_PLACE`, so the three host panics are provably dead.

**2. Ownership is split three ways (typed words required; boundary later).**
- **Split decisions:** the host gates fact collection on K's state (`follows == 0`, `gap & SEEN_PLACE`, `mark`), and `placement` re-decides End→Soft. `follow_text` is a three-term boolean whose short-circuit the host already performs.
- **Overlapping words:** `SOFT_BREAK`, `PLACE`, `DECORATED`, `SEEN_PLACE` and `LEFT_ONLY` all equal 1. `kind` is first in `restore_gap` and third in `gap_cell`, and every binding is positional `u32`.
- **Fix:** generate per-family Rust newtypes from the table. This needs no language change.

**3. Parity fails, and K codegen is not the cause.**
K against `abi` is within repeat noise everywhere. There are two separate costs:
- **Adapter fact preparation (pure Rust):** `short` against `aligned` implies about 18% on sparse, 12–15% on spaces and 8–11% on mixed map. `styles[flow.style(i)]` now runs on every blank; the original looked it up only with a place pending.
- **Crossing:** +5–10% on text and +34–40% on hidden, from the `direct` column.

Against shipping Rust:

| Row | Original layout | Relink |
|---|---|---|
| sparse map | +22.2% | +26.0% |
| hidden map | +38.3% | +44.0% |
| spaces lines | +12.2% | +14.6% |
| label job | +4.1 [+2.5, +6.9] | +4.5 [+0.1, +9.6] |

The other job rows are unresolved, not parity; `repeat` itself excludes zero in some rows, uncorrected. Heap matches prior K, but the lines future stays at 1,640 bytes against 1,552 shipping (inherited). `research.md` should lead with the shipping and relink numbers.

**4. Faster with guarantees intact.**
- **Required, cheap:** supply the previous blank's policy only when `PENDING_PLACE` is set, and hoist `BEFORE_NEWLINE` out of the per-cell call.
- **Missing control:** an out-of-line Rust function returning a bare `u32`, with no status or out-pointer. It decides whether "`no_trap` ⇒ infallible direct-return export" merits a sub-RFC.
- **Later:** run-level exports over a host-prepared class buffer, with the host passing steps-until-due so poll counts stay identical. Prototype in the `abi` control first; only a borrowed read-only span would need language work.
