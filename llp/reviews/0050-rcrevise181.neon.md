# LLP 0050.001.008, One contract through linking — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rcrevise181.txt, SHA-256 d35b58c8e75684f138f9617a90b1ebcda436ab40b9e9fbc74ed05243786d60e7

The revised scope, digest-frozen consumer, and explicit separation from 007 are sound. The rejection table and decision rules can govern the post-review prototype. Three minor fixes remain:

1. **Cost receipt quantification:** Clarify whether the five-instruction client demands a *universal* bound (refused at proof time for the countdown) or an input-indexed bound. "Refuse the countdown on an input requiring a decrement" blurs a static contract failure with a single-input counterexample.
2. **Caller vs. callee `x2`:** `cascade.lsrm` legitimately clobbers `x2` (`add slot,slot,#4`), while the worker must preserve it. Specify that the inspector checks callee clobbers against the calling agreement separately from caller clobbers, keeping the `x9` and `x2` controls orthogonal.
3. **Dirty-import falsifier:** "Refused *or* rebuilt" weakens the test; automatic rebuilds mask stale-artifact acceptance. Require an explicit rejection of the stale artifact first, then a rebuild-and-reprove pass.

**Rust comparison:** Claiming both Rust and K achieve "zero caller edits" and comparing "evidence obtained at that cost" hides the cost asymmetry. Rust's substitution costs zero proof authoring; K's zero-edit consumer still pays provider-proof and link-verification costs alongside an unresolved 10.5% runtime deficit. Compare *total provider-change cost* against *mechanized guarantee*, not equal-cost substitution.
