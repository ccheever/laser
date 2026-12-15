# LLP 0038, Line geometry — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of line geometry in K, its Rust controls and the initial evidence. LLP 0038 records the revisions.
**Input:** Laser-Geometry.wEzm6w/panel/geometry.txt, SHA-256 062f7f66f13bc92f7fa84ccc7c14b05c98d00fcd1075bc2c16865a7f0d3083c1

**Revise and retain the experiment. Keep Rust in production.** The port establishes a useful correctness baseline and exposes a measurable cost at the language boundary. It warrants another optimization pass, without delaying the next experimental section.

### Correctness and ownership

The clamp-before-truncation strategy and residual comparison for nearest-away rounding look sound. Preserving the distinction between an unused NaN range offer and a required paint width is important. The differential tests cover meaningful numerical boundaries.

Two equivalences deserve explicit checks:

- Replacing `Soft | Emergency` with `!terminal` assumes those break categories exhaust the alternatives. Make that invariant explicit in Rust.
- Deferring uniform metric conversion changes when invalid extents are rejected. Compare shipping behavior when a walker exits early or never consumes the cached extents.

Rust retains ownership, scheduling and shaping. Scalar inputs and returned records introduce no apparent lifetime hazard. Allocation counts match, and the additional 8 B peak versus shipping predates this section. Record the 1,296-byte text increase separately. Portable safety certification establishes neither floating-point equivalence nor adapter correctness.

### Syntax and ergonomics

Adopt the strict signed guard and ordinary arithmetic. The reported 187/187 certification resolves the immediate justification for wrapping operations. Use negative literals, named bounds and grouped input records where practical. Keep the exhaustive Rust alignment mapping. Distinguish the measured wrapping version from the checked candidate and rerun both correctness and timing on the latter.

### Performance and comparison

K takes approximately **42–74% longer** across replay medians against optimized equivalent Rust across both links. The shipping and prior replay columns reconstruct that protocol, so they provide no independent measurement of shipping geometry.

The non-inlined control implicates call overhead but cannot isolate it because its ABI and nested calls differ. Alignment is a plausible contributor, yet single-character layout regresses roughly 14–16% against shipping without a cached alignment call.

Centered walking saves approximately 29% against shipping while costing approximately 8% against prior K. Credit earlier work for that gain. Six one-credit regressions against shipping and two against aligned Rust independently block adoption. Open results establish no parity.

### Next experiment

Restore cached converted vertical metrics. Fuse cached placement and paint where exact advances are already available, returning the unrounded origin alongside final metrics. Specialize away unused placement outputs. Profile generated instructions and record-return traffic. Give optimized Rust the same fusion and caching opportunities, then repeat both links with unchanged numerical and ownership guarantees.

**No distinct language RFC yet.** File a compiler proof-normalization regression test. Reconsider a conversion primitive only if profiling isolates a persistent conversion cost. No demonstrated blocker prevents continued experimentation. Replacement requires affirmative parity on every primary workload against both controls.
