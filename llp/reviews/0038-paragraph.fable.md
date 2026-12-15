# LLP 0038, Paragraph widths and trimming — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of paragraph preparation, Rust controls, verification limits, tests and measured costs. LLP 0038 records the outcomes.
**Input:** Laser-Paragraph.HZ1Fhf/panel/paragraph.txt, SHA-256 c84fccfa5b2b7f7201e44dbe08e2e8c7695d06dd078a30b26a2d111ee7974a2c

**Verdict: revise. Keep the experiment; shipping Rust stays.** Correctness evidence is good, but performance attribution and the interface are not ready to build on. This is not production-ready: all 38 integrated `ship` comparisons are open.

1. **The wins come from batching, not K.** Against `aligned`, K's `columns` median is slower on 19/19 inputs (default layout, +0.8…+15.1) and 16/19 relinked; eight default bands exclude zero. "Beat K clearly on style churn only" is an artifact of 3.9–17.3% floors. Report a pooled paired test, and say batched Rust beats `ship` by more than K does.

2. **`aligned` is not optimized Rust.** It transliterates K's ABI: 64-cell cap, fact words, 15 arguments, scratch copies. Add an idiomatic arm that batches in place with hoisted style lookups, and judge parity against it.

3. **The harness cannot show parity.** `k` and `solo` run identical `columns` code yet differ by −6.4…+5.2, and samples last 1.8 ms. `columns` is ~4% of `job` (8.59 of 206 µs), so churn's ~8.9 µs loss predicts +3.5%. That matches `job` churn vs `prior` (+3.5 [+2.4, +15.0]), still "open". Use ≥50 ms samples or instruction counts, and a predeclared equivalence margin.

4. **Cut the ~20 ns fixed cost per call** (`short`: 0.08 vs ~0.06 µs), with guarantees intact.
   - `append` zeroes 1,280 scratch bytes and runs up to four `resize_with` even for one cell. Pass `edge_width[first..end]` as interleaved pairs, size columns once and loan by cursor.
   - Put whitespace mode in the fact word and pass a small spacing table so style changes stop cutting batches. Operation order, hence bits, is unchanged.
   - The proposed same-mode merge only fits the benchmark: churn's styles differ in `lang` alone. Add churn with differing spacing and run lengths 2–8.

5. **Language: carry slice-length facts into loops.** The six in-loop guards (`if next>=edges.len…: return 0`) are real branches. They would also return after `cells[i]=action` was written, and the untouched-on-failure test covers only up-front rejections. A length-relation precondition or zipped-slice type removes them. Also unswitch `decorated`/`indexed`. I would block on this, contrary to the draft.

6. **Interface.** Six `Slice[f64]` among nine positional slices means swapping `left`/`right` or `edges`/`removed` compiles. Generate a named-field binding. Fact→action and marker→position reuse are in-band puns. `Err` and `0` are two failure channels feeding seven panic sites in `append`.

7. **Evidence gaps.**
   - The dropped `advances[i] +=` relies on "discarded"; make the binding immutable to prove it.
   - The `facts` else-if chain assumes text/forced/empty/place are exclusive; assert it.
   - Only `Settings::default()` is tested, so `leading` takes one value, and callback-then-credit is outside the 556 schedules.
   - Stack depth is unknown, the memory table says 17 inputs, and +112 peak vs +128 future and 33/39 are unexplained.

**Block the next section on** items 1–5 and a measured stack, with `short`, `shy` and `churn` no slower than `prior`.
