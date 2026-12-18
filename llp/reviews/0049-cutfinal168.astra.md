# LLP 0049.019.005, Inline machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/cutfinal168.txt, SHA-256 c87bafdb35752a8fd96db62a37462cf79194d2a27fa680af2f463fd5d94ce901

**Keep the revised design and trial. Retain Rust in production.** No remaining soundness blocker is apparent in the supplied proof. Two gaps remain.

- **Missing third-visit control.** Redirect the exhausted loop through `Lscatter` once more, then exit before another store. Require `Wide.check = true` and `checkBoth = false`. This isolates visit counting from result correctness.
- **Performance remains unresolved.** Both initial 4,096-word fit intervals show regression against NEON. Identical-code placement effects and noisy reversed runs preclude parity claims. Shipping Rust remains unmeasured.

**Bind setup to use succeeds.** `beforeLoop` excludes an earlier header or consumer. `Mask.pattern` supplies the actual decoded setup state, including padding. `First.split` binds both lookup continuations to their witnessed states and replayed memory. Strict ordering, four-site coverage and mandatory transitions eliminate the identified vacuity. `lastCut` rejects a third consumer entry before publication.

The optional export is deterministic, bounded numeric data. Unique resolution, range and existing-label checks preserve the trust boundary. Names establish neither source identity nor branch authority. Exhaustion, failed first matches and undecodable destinations fail closed. Ordered edits, separate ABI publication and return status remain checked.

The separate fit/hit certificates share a fixture. Native execution checks the actual handoff on unchanged bytes. Neither establishes linked-program correctness. Require `LASER_LEAN_CHECK` for reproduction.

**Next experiment:** overlap independent scalar pair additions with NEON reductions and register transfers, preserving overflow validation before stores. Reprove exact effects and ownership, then measure isolated and integrated costs against equivalent, independently tuned and shipping Rust with randomized placement, paired uncertainty and memory accounting.

Static review only.
