# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/phaseguard77.txt, SHA-256 c8e72979b74ae20dcd663f64efe542b12e3ec4d765b22c1e17fba9790c8cf0d3

**No—the immutable-view objection no longer stands** against a different array or offset entry reader.

From the supplied path:
- **Same immutable array, zero offset:** `loans()` requires `!params[i].edit` and restricts both `scan` and `reader` roots to `Source::Address(i, None)` for the same `arg`, excluding offset bindings (`Some(j)` / `at(i, offset)`).
- **No binding ambiguity:** duplicate register bindings are rejected at parse time.
- **Independent runtime guard:** before execution, the C adapter checks `frame.reg[root(scan)][0] == frame.bounds[i][0]`, `frame.reg[root(reader)][0] == frame.bounds[i][0]`, and `(__int128)c{clock}*stride == arg[i]`, blocking mismatched bases, nonzero offsets, and 32-bit length truncation.

Remaining trust is confined to the host's non-aliasing immutability guarantee and the Lean replay verifying in-region pointer provenance (`lifetime::copies`).
