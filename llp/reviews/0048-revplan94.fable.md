# LLP 0048, Language design — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/revplan94.txt, SHA-256 c9d0b2f8843e31b0f1d5d90ca802e6f695c84e0263b898853e3d6c62e4e9aa77

**Not ratifying.** This is an independent read of the packet only.

**Worth running now** (diagnostic, with these gaps fixed first)
- **Returned unit:** the shift is both a "negative control" and tested "with and without divisibility". State the expected verdict per case: `row()` has no `ensures`, and `ordinal < words>>2` needs `words&3==0`. Success on the identity helper does not transfer to `nominal`.
- **Preserve:** the current body never writes x8, so its check passes vacuously. Negatives must run on the new schedule.
- **Measurement:** "favors" has no threshold and the handler-heavy workload is unnamed. Pre-register both, bootstrap per-process paired ratios, and run an A/A noise floor.
- **Record result, decoder probe:** run as written.

**Must block adoption**
- The trusted K-to-proof translator, until independently validated.
- Any check elimination before the contents and mutation-epoch theorem exists.
- A Rust control without matched guarantees: overflow checks on, identical malformed-input results, no `unsafe`, and an upper 95% bound ≤1 on each primary workload.
- A returned loan that is unsound on any path, or no second-author repeat.

**Beating safe Rust**
- `ror(a,2) < rows` covers sentinel, alignment and bound in one compare.
- Store pre-scaled rows, removing the shift and alignment check.
- `solve` never writes graph or edges. Once the contents theorem exists, validate once in `scan` under an immutable loan; safe Rust cannot elide those data-dependent checks.
