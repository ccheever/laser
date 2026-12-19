# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/capacity236.txt, SHA-256 3577a770c061d8d8d9fe8741c7901e2153fd2608abc6b03c2d7a6a6b45fcb220

**Verdict — Hold experimental integration pending two correctness checks.** The successful sweeps establish useful capacity, but the packet leaves two obligations open.

**Correctness blockers**

- **Helper authority.** `Quad.apply` checks the captured root, edit bit and range permission on every access. Its inputs contain no helper grant. Demonstrate that removing `stores root` from `put`, substituting another root, or passing the retained address through a read-only helper fails at the intended authority check. Identical decoded instructions cannot distinguish these declarations.
- **Lean binding.** `fragmentBudget` is a separate generated theorem. Demonstrate that selection requires this decision for every oversized entry, bound to the same decoded words, checked cuts and split mode as semantic acceptance. Test omission of the theorem and forged statistics independently.

**Advice**

The per-root mask and revisit accounting look sound. Add a diamond whose individual paths fit but whose union reaches 257 PCs, plus a suffix shared across two roots. Test exactly 1,024 visits and split overflow with successful value comparison.

`assignReg` correctly removes shadowed aliases. Add helper-local W/X overwrites, pointer-as-data rejection, cross-header reuse and an eight-word access following a valid four-word access near the boundary.

**Rust comparison**

Keep optimized ABI, optimized inline and shipping Rust separate. Measure paired integrated timings, uncertainty, code size, memory and proof cost. For K, benchmark paired vector loads/stores with retained bases and independently scheduled arithmetic under the existing span and exchange proofs. The sweep’s serial accumulator makes larger unroll factors an empirical question.
