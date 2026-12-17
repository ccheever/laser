# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/reusecode87.txt, SHA-256 0bdbc59a95d0cc58a4c8c5935330ac861f3047b25758f9d559a871a4b4a37f2e

## Findings

**High — Valid validators can acquire new traps.** `project` returns immediately after recognizing the first loop, but `emit_stmt.rs` instruments every assignment to its cursor throughout the validator. Reusing `i` for the subsequent edge traversal poisons completed coverage when `i` resets. A formerly successful validator then returns `LASER_TRAP_CONTRACT`. Identify the exact recognized advance statement and instrument only that occurrence. Add a two-pass validator sharing one cursor.

**Medium — Benchmark pairing covers different source from what runs.** `caller_bench.rs` computes `field_link` over the original driver before replacing its suffix with the benchmark adapter. Python subsequently transforms the site and assembly. Consequently different final adapters can share the same inner symbol. Derive the identity from the final generated units before inserting the symbol. Test actual cross-links between ordinary, exact, direct and mismatched reuse objects. The current string assertions establish less.

**Medium — Performance attribution is incomplete.** The paired comparisons omit `scanned` versus `walked`, which isolates moving the audit with the 151-word body unchanged. Synthetic short and long graphs also exclude Rust comparisons. Add both before interpreting traversal savings.

## Correctness and proof

The lexical fact set handles A/B/A correctly. Whole immutable formal substitution, branch intersection and physical disjointness support stability under the stated private execution model. `recheck` repeats call analysis but trusts existing declarations and ownership results. The packet does not establish exhaustive handling of unresolved tail calls or every emitted successful return path.

The C predicate correctly guards grouped reads, accepts the sentinel and checks alignment and range. Poisoning preserves subsequent K rejection behavior. Lean derives coverage from successive observations on fixed words. Construction of those observations from emitted C, snapshot stability and correspondence to machine reloads remain assumptions.

Add tests for later K false/trap after audit disagreement, both graph lanes, empty tables, swapped ordered arguments, cursor reuse and the nine machine mutations under reuse.

## Performance direction

A simpler fast path would bind the independent audit to the already emitted, bounds-checked lane loads using verified IR identities. Preserve the independent predicate and advance coverage once per group. Inspect optimized assembly for redundant loads, branches and the serial coverage dependency. Exploit proven edit disjointness where C alias semantics permit.

Compare against equivalently specialized optimized safe Rust and rebuilt shipping Rust, including validation, graph construction, budgets and allocation costs. Require paired uncertainty, both layouts, stack usage and integrated timings per primary workload.

**Limitation:** Packet-only review. No builds, proof replay, linked-object inspection or timing evidence were available. Production Rust should remain selected.
