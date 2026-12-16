# LLP 0038, Shaping run boundaries — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-ShapingRuns.zTaJyt/panel/shaping.txt, SHA-256 bb19bd7a3ae18e860e8dfea6aaca374e5cd0d4d0e5a0efcb21de1299501055e0

**Recommendation: defer.** The port looks correct on valid input, but it fails your parity rule against fused Rust, and the survey is too noisy to resolve the rest. Revise the items below before the main study.

**Correctness.** Adjacent comparison equals ship's head comparison given transitive equality, and NaN still splits every cell. In-place compaction is safe because the write index never passes the read index. Seeding with `base | 256` reproduces the first start and inheritance for empty levels. The transition, charge and seam tests are strong. Nothing tests malformed input or the cursor interleaved with a refusing shaper.

**Authoring and syntax.** The K loop is clear, but the bit layout is restated as magic numbers (`3584`, `511`, `<< 9`) in four files. The `129` sentinel and `.expect` are two error channels. Say what makes `expect` fail: if it is `fuel`, that is a new release abort on valid input. Cite this function's safety sites, not the module's 628.

**Ownership and scheduling.** The loan ends before any await. One charge per cell, with no window crossing a charge boundary, is verified. The cost is 496 more future bytes on every itemization, including two-cell labels.

**Refusal.** Ship's order depends on its short-circuit. A bad style at cell i faults before the preceding run is shaped only when neither `special` nor a level change closed that run. Shorter windows shrink the lookahead exposure but do not remove it. To preserve the order:

- **Truncate:** give `pack` checked lookups and end the window at the first faulting cell.
- **Replay:** when the cursor reaches that cell, apply ship's predicate order. If `special` or the level closes the open run, yield it first, then perform the real index.
- **Test:** compare against ship with a refusing shaper at each seam offset.

**Performance.** With five pairs on one link, the duplicate column swings to +57%, so only large effects count.

- **Against ship, section:** time falls 14–44% on nine workloads but rises on `early` (+89%), `short` (+44%) and `brackets` (+11%).
- **Against prior, full:** every row is noise or under your 3% floor, so no integrated gain is shown.

**The Rust comparison.** Aligned and forced both match K, so neither K codegen nor check elision contributes. The gain is the synchronous window, which is host-side design.

Fused is not the best Rust: it awaits per cell and re-evaluates `special(head)` and the head style every iteration. It still beats K on `short` (+86%), `early` (+57%) and `brackets` (+39%), with a 1200-byte job and identical allocations. The missing arm is a chunk-charged direct Rust loop with adjacent comparison and no scratch. K must match that one.

**How K could win.** All four keep the charge, loan and certification guarantees:

- **Edge lookup:** replace the unconditional per-cell binary search with a monotonic cursor over the sorted splits. This is the likely `brackets` cost.
- **Metric skip:** skip `same_metrics` when the style index repeats and a cached self-comparison holds, which keeps NaN semantics.
- **Window size:** adapt it to start density and bypass packing for tiny inputs, for `early` and `short`.
- **Row width:** use `u16` rows if exportable. Twelve input bits and fifteen output bits fit, halving the scratch.

Realistically this buys parity, not a lead. K's case then rests on certification, not speed.
