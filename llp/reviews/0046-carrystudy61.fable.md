# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrystudy61.txt, SHA-256 020bec8dbb6e34c41ade0780c71e732ac10358d8797169a56055f949974c2745

Worth having as a capability; unproven as a speed lever here.

**1. u64 lane parameters will likely measure the bridge, not the control.**
Scalar lanes cross the back edge through X: up to four `umov`/`fmov` out and four `fmov`/`ins` back per row, costlier than the `ldp` they replace. Clang seldom rebuilds a vector phi from scalars, so make that the control arm. The candidate is a typed pair: two u64 values in the proof, `kpair` in C, lifetime owned by ordinary K.

**2. Lowering and proof gaps to close first.**
- **Operands:** a register used as input and output needs tied `"+w"`, not `"=&w"`.
- **Proof:** `machine` must seed V lanes as inputs rather than `{}`, require both lanes, and give V its own namespace beside the `registers` guards.
- **Stores:** stores and register results appear exclusive in the emitter. Unless a block can `stp` the reduced row and return a carry, the trial repeats the scalar stores and transfers suspected in the exact schedule.

**3. Best next experiment: a run-level microloop.**
Measure run lengths first; they bound any gain. Then loop over one contiguous fallthrough run of precomputed length, comparing scalar carry, portable helper, u64 lanes, typed pair and compact Rust. Gate on the linked back edge showing no transfer, spill or reload, enforced by an opt-in post-link assertion, which doubles as removal detection. Set a threshold beforehand; if the typed pair misses it at median run length, shelve vector carry.

**4. Rust comparisons are confounded; K's edge is evidence, not registers.**
- **Coverage:** 25–28% versus 42–43% compares different coverage. Rust carries through joins and handlers; K carries only on pure fallthrough, and it scans handler pairs once per lane.
- **Scope:** the 12–13% gap also includes `valid`, the zero scan and conversion. Report solver nanoseconds per row visit.
- **Beating Rust:** safe Rust rechecks `incoming[a]`, `incoming[t]` and `edges[start..end]` on every visit. K can discharge those once from `valid`, keeping the dynamic fallback.
- **Aliasing:** carry assumes `incoming` and `after` are disjoint; confirm the exported boundary enforces it.
