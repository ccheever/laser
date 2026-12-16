# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/graphideas65.txt, SHA-256 6c59a0f6eb46b4958b9c0bd7bf6dd55fe57dfbe547562301a9b29153bb292041

## Recommendation

Make `.043` the last specialized probe. Introduce a typed machine sublanguage attached to an ordinary K definition. The portable body remains executable and authoritative. Authors choose graph topology, physical locations, instructions, layout and proof annotations. The compiler knows nothing about rows, carries or solvers.

## Implementation

Build a small Rust frontend and checker alongside the existing compiler. Give each supported Arm64 instruction one typed state transition over register bits, flags, memory and control. Instantiate that semantics for concrete interpretation and symbolic execution. Emit assembler through Clang and independently decode linked words against the authored graph.

Labels declare physical inputs, permissions and author-written predicates over machine state and ghost snapshots of portable K state. Edge arguments describe existing locations. Require explicit instructions for moves. Track initialized bytes, provenance, bounds, alignment, arithmetic overflow and exclusive edits. An indexed read through an edit observes its **current** contents.

Generate local verification conditions between annotated cutpoints. Check every predecessor, require cutpoints intersecting every cycle, and prove progress or observable fuel accounting. Start with checked certificates for bitvector identities, affine ranges and memory updates. Permit separately checked lemmas for harder obligations. Reject unsupported proofs. Show failing edges, register bits and outstanding predicates in source diagnostics.

Compose regions through checked summaries of preconditions, effects, results, loans, failure and resource bounds. Cache proofs against dependencies. Initially expose caller setup as an assumption. Add checked calls and frames incrementally.

## Generality gate

1. Migrate `.043` with arbitrary seeds, interior ranges and indexed self-reads. Prove correspondence to `sweep` independently of whether its descriptor represents `solve`.
2. Freeze compiler and checker. Extract `solve`’s forward initialization scan with early invalid exit and OR reduction. Express it using the same machinery without compiler changes. Require an unrelated application before claiming subsystem generality.

Mutate a missing join input, stale self-read, live upper lane, wrapped address, linked target, nondecreasing cycle and exhaustion boundary. Require rejection or an explicit unproved obligation.

## Performance challenge

`.042` undermines instruction selection as the primary explanation. Test enclosing a complete pass, retaining validated descriptor facts across iterations and keeping carry and differences live across joins. Give optimized Rust identical opportunities. Compare shipping Rust, optimized Rust and unsplit K separately, including validation, construction, ABI, memory and integrated costs. Record paired uncertainty and inspect linked callers. Keep Rust wherever parity remains unresolved.
