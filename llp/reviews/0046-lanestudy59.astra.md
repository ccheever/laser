# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanestudy59.txt, SHA-256 a1d763cd145c8fc90533eca0ce59b4183df4fd2c38a8f28960cb1a26b00eba8e

## Independent assessment

**Register results.** Pursue first. Allow mixed X and D-lane destinations, with explicit register numbers and field order. Bind each physical vector once, snapshot all outputs together, and prove each field from the final register state. Replace register-number uniqueness with destination uniqueness. Reject partial vectors, unsupported lane expressions and overlapping destinations. Preserve early-clobber constraints and account for every physical alias.

The risk is that C aggregate reconstruction reintroduces extraction, spills or copies. Inspect linked code for all three. Preserve the record’s eight-byte alignment and portable ABI.

**Exact stores.** Investigate independently. Give the block an exclusive, immutable result-base register and a bounded store-only suffix. Initially admit fixed-offset X/Q stores and pairs without writeback. Independently decode each word, prove address bounds, alignment, complete single-write coverage and field equality at store time. Reject subsequent reads, base modification and other memory effects. Model the precise output region in compiler constraints. Comparison mode must use disjoint scratch storage and leave caller output untouched on failure.

Share one bounded symbolic evaluator across both designs. Use compact destination descriptors and a coverage bitmap. Avoid per-block solver runs, generated proof files and persistent assembly dumps.

## Beating Rust

The scalar row win isolates an artificial boundary. The combined loop loses 6.9–7.8% against equivalent borrowed Rust and 4.6–5.1% against shipping Rust. Two Q stores alone cannot establish a competitive design.

Try moving the traversal loop into K, retaining vectors through change detection and committing each update before dependent reads. Hoist invariant checks where proved safe. Give optimized Rust identical opportunities, including inlining, traversal, borrowing and change detection. Keep shipping Rust separately measured.

## Minimum Ibex3 evidence

- Replay both real workloads, compare every transfer, final live sets and emitted bytes. Exercise exceptions, self-edges, short inputs, alias violations and malformed encodings.
- Directly pair both designs and prior integer K against both Rust baselines, across both link orders and at least nine independent processes. Report uncertainty, calls, linked instructions and phase timings.
- Measure stack, foreign allocations, peak memory, clean and incremental compilation, and retained disk bytes.

Require demonstrated parity per primary workload before adoption. Emission remains unresolved.
