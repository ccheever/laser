# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday234.txt, SHA-256 c4b9d34619318c5b1edbe50196fd6650e8d25f1721a81773f2981ca56f7fac5e

- **015.000 — High products.** Test whether optimization regenerates the helper call after linking, including size builds. Verify both result limbs across the actual calling convention. Withdraw the fallback on recursion or ABI mismatch. Compare against optimized Rust on identical Wasm targets, including helper extraction costs.

- **015.001 — Loop ranges.** Reject circular entry proofs and back-edge proofs using stale pre-update facts. Mutate a continue after reassignment. Withdraw candidate generation if existing exit construction cannot discharge every surviving fact.

- **015.002 — Widened sums.** Verify both operands refer to the bindings at their evaluation points. Test repeated operands and rebinding. Withdraw only cast linearization if correspondence fails. Count executable gains separately from certification.

- **015.003 — Remainders.** Test destination edits through aliases and joins where one predecessor lacks the bound. Withdraw post-state refinement if invalidation fails. Compare retained bounds checks against optimized Rust.

- **015.004 — Signed slices.** Test overlapping shared reads, owner reentry during an edit if expressible, and partial edits before traps. Withdraw unsupported borrowing modes. Benchmark directly against signed Rust slices with equivalent dispatch and failure semantics.

- **015.005 — Nested records.** Change child field order without changing size or alignment. Require warm rejection of stale descriptors. Withdraw import expansion unless a complete source moves.

- **014 — Fixed arrays.** Distinguish direct indexing from indexing an already borrowed temporary when the index edits the root. Test trap-time child writeback. Withdraw lending independently. Benchmark copy elimination and scalar replacement against optimized Rust with equivalent snapshots, ownership and observable effects.
