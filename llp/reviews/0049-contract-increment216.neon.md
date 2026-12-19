# LLP 0049.017.011, incremental window proof, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before edge controls and rebinding. The independent K-only attempt and the performance measurements were incomplete.
**Input:** Laser-Ibex3.M7rKdG/panel/increment216.txt, SHA-256 7c5269f06cfe2cebe164ca4f087e25b59115859bda8df20da514b5288902a7c6

**Proof Validity & Modularity**
Unifying full recomputation (`rebuilt`) and incremental updates (`bump`) in `Scalar.lean` via `carry_end`, and replacing bespoke induction with library `Loop (Phase × Mark)` in `Window.lean`, is clean and sound. Requiring `zero : i = 0` in `openWindow` matches dropping `add w11,w11,w6` at `test:`. All logged theorems use only standard axioms (`[propext, Classical.choice, Quot.sound]`, no `sorryAx`). Minor hygiene: `Reschedule.lean` still has a stale comment ("Both edges return to test") even though incremental edges branch to `clamp`.

**Controls, Blockers & Practical Fixes**
- **Incomplete mutation coverage (`controls.py`)**: In incremental mode, `stuck`/`stuckAgain` only zeros `#2` on scalar `remove:`, leaving `cancel:` and `pop:` updates untested by negative controls. *Fix*: add mutation variants for `cancel:` and `pop:`.
- **Fragile length check (`positions.py`)**: `reopen` mode asserts `extra > 0` words over the control, which can fail if incremental code matches or shrinks below `pairFirst`. *Fix*: allow `extra >= 0` (or pad whichever side is shorter).

**Limits on Safe Claims**
This is a Draft development experiment, not shipping code or an A+ trial. `Eligible.lean` is conditional on `window` and `v.len ≤ 1048576` at `batch`. Performance and fresh-author transfer judgments remain open.

**Rust Fairness**
Trail has no shipping Rust baseline. `tuned_settle` and `matched_settle` (`#[inline(always)]`) let LLVM inline `feed`+`fare` and elide/combine intermediate stores, whereas K enforces separate calls and exact ordered write logs (including cancelling `str w7,[x9],#0`). `retained` forces `volatile` writes, over-penalizing Rust. Neither comparison isolates the cost of K's ordered-log guarantee.

**How K Can Beat Rust (Same Guarantees)**
1. Cache the stack top in a register to eliminate `ldur [x9,#-4]` store-to-load forwarding stalls.
2. Inline the 2-instruction `clamp` into `pop`/`cancel`/`remove` to remove `b clamp`.
3. Fuse `feed`+`fare` (or accumulate fare incrementally) in one verified entry, matching Rust's inlining without weakening proofs.
