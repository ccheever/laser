# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/phasefollow77.txt, SHA-256 fe2a27e2a51eb207a443ecee53ba74a6fe2167bda3a93229cf405f1eb6d18607

**Verdict — conditionally sound for the private trial.** The revision addresses transfer from a different immutable argument at the adapter boundary. I would retain one verification condition before accepting it.

- **Argument identity.** Both cursors are selected through roots bound to the same immutable four-byte argument that supplies the clock length. Distinct roots additionally receive the scan-origin guard. A copied cursor derives from the same entry pointer. With faithful, unambiguous bindings, another immutable argument cannot qualify merely because its length matches.
- **Remaining condition.** The emitted guard checks only the scan root, and only for distinct roots. Confirm that `Source::Address(i,None)` independently guarantees the reader root starts at `bounds[i][0]`, and that binding resolution cannot associate one register with conflicting arguments. Otherwise an interior reader pointer defeats the intended correspondence. `loanOK` cannot establish this independently. Add rejection tests for swapped equal-length immutable arguments, an offset reader, and conflicting bindings.
- **Coverage.** `loanOK` establishes reader movement divisibility, which alone does not establish that every consumed record was validated. The omitted indexing and edge checks must establish that coverage on every reachable path, including paths around cursor copies. The packet ends too early to verify this. Kernel decision and linked identity do not strengthen a missing predicate.

**Rust comparison.** The integrated 2.2–2.4% deficit remains relevant evidence against adoption. It does not measure this revision. Compare equivalent optimized single-pass and two-pass Rust and K implementations, including shipping Rust, with identical failure semantics, paired uncertainty, memory costs and separately reported guard overhead.

**Faster K route.** Prioritize the existing single-pass handler. Keep original accumulators live, update private working accumulators, validate each index before its dependent access, and commit only on success. This removes the second edge traversal and the cross-pass loan obligation while preserving failure behavior. Measure register spills and dependency stalls before adding independent accumulation chains, and permit reassociation only where arithmetic semantics allow it. Keep Rust until integrated parity is demonstrated.
