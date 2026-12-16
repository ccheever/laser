# LLP 0035 owner profile training — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the owner profile plan, control definitions, measured distributions and source excerpts before timing. Dispositions are in LLP 0035.
**Input:** Laser-Owner-Profile.mjhxM9/panel/rates.txt, SHA-256 c6ff5fde6facbe0201ecf09e564794cc72f5f6ffb5562f820cd272b75fafbf1f

**Recommendation — run the isolated screen. Defer native K profile infrastructure.** LLVM feedback is a relatively cheap way to test whether the existing checked implementation leaves useful optimization opportunities.

### Evidence

- Survivors account for 97.4% of retained and grid chunk heads and 91.6% of large. Runs reach 256. There are no leaf retirements in these layouts. The burst exercises no chunk heads.
- The previous eager K layout estimate was −1.89% [−4.90%, +0.90%]. The ordinary repeat spanned [−4.01%, +2.12%]. A 1% improvement could easily remain unresolved.
- Ordinary K lost 5.15% [1.74%, 7.83%] against the Rust graph with K hash. This establishes an implementation gap, without identifying its cause.

### Inference and risks

PGO could improve branch placement, inlining and instruction locality. It cannot generally eliminate independent validation across an unchanged ABI. Survivor frequency alone says little about the fraction of integrated time recoverable.

Measure training and evaluation distributions separately for advance, completion, continuation, duplicate targets, queue growth and retirement status. Check profile coverage and mismatch diagnostics per hot function. Inspect optimized assembly, stack frames and text size. Keep instrumentation out of every timed dependency.

Exercise malformed rows, exhausted credits, duplicate snapshots, ring wraparound and allocation failure. Verify queue and host state after rejection, including the fatal abandonment path. Lean checking leaves native optimization trusted.

Compare each graph against its own ordinary build, then compare **relative PGO effects** across graphs. Identical bindings help isolate compiler opportunities, although storage, alias information and optimization boundaries remain confounded.

### Decisive test

Predeclare the three-layout aggregate, simultaneous comparison family and fixed replication budget. Randomize complete paired blocks, retain an indistinguishable ordinary duplicate, and inspect temporal drift. Require the stated advancement gate. A representative-profile gain confined to the raw probe is insufficient. Similar gains from contrasting training would weaken the case for workload-specific feedback.

If unresolved, investigate a separately checked, bounded survivor-run operation that validates each head and credit while amortizing Session transitions. Preserve queue ordering, duplicate semantics and failure boundaries. For authors, prefer compiler-managed profile collection and stale-profile rejection over handwritten likelihood annotations or a new language feature.
