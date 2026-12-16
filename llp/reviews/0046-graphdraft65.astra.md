# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/graphdraft65.txt, SHA-256 054a6ca8713c4902b47044343a35c9cc014cab52f453ee97e2e6aae9b005b21c

**Keep .044 in draft.** The direction risks making the verifier’s current proof strategy part of K’s permanent programming model. Specify the observable semantics of labels, transfers and storage independently of cutpoint placement, certificate format and proof search. Authors should supply relationships the compiler cannot derive.

**First executable step.** Publish actual typed K syntax and implement a source-to-graph query for a small scalar loop with a conditional load, two paths joining at an update, a back edge and an early return. Require an author to change the induction direction and branch arrangement without compiler edits. Produce deterministic offsets, successors, register-bit dependencies and missing facts.

Reject malformed operands, ambiguous labels, nonexistent targets and invalid layout during graph construction. A read-only query should retain inspectable graphs with deficient incoming definitions, unresolved bounds, stale storage facts or unproved progress. Diagnose each offending edge. Native execution requires all applicable obligations closed, including ABI correspondence, linked-word agreement and observable fuel prefixes.

**Soundness fixture.** With `lo=1`, `hi=9` and sufficient buffers, the first iteration writes `incoming[5..9)`. Let the second select target 1. Its read combines untouched index 4 with newly written indices 5–7. Require proof and differential tests for this mixed-version load. Also establish when reordered vector stores preserve K’s observable state at fuel exhaustion.

**Generality gate.** Freeze the proof library and lowering dependencies too. Reserve an undisclosed holdout with different control flow and memory dependencies. Record author annotation burden and distinguish reusable lemmas from algorithm-specific compiler knowledge.

**Rust comparison.** Identical hand instructions isolate caller costs. Give optimized Rust equivalent opportunities to fuse passes, retain state and amortize validation. Measure shipping Rust separately at its real boundary. K could win by carrying checked loan and validation facts across passes while keeping reductions in registers. Require paired timings, uncertainty and memory costs before adoption.
