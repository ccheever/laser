# LLP 0049.012.002, Caller equations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callercheck123.txt, SHA-256 f135bd33e6026170fe14bc6a8858df6d299024c9393ddf7705903d2b5b9e5ec9

## Findings

1. **High — Loop state loses record boundaries.** `body.rs::loop_body` joins already-rendered types with ` × ` without parenthesizing each slot. Carry a mutable `Pair` followed by a `u32` cursor. The emitted state is `Word × Word × Nat`, while `(pair, cursor)` requires `(Word × Word) × Nat`. Lean rejects an otherwise supported caller. Parenthesize every carried slot type and test records in first, middle and last positions.

2. **High — Selected-block reachability is global across roots.** Change `read.pair` to return zero and export `read.pair,lanes.checksum`. The checksum supplies `ex.sites`, so the constant root obtains a substitution theorem without referencing a packet. Exporting that root alone fails. Track transitive selected dependencies per function, including memoized functions, and enforce or explicitly report reachability per root. Syntactic reachability still cannot establish execution.

3. **High — Selection identity remains trusted.** `Packets::new` associates enumeration positions with function names. Lean checks output arity and absence of stores, but never establishes which K function each packet represents. Swap the `duo` and `split` indices experimentally. Both have four outputs and identical parameter kinds. On `[0,0,0,0,1,0,0,0]`, the substituted `split` ignores the second half and returns zero cardinality. Substitution still holds. The attached functional proof should catch this. Bind function identity, exact layout and ordered result mapping to the independently checked selection record. Test non-prefix selections and reordered alternatives.

4. **Medium — Invariant checks omit the exit state.** `loop_body` emits `requireTrue` only inside the successful guard branch. An invariant `i == 0` with initial `i = 0`, guard `i < 1` and update `i = 1` illustrates the difference. Verify K’s invariant semantics. If invariants apply at every loop header, emit checks before testing the guard.

5. **Medium — Functional coverage is incomplete.** The supplied positive theorems cover paired cardinality and checksum. `read.run`/`delayed` remains unproved here. The checksum specification also shares `byteAdd` with packet evaluation. Add an independent per-byte modular arithmetic lemma and the delayed caller theorem.

## Rust comparison

Archive identity supports unchanged code generation for the tested builds. It establishes neither native functional correspondence nor performance parity. Compare shipping Rust and equivalently optimized Rust with matched input validation, batching, target features, tail handling and resource guarantees. Record paired uncertainty and memory costs for isolated and integrated workloads.

K could beat Rust by keeping multiple independent NEON accumulators live across iterations, hoisting proven slice checks and reducing horizontal reductions. Preserve the lane-overflow bound, ownership checks and failure semantics. Measure against Rust implementing the same schedule before attributing gains to K.
