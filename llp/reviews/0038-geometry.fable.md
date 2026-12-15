# LLP 0038, Line geometry — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of line geometry in K, its Rust controls and the initial evidence. LLP 0038 records the revisions.
**Input:** Laser-Geometry.wEzm6w/panel/geometry.txt, SHA-256 062f7f66f13bc92f7fa84ccc7c14b05c98d00fcd1075bc2c16865a7f0d3083c1

**Verdict: keep the experiment, revise the draft and port. Rust stays. No language RFC.**

**Correctness.** Hand-tracing the K conversions against `LayoutUnit` found no divergence at ties, saturation or NaN. Gaps:

- Justification moved from `Soft | Emergency` to "not `Forced | End`", equivalent only if `BreakKind` has exactly four variants. The placement test encodes the new predicate.
- `check_box` passes `above` as origin and `used` as edge, so swapped arguments pass. Random bit patterns mostly saturate or vanish; sample raw units with ties.
- The fast-path baseline equality is a `debug_assert`, unchecked in release suites.
- The appended call-site counts sum, by hand, to 257 range, 345 paint and 325 placement calls, not 151/215/205. Say which capture that is.
- The reviewed file still uses `+%`/`-%`. The 187-site checked candidate is a different artifact: rerun tests and timing on it and delete the stale failure paragraphs.

**Ownership, syntax, ergonomics.** The scalar-only crossing is sound. The binding is doubly fallible (`Result` plus `valid`) for `no_trap` functions. K's argument labels vanish in the Rust signature.

**Performance.** This port wins nothing: 0 of 60 cells are faster against prior, aligned or call. Every "faster" is inherited.

- In `section`, ship, prior and aligned all run `matched.rs`, so 36 slower cells are 12. Against `call` K is mostly open: the 42–69% loss is the uninlinable boundary, not K codegen.
- `section` k and solo run the same K functions, yet medians span −11.8 to +14.2. Binary layout exceeds the 3% floor and `repeat` cannot see it.
- `aligned` sits on the prior K engine, so it isolates this port, not optimized Rust overall. One-credit losses to ship on `single` and `ordinary` involve no alignment and largely predate this port. Tabulate solo against ship.
- Uniform-text walk regressions come from converting cached extents on every line, a port design choice.

**Beating both.** Parity needs cross-language inlining of certified leaf functions. Winning needs less work per line:

- a used-only entry beside cached uniform metrics;
- an offset-only alignment result;
- total saturating ceil/nearest conversions, which may be single Arm64 instructions where `quantize` rounds, compares twice and casts.

All unmeasured.

**Blockers to continuing:** the reconciliations above and more link layouts.

**Blockers to replacing Rust:** no workload shows parity (open is not parity; no equivalence margin exists); separated losses in `section`, `layout` and `one`; one Arm64 host; a deterministic shaper; no floating-point proof.

**RFC.** No. Certification that depends on `>` versus `>=`, or on splitting `and` guards, is a checker defect. The conversion is a library intrinsic whose cost nothing here isolates. Fix the port; file both.
