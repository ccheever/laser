# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/solvercode68.txt, SHA-256 8285337b65aaa803285ff2d338dcff6177b3f3ff83525bccb23e8c456c7a89f1

**Recommendation: Revise** (do not draw performance conclusions or widen the region freeze yet).

**Graph Semantics, ABI, Joins, Failure & Termination**
- **ISA/Flow/Replay:** Encodings for `tbz`/`tbnz`, `movi`, `umov`, `ins`, `lsl`, and `add #imm`, plus `Insert` read-before-write effects and checked address offsets, are sound—except `isa.rs` silently truncates `tbz`/`tbnz` branch displacements (`& 0x3fff`) without checking signed 14-bit range.
- **ABI & Comparator:** `_reference_solve` matches Darwin AAPCS64 (`x0..x7` plus five `u64` stack slots `[sp..sp+32]`, clobbering only caller-saved `x0..x15`, `v0..v7`, `v16..v17`, `v20`). SHA-256, assembled-word, and linked-word gates prevent silent drift between `solver.lsrm` and `solver_reference.s`.
- **Logic:** Validation precedes all writes; empty-graph `limit==0` vs `>=1`, self-edges, `reg>=256` handlers, carry joins (`a==i+4`), and pass-1 `uses` seeding match `carry.lsrk`. Termination holds via even ordered `[start, end]` ranges and strict loop decrements.

**Mistakes Invalidating Comparison & Test Gaps**
1. **Unverified negative paths in replay:** `solver_region` replays only 475 valid Ibex3 traces and merely prints `unvisited labels`. OOB, dirty scratch, `limit==u64::MAX`, self-edges, and unvisited handler lanes are never replayed through `solver.lsrm`; `malformed!(whole)` exercises only the native hand fixture.
2. **Same-author & open-span risk:** One author wrote both graph and control, and `spans.rs` leaves descriptor-indexed loads open, so hardware timing runs unproved memory accesses while `--whole` skips proof checks.
3. **Hobbled Rust baseline:** `walk_graph.rs` retains bounds checks on every inner-loop access even after `valid()`, divides pre-scaled offsets (`t/4`, `lo/2`), and uses scalar 4-word loops. Comparing unchecked NEON assembly against checked scalar Rust violates the RFC's own attribution rule and omits shipping Rust's potentially sparser/block-level algorithm. Add iterator-based safe Rust, explicit NEON Rust, and unchecked-after-`valid` Rust controls.

**How K Can Beat Rust with Equal Guarantees**
- Carry checked relational witnesses from `valid()` to elide inner-loop bounds checks safely—a guarantee safe Rust cannot express without `unsafe`.
- Add first-class 256-bit/SIMD values and whole-pass register residency to K's compiler so K emits NEON directly without hand assembly or call-boundary shuffles.
