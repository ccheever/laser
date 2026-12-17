# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/projection94.txt, SHA-256 7c7ed410973678e5c5391a54647f33ed86c8426ba9ffdde6cef5850c89b179a3

**Recommendation — prototype a dedicated argument projection schedule.** Keep source records and native calls intact. Treat projection as a trusted translation whose correctness requires independent testing.

| Approach | Assessment |
|---|---|
| Argument schedule | Smallest change. Reuses scalar substitution and existing Lean checks. |
| Project all proof IR | More uniform eventually, but expands obligations to assignments, joins, returns, mutation and havoc. |
| Private ABI specialization | Could improve register passing. Adds calling-convention and code-size risks without establishing proof correspondence. Defer. |

**Sound boundary**

- Key each slot by function, original parameter index, nominal record identity, field identity and scalar type. Preserve separate source and expanded indices, including constrained lengths. Allocate distinct slots atomically before lowering.
- Evaluate arguments exactly once in source order. Project captured values in declaration order. Never reorder trapping expressions. Pilot’s current traced literal path revisits trapping children. Fix that before relying on trace agreement.
- Derive contract substitution, field reads, trace events and diagnostics from the same immutable schedule. Independently validate correspondence against typed source IR. Reject incomplete contracts, stale mappings and unsupported substitutions. Replay Lean certificates and inspect actual elimination masks. No new axiom.

**Two trials**

1. **Range forwarding.** Require all three approvals. Put a constrained slice after the record. Reverse named literal fields, introduce competing overflow traps, swap equal-typed fields, remove each guard and replay after edits. Compare forced execution, trap identity and generated branches.
2. **Ibex3 gather.** Add `requires at.ordinal<values.len` to `fetch`. Compute the ordinal locally and check it against the receiving slice before constructing `Row`. Argument projection alone cannot establish a returned record’s provenance or shift arithmetic. Preserve explicit u32 word offsets, four-word alignment, u64 element indexing and sentinel handling.

**Challenge the baseline.** The 1.141× result still loses to one-pass Rust. Test matching fused flat and typed implementations against optimized safe Rust with equivalent boundary costs, plus shipping Rust in integrated liveness. Try two independent XOR accumulators, unsigned shifts and shared guards to expose load parallelism. Inspect linked instructions, spills and branches. Record paired uncertainty, memory and verification costs. Keep Rust pending demonstrated parity.
