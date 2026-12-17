# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indcode78.txt, SHA-256 f894ae77161357ca336f3357fa94589c4b30120d932222bfb4c3559e997dd771

**1. Unsoundness Findings**
- **Ascending comparisons & indexed accesses (Critical):** `targets` grants `.window` clocks on `b.hs` (`cond=2`, mask `0xff00001c`) by inspecting syntactic `ws[pc-1]`. Yet `checkWord` only blocks non-fallthrough branches to `ws[to] &&& 0xff00001e == 0x54000000`, covering `b.eq`/`b.ne` (`0`/`1`) but missing `b.hs` (`2`). Jumping directly to `b.hs` from another site with `C=0` skips `cmp w_dest, w_input`, falsely grants `c.slot` when `w_dest ≥ w_input`, and lets `walkOK` authorize out-of-bounds accesses (and breaks termination if stepped). *Fix:* widen `checkWord`’s mask to `0xff00001c`.
- **Entry/reset accounting (Critical):** `Clock.up` is `true` for `.window`, and `controlOK` lets `.child` reference any `p.up` parent without `!p.window`. In the Rust guard, the `Form::Child` loop (`c_slot *= c_parent`) runs *before* `Form::Window`, so a `.child` of a `.window` multiplies by the unscaled window count, under-accounting credits by the grandparent factor. *Fix:* require `!p.window` for `.child` in `controlOK` (matching `windowOK`) or topologically order guard scaling.
- **Omitted-code check:** `controlOK` for `.child` does not itself forbid edges to `c.start` (skipping `c.start-1`’s parent `dec`); verify the omitted `checkWord` check blocks forward jumps into `c.start`, not merely backward ones.

**2. Challenging the Rust Comparison**
The historical 2.2–2.4% delta from a separate source does not represent the current image: it predates per-use window checks (`tbnz`/`cmp`/`b.hs`) inside the hot `row` loop and entry-guard overhead, and ~2% on AArch64 is within code-alignment and branch-predictor noise. A sound comparison must benchmark the *current* checked binary end-to-end (including guard/host checks) against Rust under identical validation rules, not a pre-validated Rust loop against per-pass K checks.

**3. Faster K Route Preserving Guarantees**
- **Unit-stride indices (zero new trust):** Store unscaled node indices (`stride=1`, `alignBits=0`, 32-byte element stride) instead of `4×`-scaled offsets. Every `w < cap` is automatically aligned, deleting all four `tbnz` branches per `row` while preserving `walkOK` bounds safety with only `cmp`/`b.hs`.
- **If `stride=4` is fixed:** Fuse `tbnz #0`/`#1` into `tst w*, #3; b.ne` (extending `indexOK` to emit both `.zeroBit` facts).
- **Amortized validation:** Validate immutable `x0` once in `scan` (already present) via a checked table-range invariant, eliminating per-pass `cmp`/`b.hs` from `row`.
