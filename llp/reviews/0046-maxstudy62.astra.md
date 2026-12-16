# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/maxstudy62.txt, SHA-256 6196c802fb2ace32a885b19078e8b4d2d22dc1e7d00a32b89e3a003ba507ccad

# Independent critique of 0046.040

The draft identifies the right ceiling but organizes control around instructions too early. The missing abstraction is an **optional native implementation of an entire portable function**, with explicit contracts at every boundary. Increasing the 64-word limit alone would preserve the central problem.

## Proposed RFC sequence

1. **0046.041 — Selection and obligations.** Attach named implementations to ordinary K functions. Select by target, ABI, features and deployment profile. Distinguish required constraints, preferences, observations and proved predicates independently. Reject conflicting requirements with the smallest identifiable conflict. Keep portable builds independent of native tooling.

2. **0046.042 — Storage and evidence.** Specify layout, padding, endianness, stride, alignment, initialization, allocator, address space, relocation, provenance and lifetime. Introduce reusable validation witnesses tied to immutable graph storage and dimensions. Support disjoint mutable partitions, overlapping immutable reads and phased read-before-write access. Invalidate evidence on relevant mutation. Preserve foreign-caller obligations explicitly.

3. **0046.043 — Native control flow.** Permit named basic blocks, typed register parameters, back edges, joins, multiple exits and decreasing measures. Specify physical registers, aliases, partial definitions, flags, clobbers, spills and instruction order. Authors supply the schedule. Use existing assemblers and linkers, with a small independent decoder and verifier. Avoid introducing register allocation or a general CPU backend.

4. **0046.044 — Complete functions and composition.** Extend through entry, guards, frames, saves, calls, tails, returns, dispatch and module boundaries. Include stack alignment, unwind policy, reserved registers, recursion bounds, transitive scratch, allocation, copies and call counts. Reject impossible register preservation across calls. Account for every bridge.

5. **0046.045 — Machine semantics.** Add target-specific scalar, SIMD, predication, addressing, rounding, floating-point exceptions, atomics, ordering, volatile access and synchronization contracts incrementally. Separate architectural guarantees from cache, prefetch, placement and scheduling experiments. Require explicit feature and fallback policies.

6. **0046.046 — Linked evidence and economics.** Check reachable paths, relocations, veneers, padding, constants, duplicated implementations and final instruction identities. Report the first divergence. Cache content-addressed certificates by relevant dependencies, stream intermediate evidence, bound retained bytes and support independent replay. Measure cold, incremental and unrelated-edit costs separately.

## First winning experiment

Author the complete Arm64 reverse traversal. Carry two vectors through every join, accumulate differences in vectors, load and store paired rows, and reduce once per pass. Validate offsets once. Preserve successor reads before either destination changes, including self-edges.

Specialize the first pass using validated zero scratch. Eliminate old-after loads and derive the second-pass requirement directly from any nonzero use. Subsequently test skipping unchanged stores. More aggressively, precompute fallthrough runs and handler descriptors, charging preparation and memory against actual reuse.

## Proof tiers

Offer explicit trusted execution, differential execution with isolated writes, structural ownership and ABI checking, inductive functional refinement, and linked refinement. Report each independently. Differential execution cannot generally replay external effects or concurrent operations. Require modeled effects or exclude those cases.

## Challenge the Rust controls

The reported 19% gain against rebuilt Rust establishes no language advantage. Give optimized Rust compact indices, native sets, generalized carry, fused preparation, identical validation evidence and every proposed specialization. Include equivalent handwritten native code callable from both languages. Measure shipping Rust separately through emission.

Randomize paired runs, vary graph shape and placement, record uncertainty, peak memory and amortization. Test malformed offsets, empty graphs, self-loops, handlers, exhaustion, exact pass counts and untouched failure outputs. Mutate linked instructions and ownership evidence to ensure rejection.

Keep Rust until each primary workload demonstrates parity or better. Continue experimental sections independently of adoption. No ratification.
