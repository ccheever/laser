# LLP 0035 layout graph review — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-12
**Method:** Independent read-only review. This fresh packet includes revised sources, test drivers, measurements, limitations, research and proposals. No reviewer saw another response in this round.
**Input:** Laser-Blocks.qIlPzO/panel/blocks2.txt, SHA-256 77eea89b079a44cb8b5321e1aa16603820e323a1180b4d1dd05324a9ca44ad34
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation — keep the opt-in admission and packed ring as experiments.** The combined owner supplies an independent use case for nested numeric rows and synchronous scalar borrows. Keep the selector and radix backend deferred. I found no demonstrated FIFO defect blocking this experiment. Retain shipping Rust.

1. **Compiler admission — high confidence, conditional experiment blocker.** `numeric_row` provides a credible recursive layout check. However, `paged::admitted` accepts slice operations solely on constructor presence. `check` validates formal modes, while the element whitelist lives at the host boundary. Safety consequently depends on elaboration preserving operand types and write authority through helpers. Direct slice reads conservatively lose shared projection eligibility.
   **Decisive test:** Redirect an elaborated helper’s store from an editable output to a read-only input without changing its declarations. Require rejection before C emission or establish the trusted validation step that prevents this IR reaching emission. Separately reject slice operations on standalone loans. A reachable unauthorized write blocks retaining the change.

2. **Ownership and refusal — high confidence, adoption blocker.** Parent credit and preflight look correct, including consumption before child publication under terminal trap semantics. Host recovery remains incomplete. `evict_older_epochs` takes a cache entry before scheduling its final fragment release. A refused scalar append outside a drain can panic without setting transfer poison.
   **Decisive tests:** Fill 248 jobs, force the next block allocation to fail during eviction, catch the panic and inspect a surviving alias. Require preserved ownership or terminal invalidation. Independently queue 31 host jobs followed by one two-edge parent. Drain the hosts, forbid allocation, then consume the parent. This forces two-run collapse with coincident relocated cursors. Check exclusion and break counts separately after each step.

3. **Directory movement — high confidence, adoption blocker.** The 2,096-byte idle result is valuable. The sawtooth tests miss repeated directory doubling. For directory capacity \(D\), oscillating between \(248D-31\) and \(248D+1\) jobs can release and recreate the larger table every cycle.
   **Decisive test:** Use \(D=32,768\). Measure copied bytes and growth latency over repeated cycles. Each doubling copies 256 KiB of pointers, exceeding shipping Rust’s 128 KiB release-chunk size. Hide the intricate cursor and link invariants behind a checked library deque.

4. **Performance — high confidence, adoption blocker.** Paged K loses 26.4% on shipping burst and 25.8% against contiguous matched Rust. Direct K costs 156.6% more than the latter. Neither Rust control duplicates paged storage and boundary costs. Shipping scalar `Pending` also substitutes eight-byte jobs. Unresolved intervals establish no parity.
   **Decisive test:** Compare identical paging in optimized Rust and a separate matched-ABI control. Test checked run initialization and fused ordered successor submission plus bounded advance in both languages, preserving refusal and callback boundaries. Confirm independently across direct and integrated workloads before considering adoption.
