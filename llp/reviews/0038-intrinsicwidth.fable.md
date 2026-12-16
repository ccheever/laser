# LLP 0038, Intrinsic run widths — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial adapter, primary timings and smaller helper experiment. See LLP 0038 for changes and retests.
**Input:** Laser-TextWidths.xu1jwy/panel/intrinsicwidth.txt, SHA-256 3a2a69c46e6d5c6ad1a4864e3287d6070b1888220d90f6211c94f5fde5e71cf4

**Verdict: keep experimentally and revise. No production replacement.**

**What the data shows**
- **Against prior K:** neutral (open nearly everywhere, RTL 5–7% faster). The port neither caused nor closed the gap.
- **Against Rust:** parity fails. Segment is 14–35% slower than matched Rust on five of six cases and 9–50% slower than shipping on all six. Public width is 6–16% slower than matched on four.
- **Full passes:** "open" is not parity. The Rust overlays allocate more (captures 81,774 vs 73,163 calls), and `width_ascii` is paint-dominated.
- **Likely cause (hypothesis):** forced ≈ ordinary, so checks are not the cost. The gap peaks on short single-run segments, suggesting fixed per-call cost: ten arguments, a six-bool record, a memory-returned result, no inlining into the caller. Attribute before optimising.

**Form**
Keep the primary. It has one `cache_plan` authority shared with paint, is fully tested, and is 40 bytes smaller, which is the protocol's tie-break. Treat the diagnostic's consistently negative but open ≤4% as a compiler bug report: an internal call to an `@export_abi` function should not block inlining or force a 112-byte frame. A string-replace script is not an authoring form.

**Correctness and verification**
- **Unsorted rows:** bit-equality with `partition_point` pins a probe schedule std leaves unspecified on unpartitioned input. Own that schedule in the usize fallback too.
- **Spacing coverage:** the corpus has 925 spaced runs, all LTR, none returned to paint. RTL × spacing × hang rests on synthetic tests.
- **Wide rows:** the >u32 case appears to rely on a swallowed `Err`. Guard it explicitly, as `line_source` does.
- **Lean:** covers cursor order and fold only, not the search, fit cutoff or guards, and is hand-transcribed. Don't cite it as a kernel proof.
- **Result type:** `measured`/`valid` encode three states in two bools. Use a tagged result.
- **Magic numbers:** `>>24`, `==32` and `0.015625` duplicate layout knowledge guarded only by Rust const asserts. Generate accessors.
- **Call site:** adjacent positional `lo/hi/fit` and `letter/word` invite transposition.

**Outrunning Rust**
Bit-exact f64 rules out prefix sums, so the win must be structural:
- Segments are consecutive, so carry a certified monotone cursor across breaks and drop both binary searches.
- Move the boundary out to one call per segment or paragraph.
- Specialise on `rtl`.
- Let certified purity delete the unused search for empty cells.

The largest end-to-end lever is the 20–44% of attempts returned to paint.

**Language change**
Not warranted. Fix export inlining, small-record register returns and loop-invariant specialisation, and add generated accessors.
