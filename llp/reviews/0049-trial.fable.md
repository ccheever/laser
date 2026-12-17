# LLP 0049, independent language trial — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable, Anthropic plan, xhigh effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent advisory design review of the trial before results. Same prompt, first three sections of the draft, brief and transfer for each seat.
**Input:** SHA-256 cc39f78feaa4942972cd5a7635b2861fd0b7f745c1d19c175606dc18b36ad965

**Verdict.** The trial can detect a radical simplification at leaf scale but cannot bound one. A win is an existence proof; a loss is one author's attempt at a brief already carrying K's vocabulary (borrows, trust tiers, boundary control).

**1. Blind spot: leaf kernels and the denominator.** All three tasks are single loops over caller-lent buffers. K's complexity presumably pays for composition and ownership, both deferred, and halved application tokens may relocate burden into the checker. Without a matched K slice (the concepts and trusted code these tasks exercise), "dramatically simpler" is confounded by subset choice. Supportable conclusion: "for leaf kernels, N concepts and trusted base T met these tiers on linked code," never "K is needlessly complex."

**2. Decisive falsifier: evaluator-authored mutants.** The checker's own author chooses the brief's negative tests. Have the evaluator seal mutation operators now (register, offset, condition, store order, clobber, stale evidence), apply them mechanically to each linked loop, and submit the results to both frozen checkers without executing them. One accepted non-equivalent mutant is a false certificate and voids the simplicity claim. Kill-rate parity is the matched measure.

**3. Rust is an anchor, not a control.** Idiomatic slice equality calls Apple's hand-written `memcmp`, delegated code outside any linked-identity claim. On carry, every arm likely sits on the same loop-carried AND-NOT/OR chain, so a tie measures the recurrence, not the language. Add an independently hand-tuned assembly ceiling.

K can break that chain: compose two rows' kill/gen masks, in visit order, off the critical path, `c'' = (c & ~(d1|d2)) | (u1 & ~d2) | u2`, halving chain latency per row (a win unless stores bind first). Exclusive edits license hoisting loads above stores, and because the identity is bitwise, a one-bit, 32-case check proves it without a task-specific rule.

**Direction.** Run unchanged as an existence test, add the mutant set and K slice, and seal a composed-caller task for round two. Confidence 0.7.
