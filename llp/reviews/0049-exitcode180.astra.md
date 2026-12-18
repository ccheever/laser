# LLP 0049.017.010.002, Passing exits to machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exitcode180.txt, SHA-256 13c8b4d21ecca53a69d7406a8cedd15182354c303619e791b8d26262ec3f8865

**Verdict: promising, but acceptance remains incomplete.** I found no demonstrated bypass in the prefix checks, inner-to-outer NZCV unwind, or result checking across parallel edges and loop reentry.

- **Branch identity.** `exit.rs::check_exit` records only destination and conditionality. An emitted `cbnz` replacing `cbz`, or `b.hi` replacing `b.lo`, satisfies that check. Preserve and compare the expected predicate and tested register against the decoded instruction. Keep intentional source changes subject to the existing semantic proof.

- **Public rejection test.** The reversed deposit guard accepts any failure and drops `--require-linked-entries`. Require the intended proof refusal explicitly, and separately verify rejection against the original linked client. Otherwise an unrelated parser failure can satisfy the regression test.

- **Interior entry.** The supplied tests reject malformed helper targets but do not demonstrate rejection of an external edge into an expanded invocation. Add an adversarial control-flow test covering direct entry into a nested helper interior and its final producer word.

- **Rust comparison.** `verify` filters backward targets to byte loads for `RUST`, excluding `twice_u32`. A backward error branch could therefore be mistaken for the unrolled loop. Validate the actual loop header and both iterations before accepting placement. Differentially check returned values and written scratch prefixes on malformed widths and odd capacity boundaries.

The unchanged proof composition and independently authored flat controls are appropriate. No performance conclusion follows.

Read-only review of supplied material only. The workspace was empty, so I could not independently run the checks.
