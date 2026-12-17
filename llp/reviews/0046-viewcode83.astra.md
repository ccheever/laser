# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewcode83.txt, SHA-256 ef6dbdb3d2cb742a3c05c791b63fdf3e3b70b1cb4386cc7cea4b92757c30f708

## Independent review

**Loan binding appears sound.** The common lifetime is bounded by every retained slice. Private fields, immutable primitive elements and fresh method borrows preserve the association across copies. The reversed `endpoints` mapping exercises the important substitution case. I found no safe Rust lifetime escape in the packet.

### Blockers

1. **Fuel enforcement is unaccounted for.** `solve` exposes arbitrary budgets directly. `quick` can also fall back to `pass_limit` without the adapter’s documented charge check. A 4,096-row predecessor chain with one initial use and no kills requires 4,097 passes, exceeding 16 million row visits. Establish where the actual fuel bound is enforced for every generated entry. Preserve the adapter’s admission rule or demonstrate equivalent enforcement.

2. **Artifact identity is configurable.** Public `emit_borrowed_view` accepts any digest function producing 64 hexadecimal characters. A constant digest defeats stale-pair rejection. Compute the digest internally with a fixed algorithm. Bind the actual compilation target and ABI configuration. `std::env::consts` describes the compiler host. The CLI’s BLAKE3 path addresses the first issue for that caller.

3. **Verification coverage remains unestablished.** The emitter checks `proof.failures()` then passes bare IR to `try_emit_module`. Demonstrate that every selected body and transitive callee receives the intended verified check mask, including formerly unreachable private functions. Test incomplete proofs, cache invalidation, incompatible build modes and ordinary K calls lacking evidence. `no_gc` alone does not establish allocation freedom.

### ABI and correctness

Verify C Boolean representation, slice layout, empty dangling pointers and concurrent calls through copied views. Add differential tests for independently short scratch columns, dirty outputs, invalid final rows, exhaustion and both complete result columns. The packet shows no such integrated results.

### Performance

Compare `new + quick` against `checked`, optimized validating Rust, construction-backed Rust and shipping Rust. Match cap computation, admission, scratch initialization and output consumption. Compare repeated `solve` against equally reusable Rust views with identical budgets. Report paired intervals by placement, actual reuse crossover, integrated costs, allocations, stack and code size.

Try vectorizing the initial scratch-zero and use-bit reductions, branching once before mutation. Specialize the straight-line successor loop while retaining checked fallback. Give optimized Rust both transformations too. No parity conclusion is supported yet.
