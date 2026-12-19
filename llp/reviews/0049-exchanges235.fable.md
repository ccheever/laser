# LLP 0049.017.012.002, Independent edits under a single loan — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exchanges235.txt, SHA-256 694255b3557051afb6dc81958be2c6bbb0d25cb9e056eed5a3e19799a8624160

**Advice: direction satisfactory; integration not yet.** Advisory, not ratification. Packet only; nothing run, so "typechecked" is unconfirmed by me.

**What holds.** Dual opt-in, per-range scope and directional `Log` answer the earlier objections in shape. `readWrite`/`insertedRead` depend only on `separate` and `earlier`; the `≤256` and span-delta tests are search heuristics outside the argument. Reads never cross reads, so pass fusion stays unreachable.

**Blockers — please supply:**
1. A composed theorem over unmodified `g`. `allLengths` on `scope.graph g` gives `fullStatus` for arranged trees only. Include `#print axioms`.
2. Scope in the statement. `Scope.run` holds for any `Scope`, and `Log.trans` is unbounded, so `Equivalent` confines exchanges to neither range 2 nor a block.
3. Projection lemmas: read subsequence, write subsequence, per-cell history. `members` loses order and multiplicity.
4. The authority diff (`Quad`, `.derived`, `FrameCheck`), absent here. Does `writesView` check the `.store` target is the root?
5. The vector `mfour`. The block shown is scalar with no `commute` line, so `arrange` is unexercised.

**Rust.** 1.81–1.89 is unattributed: add scalar-reordered K, schedule-matched and intrinsic Rust, and beyond-cache sizes. Fused Rust offers final-state only; report separately. K's same-guarantee edge: one `sum` broadcast, 32-lane `ldp`/`stp`, and proven non-overlapping q/d/s tails against LLVM's scalar epilogues.
