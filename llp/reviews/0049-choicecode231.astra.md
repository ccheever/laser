# LLP 0049.017.012.000, Pure conditional values — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/choicecode231.txt, SHA-256 593d996a3e2b0e85b7d97c84795c6db8042bad2a47106ef0ebaf0a003283bfa1

**Disposition — Changes required.** No semantic counterexample found in the supplied packet.

- **High — Incomplete expression preflight.** `choices` bounds the body and machine trips, but omits `p.result`. `Group.exit` traverses that expression with `earlier` and substitutes through `plug` before `same` charges it. Legacy grouped fallback also bypasses `bounded`. Require raw source bounds before grouped traversal and substitution, including the result. Preserve the existing direct-proof exception. Test oversized and deeply shared expressions through both routes.
- **Medium — Compatibility and proof cost.** With `allowSplit = true`, `byValue` runs `choices` to select the mode, then `validate` requests it again. Heartbeat exhaustion during the probe prevents fallback entirely. Share the validation result and measure near-budget legacy successes and failed probes under unchanged limits.
- **Medium — Missing boundary tests.** Add nested choices, mixed physical branches and CSELs, helper flag exports and kills, unequal reentry progress, omitted stores, and an extra *in-bounds* read. The current extra load precedes the zero-length guard, so rejection alone cannot establish event sensitivity. Verify acyclic selection identity because shared Lean templates changed.

The weighted traversal appears to charge both physical successors correctly. CMP capture, repeated consumers, W projection, threshold invalidation, ordered writes, read barriers and strict reentry progress look sound.

**Performance remains unresolved.** Acceptance counts establish proof coverage only. Compare paired linked reader and integrated timings against the previous schedule, unrestricted native optimized Rust and fused Rust. Report uncertainty, proof cost and memory. No shipping Rust equivalent exists here. Try interleaving ordered loads with independent lane arithmetic and tune accumulator count against spills while preserving exact events and tail guards.
