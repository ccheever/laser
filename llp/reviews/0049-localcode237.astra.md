# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/localcode237.txt, SHA-256 30e3f44c651884a90bd0ac59c3efa123264673255942e69edfac661881789774

## Correctness blockers

- **Epilogue entry.** `walk` accepts an unconditional jump after the output store directly to `.pop`. Inserting `b restore` immediately before the labeled restore satisfies the shown symbolic checks despite the stated prohibition on branching into frame operations. Reject such edges or explicitly permit entry at the complete restore/RET pair.
- **Proof scope.** `agree` holds for every `Plan`. Both executions share `Visit.run`, including memory updates and helper evaluation. Consequently, `equivalent` establishes plan equality and checked iteration arithmetic, but provides no independent refinement proof for register execution, BL/LR continuation, physical addressing, or frame restoration. Treat extraction and these semantics as explicit trusted obligations. A stronger machine-equivalence claim remains unsupported.

## Encoding and ownership

The three Lift BL words should be `0x9400000f`, `0x9400000f`, and `0x94000009`. The first two identical encodings target different helpers. Verify all three at their actual linked PCs. The frame constants and signed word-relative BL calculation look correct.

`resume` kills declared aliases before installing the return sample. `State.put` supports genuine reload semantics. Physical disjointness, initialized storage, output separation and private stack ownership remain external assumptions. Exercise them through the actual ABI harness. The omitted indexed and comparison decoders prevent independent confirmation of UXTW scaling and unsigned comparison encoding.

## Performance advice

Optimized inlined Rust can eliminate the reload, inline all helpers and vectorize. Even out-of-line Rust may forward the stored value. Inspect generated instructions and distinguish strict-trace comparisons from application throughput. No shipping Rust baseline exists here, so these measurements cannot establish production parity.

For K, schedule the independent index increment and countdown between the reload and final BL to hide load latency while preserving every observable event. Explore a verified bottom-tested loop to remove the unconditional backedge while retaining zero-length handling, unsigned bounds and exact progress.

Machine, linked-image and differential evidence remains outstanding.
