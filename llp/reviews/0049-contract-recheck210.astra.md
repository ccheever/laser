# LLP 0049.017.011, transferring loop proofs, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results after revisions to the loop transfer and its controls. Cold measurements pending.
**Input:** Laser-Ibex3.M7rKdG/panel/recheck210.txt, SHA-256 5fe266c0ba6e8e1d2ac5abdd3f92a6feae2f5a5a406b88d7b58ccabbcd8f167e

## Independent review — Draft LLP 0049.017.011

**Grade B+. No remaining soundness blocker identified for the narrow transfer claim.**

### Soundness and implementation

The revised argument preserves finite execution and ordered writes. `mapSteps` requires a genuinely stopped source boundary. `uniqueReturn` forces the transferred execution to reach the intended target cut. `redirect` separately requires a checked exit and a postcondition invariant under `Bank`. The expanded `quiet` classification remains constrained by the exhaustive `commute` proof.

The publication control now demonstrates the essential distinction. A masked NOP passes routing and exit classification, while exact installation and `Wide.End` reject it. The reordered mutation controls and positive/negative SUB examples address the earlier coverage gaps. Exporting `incoming` removes the misleading source control positions from the adapter interface.

### Remaining findings

- **Medium — Reproducibility.** The supplied `loops.py` builds `OtherLoop` as a test, while `wrap/build.sh` selects `step/refill.lsrm`. The logs support separate linked trials, but the packet lacks a reproducible invocation for installing the reordered provider against the identical compiled `ElmLoop`. Record that procedure and artifact identities.
- **Low — Author experience.** A Boolean refusal conflates incompatible operations, unsupported flag dependencies and exhausted search budgets. Report the first unmatched PC pair, synchronization mode and failure reason. Document the stopped-cut requirement and unique marked return.

### Rust comparison

The optimized Rust build uses native targeting, fat LTO and one codegen unit. Gale explicitly permits eliminating the first cancellation write. Even the retained variant needs emitted-store verification because ordinary Rust writes can be optimized away. Per-visit memory comparisons cannot establish ordered trace equivalence. Trail has no shipping Rust baseline.

The reordered x6 front integrated 4096-mixed result regresses 4.6% against wide and 6.5% against tuned Rust. The `step` column denotes Rust. No direct current-K-step comparison is established.

To beat Rust, test consuming all four inputs on the `short` path by retaining the third cancellation write and cached second value. Preserve ownership, rejection and exact edits. Measure paired writer and integrated costs with uncertainty and memory.

**Keep transfer and controls, retain explicit batch induction, and withdraw the runtime recommendation. Cold-cost improvement remains unresolved. No ratification.**
