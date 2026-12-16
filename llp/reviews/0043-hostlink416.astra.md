# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink416.txt, SHA-256 0abd885bd43777dfe7bacbd4ace2b1893bdc62625590eeaec79f022816fc710c

**Highest priority:** Specify root-only elaboration and the polling protocol before interpreting performance results. Both can change the meaning of the experiment.

### .000 — Header

Replace `body` with explicit import, extern and definition phases. Preserve operation spans before clearing tokens. Test comments between declarations, duplicate imports straddling comments, indented externs and malformed signatures. Instrument lowering and argument preparation. Require one invocation each, formatter round-trip equality of ordered signatures and lowered bodies, and unchanged standalone diagnostics and compilation costs.

### .001 — Resolution

The shown graph elaborator lacks explicit target width and tracks usage by bare name. Inject the host interface only at root elaboration, track usage by provider and symbol, and pass width through every elaboration. Test a diamond sharing one leaf, distinct same-named leaves, an unused operation colliding with an imported record, and a width-dependent overflow. Require identical check/build verdicts, correct provider locations and one root elaboration. Measure graph time and peak memory against ordinary imports.

### .002 — Identity

Define origin as logical module identity. Moving the checkout must preserve pairing while renaming a selected provider must invalidate it. Test transitive same-size edits and reordered imports separately because private hashing retains slot order. Require stale-pair rejection on both targets, unchanged normalized instructions after relocation, and zero additional runtime imports. Measure binding regeneration separately from execution.

### .003 — Driver

Specify scalar encoding for pending, ready, end and failure. Pending with a nonzero handle currently discards the handle. Define the expected outcome independently. Verify cursor commits, rewind and exact traces across successive calls.

Opaque Rust polling may suppress optimizations available to shipping Rust. Match optimization settings, setup, validation and provider work. Measure crossings, copied bytes, allocations and integrated latency. K could scalar-replace the cursor and inline local transitions while preserving reply checks and `may_gc`.

Require paired confidence intervals establishing parity or better against equivalent and shipping Rust on every primary workload, with memory costs reported. Keep Rust for unresolved comparisons.
