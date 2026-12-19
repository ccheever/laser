# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/revision236.txt, SHA-256 a5da47fd3532174b7c7ed98717708b57a3f4a9cb45d1bda572e15c51c6a15057

**No ratification. Satisfactory to experiment: .000–.002 now, .003 after two gates.**

**Caller trial (.000–.002): prior blockers closed.** Region-tagged logs, the single summary, hand-authored plans and in-run evidence answer them. Advice:
- Relabel the parent's ">256 leaf instructions" as aggregate.
- Require kernel time linear in diamonds, not just check counts.
- Benchmark the uninstrumented image, with words and targets matching the traced one.

**.003 blockers**
1. Audit what 256 protects. Any index width, displacement, fuel or `decodeAll` bound assuming ≤256 words turns the lift into false-acceptance risk. Define per-root footprint in the Lean walk too; `check_paths` has only global `seen` and budget.
2. Retained addresses: `consume`'s all-bindings filter is what prevents resurrecting shadowed data. Specify kill-all on every W/X write and helper clobber; check `Group.earlier` and span against the captured index, not current induction.

**.003 advice**
- "Straight-line fragment" contradicts branching fragments; say per-path.
- Claim only: between-header capacity stays 256, procedure size rises at most 4×; single view, in-fragment replay and helper expansion are unmoved.
- Define "substantive": every instruction mutation changes an outcome.

**Rust comparisons**
- Rust guarantees memory safety, not read histories. "Same guarantees" is K's own contract; report idiomatic, ABI-matched and hand-fused Rust separately.
- LLVM likely interleaves `brighten` at 8–16 words per iteration against K's 4 plus a redundant `add`. Expect an in-cache loss and a tie beyond L2; publish per-length curves.
- `&mut` already gives noalias; Neon's alias-check win is doubtful.

**Beating Rust**
- Retained address plus `pair`/`savePair` unrolling only removes K's own penalty.
- Real candidate: LLVM does not fuse `calibrate` passes 2–3. One authorized traversal storing, then reloading through the retained address, keeps every read: two traversals against three. Needs cross-pass exchange authorization.
