# LLP 0038, Publishing inline rectangles — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed publication port and preliminary measurements. LLP 0038 records subsequent changes, tests and decisions.
**Input:** Laser-Rectangles.7g4x0W/panel/rectangles.txt, SHA-256 174fbd34ce92fffd9796bb8ff0cd35a77ba24b81b1dd98243403f75557d02481

**Disposition:** Retain as an experiment; not adoptable. I agree with the draft's conclusion, but several supporting claims don't hold.

## Blockers

1. **Removed-box divergence.** Prior skips any culled, run-less, removed member regardless of fragments. K returns `bad` when `final_position != 0`, and the adapter panics. Prove removed implies no fragments, or skip unconditionally.
2. **Adapter ordinals unproven.** `nonmatching` is 0 across all 184 child calls, and `empty`, `missing` and `skip` are 0 everywhere. The unit grid keeps `last_part == final_position == 2`, so swapping those fields in K survives.
3. **Harness doesn't compile as attached.** `bench.rs::run` references undefined `name`, passes a `Vec` to `section(&RectSource)`, and adds `InlineRect` to `usize`. The section timings aren't reproducible from this source.
4. **The gate cannot resolve the effect.** Publication costs about 4–6 ns per call and at most 1.7% of any layout (culled: 0.67 of 39.7 µs). That is below the 3% threshold and the repeat spread (up to +11%). On `empty`, +4.8% against prior is about 93 ns, while K's section is 14 ns. So any real cost is in the adapter or link layout, which the section excludes.
5. **Ownership is overstated.** `candidate` already classifies the kind and fetches both style/baseline alternatives. K is a mux plus two truncations.
6. **"No yield" is true only within a step.** The cursor and dense keys survive `Pending` between steps. One credit also covers an unbounded skip loop, a sort and a linear atomic scan.
7. **Differential is thin.** It prints only `placed_pieces.last()`, so batched steps can hide intermediates. Trials use uniform culling, with no atomics or removal visible.

## Tests

- **Split child:** culled parent with text, then a non-culled child split into two fragments by bidi. Assert the left edge at parent position 1, the right at 2, and `extent_of`, through `Pieces::next` in ship and K.
- **Removed with fragment:** removed culled member with `fragments.len() == 1`; both arms skip.
- **Unit grid:** CHILD with `last_part != final_position`, and `removed = 1` with OWN.
- **NaN:** NaN interval through both integrated adapters, in release; same failure mode.
- **Credits:** budget-1 trace with removed members between emitted ones and a missing atomic, comparing full vectors.
- **Isolated replay:** captured `Pieces` state, not rows, through `next()` for every arm, black-boxing all output fields. This gives ship, prior and direct an isolated column.

## K authoring, Rust comparison, language

- **Arithmetic:** `+%` under a guard hides a proof that `+` should discharge.
- **Literals:** `as_u64(0)` and `as_i32(2147483648)` are noise, since `var width: i32=0` and `-2147483648` already work.
- **Saturation:** the width's f64 round trip is exact but opaque. Rust's `as i32` is plausibly one arm64 instruction against `raw_trunc`'s two compares and a JS conversion. A saturating `i32` subtract and a saturating `f64→i32` truncate with a NaN precondition are justified.
- **Record update:** `..bad` is justified; nine-field zero literals appear twice here and again in geometry.
- **Call shape:** a `SlabView` that must have length 1 is the wrong shape. Wait for `aligned`/`call`/`abi` before adding a single-record borrow or tagged-union ABI.
- **Controls:** `matched.rs` hardcodes tag numerals, so it can drift from the shared list.

## Where K can beat Rust

- **Truncate on write:** truncate endpoints when `place` writes them, keeping f64 only for the sort key. Publication becomes a copy.
- **Windowed publication:** publish a window per member over columns, as `walk_boxes` does, charging per emitted rectangle so credits match. This removes the 104-byte temporary and lets Lean discharge the length and tag checks.
