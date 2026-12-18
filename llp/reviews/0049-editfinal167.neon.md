# LLP 0049.019.005, Inline machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editfinal167.txt, SHA-256 68564fd4e1c9a469b935b16041cfbd05433f3e60d5a16bcbdbe54e4d6bbbbc34

**Verdict: No concrete correctness blockers remain.**

**Checks**
- **`Wide.connect` frame:** Fixed. `Wide.End` now carries `post := frame.kept s`, and `Wide.connect` chains `Edit.preserved` across the edit run, `result` publication, and return suffix.
- **Write log & `Returns`:** `Wide.Matches` retains the exact ordered `Writes` log, budget stability (`∀ extra`), `Returns`, and `SlotFor 8` disjointness. `Visit.lean` verifies both halves of the 8-byte output across `exactFit` (two visits, 48 writes), `large`, `retry`, and `invalid`.
- **Live transfer:** `Live.check` enforces total decoding, monotonic `Phase` ranks on all modeled successors (rejecting `.indirect` at positive rank), and frame compliance at rank 1. `Live.through` cleanly transfers `v31` in `Mask.lean` and `fillReg` in `ClearMachine.lean`.
- **`lowLane` & `WordChecks`:** `lowLane` now normalizes via `W (s.v a).a`. `WordChecks` exercises dirty-lane masking, mixed vector/scalar store-load boundaries, wraparound, `SlotFor 8` overlap, post-result traps, and `Live.check` rejections.

**Proof limits**
- Partial sequential little-endian Arm64 model (no SP, BL, traps, concurrency, or unmodeled ops).
- `Visit.lean` verifies four concrete inputs only; it neither proves `fit` generally nor authorizes dispatch. `Live.through` assumes reachability.

**Rust challenge & faster K**
Rust/LLVM struggles to emit this speculative 24-word NEON+scalar hybrid with exact-total overflow rollback (`Lretry`) without extra bounds checks or staging buffers. Within K's guarantees, `Lbig` can go faster by hoisting `dup v29.4s, w8` ahead of `b.hi Lretry` (off the critical path, dead on retry) and carrying the incoming total late across the backedge while `Live.check` keeps `v31` pinned.
