# LLP 0035 layout graph review — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent packet with the research, proposals, compiler diff, port and measurements. No reviewer saw a peer response.
**Input:** Laser-Batch.0rF8KE/panel/batch.txt, SHA-256 30c657256071f8352d22a8af9a146123e651d620c414d6f7af06c3ec5887939a
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation: continue the experimental port.** Keep the bounded completion operation and the emitter fix. Leave the record-slice ABI in Draft and retain shipping Rust. The performance gaps warrant a separate optimization pass.

### 1. High — Verify publication and ownership across interruptions

The arithmetic is sound. Consuming the head preserves `count − tickets`, and every matching occurrence receives the same planned result. Exclusive host access makes gathering and scattering duplicate snapshots defensible.

The remaining blocker is transactional coverage. The 95,576-case model checks successor count and the first continuation, leaving subsequent FIFO contents unverified. `finish_fragment` also relies on an enclosing transfer guard whose lifetime through page writes and retirement is absent from the excerpt.

**Decisive next test:** Exercise a wrapped queue with origin 10, flags 23, a continuation and four identical children holding five available references. Nine successors require eight additional cells. Test seven versus eight free cells, forced growth failure, and interruption after consumption and between page writes. Verify the complete FIFO, unchanged state on ordinary refusal, and permanent poisoning after interrupted publication.

### 2. Medium — Specify rejection precedence

`plan_tickets` can return insufficient holds before discovering inconsistent snapshots. With head `(0,1,1)` and targets `(1,1,1), (1,2,1)`, it returns 4. Reversing those targets returns 0. The model accepts either rejection.

This preserves state but makes diagnostics order-dependent. Specify whether malformed snapshots take precedence or explicitly permit either rejection. Also change the host’s “duplicate target” diagnostic because a single exhausted target can produce status 4.

### 3. Medium — Keep the narrow emitter fix

Constructing the read-only descriptor from the evaluated temporary preserves single evaluation, backing storage identity and access direction. Local native/Pilot tests and cold/warm imports provide useful evidence. Add an executed imported-contract failure test and a negative overlapping-borrow test.

The named loop bound is an acceptable workaround. Positional triples, magic statuses and seven parameters remain error-prone. Introduce named constants and accessors now. Defer record-slice syntax until layout and exclusive-borrow compatibility are demonstrated.

### 4. High — Separate algorithm cost from boundary cost

K trails equivalent Rust on all six primary workloads, by 1.7–30.5%. Against shipping Rust, edges improves 20.7%, but the previous K implementation already improved 20.5%. Burst regresses 46.1%, and batching itself regresses both languages by approximately 5%. K also retains 8,552 additional payload bytes versus equivalent Rust.

The isolated 65.1% deficit includes an opaque generated entry against optimizable direct Rust. The ABI control improves attribution but changes allocation behavior and lacks K’s fuel and trap machinery. Shipping Rust measures whole-design competitiveness.

**Optimization hypothesis:** Profile actual row widths, then specialize the one- and two-row paths and generate a checked contiguous queue append with a wraparound fallback. Preserve fuel, snapshot validation and publication guarantees. Compare against equally specialized Rust, including an opaque standalone Rust control, and rerun all paired workloads.
