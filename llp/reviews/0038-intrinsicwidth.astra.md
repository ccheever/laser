# LLP 0038, Intrinsic run widths — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial adapter, primary timings and smaller helper experiment. See LLP 0038 for changes and retests.
**Input:** Laser-TextWidths.xu1jwy/panel/intrinsicwidth.txt, SHA-256 3a2a69c46e6d5c6ad1a4864e3287d6070b1888220d90f6211c94f5fde5e71cf4

## Verdict — keep experimentally, retain `cache_plan`

The port establishes a useful ownership boundary and preserves the observable arithmetic on substantial evidence. Keep Rust in production. The performance deficit remains material.

**Form and ergonomics.** Retain `cache_plan`. It keeps reuse policy and interval selection together, matching the paint path. The diagnostic removes a call and reduces the frame from 112 to 16 bytes, but adds 40 bytes of object text and establishes no clear improvement over primary K. Its empty-range optimization is untested by the captured shadow workload, where every observation was nonempty.

The named arguments read well. Repeated cursor invariants, manual tag decoding, the scale literal and ten parameters burden authors. Introduce library accessors for cell classification and spacing conversion. Replace the two result booleans with three explicit outcomes where ABI support permits. Preserve the distinction between painting and representation fallback.

**Correctness and ownership.** Immutable synchronous loans over native arrays, zero segment allocations and retained `usize` recovery are strong choices. Verify generated ABI layout, lifetime enforcement and rejection of oversized inputs directly. Add adapter-level tests forcing recovery and fully hanging runs. The shadow reference shares cache machinery, limiting its independence. Lean establishes traversal and abstract folding equivalence. Search, packed representation, floating-point lowering and machine code remain outside that proof. Safety-site coverage does not establish assembly verification.

**Performance.** Captured segments regress 14.43% against matched Rust and 17.30% against shipping Rust. Public widths regress 6.71% and 7.54%. Against prior K, both remain unresolved, while RTL improves. Full-engine results cannot establish parity or isolate this port. Allocation savings do not close the CPU gap.

**How K could win.** Profile the integrated path. Test sharing paired-search probes until the bounds diverge, specializing direction outside the fold, hoisting spacing conversions and eliminating redundant bounds checks through proven cursor ranges. Preserve unordered-input behavior, reverse tie order and exact addition grouping. Compare against Rust receiving the same optimizations.

**No general syntax change yet.** Investigate bounded compiler specialization and invariant reuse, with inspectable author controls. Measure compile time and code growth alongside paired runtime and memory. Require demonstrated parity on every primary workload before adoption.
