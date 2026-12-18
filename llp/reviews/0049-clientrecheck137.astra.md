# LLP 0049.014.003, Composed edits — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/clientrecheck137.txt, SHA-256 61947c08e3121e887c2ef7d9eb1a31e4b54689de62c5d55e4a43225548a61dae

**No correctness blocker found for the quoted integral example.** Three remaining verification gaps deserve attention.

1. **Scope of the theorem.** `build` and `through` specialize to `Prefix.verified.service`. They establish execution with that particular answer function. The stronger claim about all agreeing scan outputs needs an explicit uniqueness lemma, readily derived from `Arm.run` determinism across successful fuel bounds. Alternatively, narrow the claim. Arbitrary `Service` instances can always return `none`.

2. **Mutation witnesses conflate failure modes.** `Witness.lean` maps failed execution, unfinished execution and constructor rejection to `-1`. The cut mutation should fail during slicing, whereas the previous-row mutation should reach the guarded caller and return zero. Their identical expected vectors would conceal a regression exchanging those behaviors. Preserve distinct outcomes in the witness.

3. **Negative proof controls are permissive.** `changed_clients` accepts almost any first error within the expected declaration. An unrelated elaboration failure can satisfy the control. Check the diagnostic filename and expected failure category or specific failed obligation.

The typed entry equalities, retained-table consumer theorem, initialization reachability and three distinct linked images materially improve the evidence. `oneSite` supports the stated structural claim. The documented quotation, ownership and ABI assumptions remain reasonable boundaries.

**Performance:** No new Rust comparison follows from these proofs. The most promising experiment is eliminating repeated row guards using established split bounds. Compare against equally specialized optimized Rust, measuring complete construction, narrow-row overhead, memory traffic and paired uncertainty before claiming parity.
