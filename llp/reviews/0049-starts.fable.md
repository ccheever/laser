# LLP 0049.000, five starts — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable, Anthropic plan, xhigh effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent advisory design review before results. Each seat received the identical prompt and draft through the measurement plan, common brief, directions and sealed first transfer. Builders never received the reviews.
**Input:** SHA-256 721fbc303ae5ba8f535c89a7bfc2125c5566bdd7442c1dbdca4447127655d735

**Direction:** Keep the trial frozen and add evaluator-side measurements only. Judge architectures by where obligations are discharged, not by source size or timing.

**Confidence:** Moderate. Highest on point 1; point 3 is untested, since I haven't seen K's code.

**1. Falsifier: seed faults in the compiler, not the binary.** The planned tests mutate linked code and inputs, never the translator. After freeze, on copies, inject the brief's lesson faults (emptied operand, read moved across an edit, lost bound) into each compiler, rebuild, and run `check.py`. Every wrong binary it certifies marks that code as trusted. A checker that recompiles and compares bytes passes every planned mutation while verifying nothing about translation. Run it on K too; it measures trust, not disqualification.

**2. Round two: fix the rule before unblinding transfer.** Admit an entrant whose failure is local and diagnosed, and which beats K on some axis at equal or smaller measured trusted base. Seal a second transfer task now, since `accumulate` is spent once results are shown. Give designers failure classes rather than cases, and rerun every round-one test. K gets no iteration; label round-two wins accordingly.

**3. The baselines aren't a ceiling.** Rust and assembly come from a correlated author. Pair safe and unchecked Rust to price guarantees, and anchor on machine bounds (chain latency, store ports). For K, `carry` is a kill/generate recurrence, `c' = (c & A) | B` with `A = ~defs`, `B = uses`, closed under composition. Composing two rows off the dependency chain, `c'' = (c & A1 & A2) | (B1 & A2) | B2`, halves chain latency with identical loads, stores, order and bounds. The check is a five-input bitwise identity, 32 cases. It helps only if K's loop is chain-bound.
