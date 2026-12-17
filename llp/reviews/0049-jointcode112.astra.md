# LLP 0049.005, Placement across disjoint views — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/jointcode112.txt, SHA-256 b5028709c423ded24915953a0b3ce984b2fa1b1a850333607b6ecd23fc3f2ecc

**No confirmed silent miscompilation or unsound transfer in this packet.** I would retain the experiment test-only after closing two coverage gaps.

### Essential before retention

1. **Exercise the new budget path against the old admission set.** `preserve_affine_entry_for_every_pair_of_counts` passes `None`, bypassing the revision entirely. The new path returns before the old dominance check. Its justification depends on `Source::Length(i,1)` supplying elements and the original base having at least `len × bytes` forward capacity. The packet does not establish that adapter invariant. Check it explicitly and compare actual entry decisions across asymmetric lengths, empty views, displaced bindings, other element widths and near-limit lengths. Include negative cases for masked, offset and nonunit clocks. Lean validating a budget does not establish preservation of entry admission.

2. **Test mixed ownership independently.** The overlap mutation exercises two mutable loans. Add rejected read/edit overlaps in both argument orders and accepted read/read aliasing where permitted. Distinct `LocalId`s establish view identity, not disjointness. `allowed` grants access through any qualifying argument, and heap ownership and initialization remain external obligations.

### Projector and proof scope

The minimum tracking preserves copied values, the back edge uses the correct decrement flags, and the cursor checks reject accesses after advancement. I found no unit error for the demonstrated u64 sites.

`checks` preserves progress and the original fuel ceiling on either successor. `Guard.quiet` independently establishes access-free termination at the specified PCs for the three full images. Neither establishes general read-trace equivalence. Keep the shortened results conditional on their caller proofs and the mixed result explicitly empirical. The freeze establishes author transfer within a known grammar.

### Rust comparison

The Rust cases establish differential correctness, not competitive performance. Compare optimized Rust using zipped mutable iterators or an explicit minimum, plus shipping Rust separately, including caller and adapter costs.

K’s strongest next experiment is computing the exact minimum once and carrying one countdown even for unrestricted callers. Prove that countdown bounds every cursor while retaining ordered writes, early exits and ownership. Then measure paired native timings, uncertainty and memory costs before drawing conclusions.
