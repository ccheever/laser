# LLP 0049.017.012.002, Independent edits under a single loan — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exchanges235.txt, SHA-256 694255b3557051afb6dc81958be2c6bbb0d25cb9e056eed5a3e19799a8624160

**Verdict: Narrow direction is satisfactory after revisions (no ratification).**

Dual opt-in (`commute cells range 2` plus `--commute-edits cells:2`), per-range scoping, derived-address edit authority, and root-attributed inline store checks address prior authority and contract concerns. The typechecked `Commute` kernel is clean: `Log` restricts exchanges to moving reads over provably distinct writes, `insertRead`/`insertSpan` preserve sample numbering, `Scope.run` composes through `Network.walk`, and `conclude` lifts `Together` to `Equivalent` with bounds on both runs.

**Concrete blockers before integration:**
1. Wire `Ranges.allLengths` (on `scope.graph g`) with `Scope.run` and `conclude`, while explicitly proving `fullStatus` on the unmodified graph `g`.
2. Land and test `Quad.apply` edit-bit threading, `FrameCheck` root-loan attribution, and negative cases (read-only ranges, wrapped spans, stale lanes, contract substitution).
3. Verify Lean replay memory/time and a second kernel without compiler changes.

**Rust comparisons & beating Rust:**
Fixed-placement Rust controls bias alignment against rotated K; fused Rust changes the algorithm and elides reloads, so report it separately from placement-randomized external, inline, and schedule-matched Rust. Under identical guarantees, K can beat shipping Rust via 16-wide paired `ldp`/`stp` in `mix` with hoisted `sum` broadcast, interleaved independent vector chains, and length-specialized short-tail dispatch.
