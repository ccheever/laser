# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/compcode94.txt, SHA-256 5aad617c2fe6200d96a51d174ab5891f4390de078a262528e7852996312fe81a

**Blockers**

- `laser-verify/src/witness.rs::serialize_module` and `result_hint` — `complete_result` checks that each clause generated some goals. The certificate check rejects missing entries but does not establish that every exit supplied every expected certificate. Require explicit per-exit goal coverage before publishing a hint. Test two returns where only the second violates identity, a partially unsupported conjunction, and a missing certificate. Verify downstream checks remain.
- `laser-verify/src/record_args.rs::pack_record_results` — counting syntactic writes permits a destination executed repeatedly inside a loop. `collect_modified_vars` now includes these slots, but the packet lacks a regression demonstrating invalidation across backedges. Test successive calls with shrinking bounds, a skipped call, and `continue`. Require the stale index to retain its check.
- `laser-pilot/src/trace_sched.rs::trace_record_arg` and `record_arg_tests.rs` — the asserted trace contains three identical `22` events. It cannot detect their permutation. Use distinct opaque operands, reversed equal-width fields, and two independently trapping siblings. Check exact witness operands against source-derived expectations, Pilot replay, and forced/native failure prefixes. Add equivalent singleton-return tests. The supplied tests never exercise projected results end to end.

**Additional coverage**

- `preserve.rs::check` resets aliases and intersects incoming sets appropriately. The stale-lane mutant can fail on its first visit. Add a backedge-only clobber, address writeback, and actual x8/x14 schedule mutants.
- `operations.rs` checks nominal results and plain records. Exercise both concrete specializations through native execution with swapped and duplicated successors, including sentinel and malformed inputs.

**Performance**

No optimized or shipping Rust measurements appear here. Compare equivalent safe Rust with matching inlining, representation, failure behavior and conversion costs, alongside shipping Rust independently. K could win by retaining pre-scaled rows across consumers, specializing the reader, and eliminating proven redundant checks while preserving residual checks. Require paired integrated timings, uncertainty and memory costs before claiming parity.
