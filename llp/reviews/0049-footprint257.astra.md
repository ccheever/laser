# LLP 0049.017.014, Machine control across Laser languages — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/footprint257.txt, SHA-256 69a8f16f7323389e5be6617de4a462869c96a198fe44b8b08dd8ba85877fe288

**No blocker found in the stated conditional `Through` theorem.** The body execution, exact event history, returned registers and caller continuation appear consistently connected. Two admission issues deserve attention before generalizing the claim.

- `Loan.nonnull` checks the advanced pointer only. `aliasRegs 0 1 2` with `letter` and `[65]` satisfies the first-site loan despite a null original input base. `Grant` itself permits null input and output addresses. This matters if “excludes null” describes the entire live input. Require original-base nonnull explicitly or narrow that description.
- `Apart` rejects empty intervals located strictly inside a word. With `baseRegs` geometry, `aliasRegs 1665 0 0` rejects an empty input despite zero shared bytes. Define separation through disjoint byte membership, or explicitly admit zero-length intervals. This is a completeness gap under ordinary byte-disjointness semantics.

**Highest-value controls**

1. Formalize both boundary cases above and construct a positive second-site `Loan` witness.
2. Reject a duplicate delimiter read through `¬Through`, even when every address remains authorized and the answer agrees.
3. Execute CMP followed by TST and B.HS to demonstrate stale carry rejection. Also test the reverse producer order for stale Z.
4. Mutate D15 and D16 independently to exercise the preservation boundary.

**Rust comparison**

Matched scalar Rust establishes a useful ABI-controlled baseline. Both paired intervals leave parity unresolved. K remains approximately 3.8–3.9× slower than shipping on plain4096. The exploratory tuned Rust results strengthen the case for testing stronger implementations.

For K, eliminate redundant byte masking after LDRB and accumulate the bitwise OR of inspected bytes, deriving ASCII once at exit. Every delimiter is ASCII, so including it preserves the flag. Benchmark against equally optimized Rust.

Wide loads require a distinct footprint contract because reading beyond the first delimiter violates this exact law. Compare identical grants, tails and inlining opportunities, then measure integrated workloads, uncertainty and memory independently against shipping.

Packet-only review. No independent execution or qualification.
