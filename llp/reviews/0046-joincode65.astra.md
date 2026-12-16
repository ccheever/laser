# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joincode65.txt, SHA-256 06c6187a13a0335de091c60836fa11167c16181132424b433a4565f94d86b0bf

## Landing blockers

**P0 — No demonstrated machine-code miscompilation.** The supplied leaf appears correct under the stated exclusive-edit, typed-extraction and ABI assumptions.

**P1 — Source binding needs independent negative evidence.** Lean’s `Good` accepts simultaneous changes of `source`, `baseSlot` and `lengthSlot` from 2 to 3. Both transfer DAGs remain unchanged because indexed cells are abstract. With zero state, definitions, uses and `after`, `incoming[0]=1` and descriptor `(0,0)`, the intended result has `p=v=1`. The substituted source gives both zero. Rust extraction checks the source, but demonstrate that replay rejects this coordinated mutation against the original selection. The theorem alone cannot establish that binding.

**P1 — Solver refinement remains unestablished.** Require pass-by-pass comparisons including exhaustion, carry refresh across excluded rows and preservation of all four difference accumulators across cuts.

## Machine and proof findings

- The 27-word listing has correct entry displacement `+26`, conditional displacements `+8/+5`, and back edge `−24`. `CMN`, unsigned `HS`, W-register zero extension and 64-bit scaling agree with K. The final `SUBS` supplies the back-edge flags.
- Vector masks and operand order are correct. `BIC` computes `(carry | indexed) & ~defs`. Differences compare old `after` with that intermediate, before adding uses. Both skip paths preserve incoming carry and avoid the indexed load.
- Eight GP arguments and the four-vector homogeneous aggregate fit AAPCS64. Verify actual linked calls on both supported object formats, including subviews.
- Add a straddling regression with `lo=1, hi=9`, offset 4 on the lower iteration. The fetch must observe old word 4 and updated words 5–7. Strengthen `Call` with `lens.length = edit.length + 1` so descriptor existence follows explicitly.

## Performance challenge

No parity evidence is supplied. Compare optimized Rust with identical grouping, validation, inlining opportunities and vector operations, alongside unchanged shipping Rust and Rust calling the same listing. Measure paired integrated timings, uncertainty, allocations and memory on both apps.

K’s strongest opportunity is hoisting independent definitions and uses loads ahead of the descriptor dependency chain, then eliminating repeated bridge and range checks through proved run-level invariants. Preserve dynamic indexed bounds until immutable evidence justifies their removal. Keep Rust pending demonstrated parity.
