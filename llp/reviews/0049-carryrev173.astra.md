# LLP 0049.019.007, Linked callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryrev173.txt, SHA-256 a8e1000efc62a3885ba7c8e3f7095ed35d96c0beb6f6bc42737e96dda22d1fe8

**Keep the revised trial as a development experiment. No design blocker remains.** Production Rust should stay in place.

The strongest improvement is `Frame.kept.bank_eq`. It connects arbitrary clobber values to the actual producer return while preserving the resumed memory. The old producer’s witnessed query-zero failure, returning rank 48 instead of 0, provides independent evidence beyond rejection of the adapter contract.

Three qualifications matter when reporting results.

- **Rust fairness.** The two spill comparisons isolate the scheduling and handoff changes sensibly. Verify that optimized Rust actually inlines the intended helpers. The split control pays for separate status checks and result reloads, so beating it alone establishes little. Report paired uncertainty against both optimized alternatives.
- **Proof scope.** General register transport does not generalize the four application inputs. Preservation depends on the exact inspected private link. The counterexample establishes linked execution witnesses for both legs, without claiming a complete erroneous `Run` theorem.
- **Experimental scope.** The benchmark exercises zero initial usage, fixed buffer alignment and repeated resident inputs. Reversing assembly link order tests limited placement sensitivity. The supplied excerpt also leaves native upper-half poisoning unconfirmed.

Describe the freeze precisely as unchanged compiler, inspector and leaf proof sources, with regenerated proof terms and revised composition machinery. End-to-end correctness and performance remain pending.
