# LLP 0050.001.008, One contract through linking — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rcrevise181.txt, SHA-256 d35b58c8e75684f138f9617a90b1ebcda436ab40b9e9fbc74ed05243786d60e7

Scope limits and the 007 separation are sound. Three blockers remain.

**Blockers**

1. **Frozen consumer vs clobbers.** The inspector requires declared clobbers to equal the written set. Any worker with a different scratch set therefore forces a caller edit, and one digest cannot serve every image. Put a clobber envelope in the contract, check inclusion, and state what the digest covers and where the per-occurrence demand lives.

2. **Cost contradicts the decision rule.** "Both algorithms work at the same second use" conflicts with refusing the countdown. Make the tight client a second consumer, or make the bound a parameter. Say whether the receipt is worst-case or per-input. Add step counting before the model digest.

3. **Rust comparison decides nothing.** Bare Rust is the wrong baseline. Name Rust plus a Kani check against `min` and a disassembled call edge, and record its edits and time. Safe Rust prevents the x9 and x2 rows by construction, which counts for Rust. Only image binding, route and instruction cost can favor K. Add a decision arm if that baseline matches the value rows.

**Minor**

- The stale-import row cannot fail in empty directories; seed an old artifact.
- Redirect row: mutate the linked word, not the source demand.
- State the zero-budget expectation.
- The performance paragraph gates nothing; move it to 0050.001.
