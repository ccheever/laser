# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/architecture69.txt, SHA-256 1c8f88118d3470f8e5fcdd1f3332e55acb780261372405f351fe1d2b3619034f

**Position: reverse the direction of derivation.**

The evidence puts the win in schedule and representation. Exact instructions add 0.3–4.0% over safe Rust on the same schedule, with two intervals crossing one. At the integrated boundary the hand code loses 2.0–5.2% to compact and prepared Rust. The listing revalidates the graph and scans scratch on every entry, a plausible but unmeasured cause. Register control is the last few percent.

**Rust comparisons.** The 25% over shipping Rust measures a data redesign Rust can adopt; compact Rust already has. Prepared Rust is the honest comparator, and K trails it. One author wrote both fixture and graph, and no unchecked-Rust ceiling exists. LTO Rust kept its addresses while the hand code moved, and some medians sit at interval edges (`rows_whole_carry` 0.962 [0.881, 0.964]).

| | A: bytes-up (current) | B: facts-down (preferred) |
|---|---|---|
| Authored | K plus a separate listing | K once, then a scheduled form derived from it |
| Facts | Rediscovered from words | Carried down from K types |
| Proof | Relational, across unstructured cycles | Small checked refinements, then 1:1 lowering |
| Freedom | Arbitrary | What the scheduled form can state |

**B:** derive one explicit scheduled K per definition, with every loop, loan, check, storage version and fact visible. Agents alter it through checked rewrites, or replace it and discharge refinement against K in the same language. They then pin locations, instructions, frame and ABI. Lowering is total, deterministic and optimizer-free, so linked bytes are checked by decode-and-compare. No Clang inside exact regions.

**A is the strongest alternative:** it alone admits code no scheduled form expresses, and it trusts no lowering. But the new inference, stating conditional spans for all 28 accesses without graph semantics, recovers what `valid()` already says. Keep it as an independent auditor of B's bytes.

**Beating Rust** means using facts safe Rust cannot exploit without `unsafe`:
- validated contents of an immutable loan, removing in-loop checks, panic sites and the 272-byte frame;
- a graph witness minted at preparation, not per solve;
- zeroed-scratch typestate fused with construction;
- a transitive stack bound.

**Trusted:** K semantics, the rewrite and fact kernel, per-instruction ISA entries, linker, hardware. Agents, discovery and inference are not.

**Hardest limitation:** refinements that reorder memory under data-dependent aliasing, such as the carried successor and handler self-reads. Outside the kernel's rewrites, B degenerates into A.

**Experiment:** at the integrated liveness boundary, hand-derive scheduled K from `solve` with witness and typestate, and lower it mechanically. Run the existing protocol against prepared safe Rust and a new `get_unchecked` Rust ceiling.

**Falsified if** any of these holds:
- that ceiling sits within noise of safe Rust (no headroom, so invest in ordinary codegen);
- scheduled K fails to beat prepared Rust, interval excluding 1.00, on any layout;
- any access needs a byte-inferred fact or a solver-named rule.
