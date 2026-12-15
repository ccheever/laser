# LLP 0036.002 private calls — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.002.
**Input:** Laser-Private.Zey2z5/panel/private.txt, SHA-256 fb40adccd760a747e434839374fb4dc33578dd2dafdbdfb3f115319b1b7518b8

## Verdict

Run 0036.002 only as a compiler-mechanism trial, and try a no-syntax fix first. Its adoption gate cannot pass, so keep shipping Rust.

## Strongest objections

1. **The outcome is already measured.** `hints/summary.txt` forces the same inlining. Hinted K is still 15–23% slower than fused Rust on non-ASCII offsets and +95% against shipping on ASCII offsets, which the marks never touch. The rerun adds only plumbing evidence.
2. **It treats a symptom.** The emitter returns status as `uint32_t` and records through `*out_ret`. The survey's `record` mode removes every grapheme call for 24 bytes. First try direct value returns for static functions with no failing sites, or pack `History` and `Scalar` into `u32`.
3. **Spec and implementation disagree.** "A request" is implemented as `LASER_ALWAYS_INLINE`. Recursion is undefined, and non-static test drivers drop the hint, so they test different code than ships. No survey row covers `decode` plus `advance` together.
4. **The Rust controls are not upper bounds.**
   - Fused Rust inherits K's output policy (count pre-pass, zeroed `u64` vector) instead of `with_capacity` and push.
   - It is 44% slower than shipping on ASCII offsets.
   - Validating Rust is two passes, so hinted K's 4–6% lead over it proves little.
5. **Attribution is confounded.** Validation, call convention, runtime checks and ABI are never separated.
   - Add a line-for-line Rust port of `decode` to isolate validation.
   - Add an empty-kernel call to isolate crossing cost; labels take about 38 ns each, so a few nanoseconds matter.
   - Shared adapter overhead compresses every ratio, and ASCII CSS is about 98% `tailored`, so it cannot resolve.
6. **The evidence is narrow.** Periodic synthetic inputs train the branch predictor, and there is one host.

## Where K could win with guarantees intact

- **Proven check removal:** Safe Rust must bounds-check the table lookup, since the index can reach 69,887 against 33,024 bytes. A `decode` postcondition plus the constant-table fact "directory bytes < 112" would let K drop it. Audit which of the 21 runtime checks are in hot loops.
- **Transition table:** 24 histories × 19 tuples is a 456-byte private table, verified exhaustively against the readable `advance`. Rust can match this, so the control must get it too.
- **ASCII runs in the main loop:** Today's path is all-or-nothing, excludes labels and takes three passes.
- **`count` and opaque-byte callers:** Here Rust has no `&str` guarantee to exploit.
