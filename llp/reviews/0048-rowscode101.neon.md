# LLP 0048.002, Frozen machine authors — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowscode101.txt, SHA-256 91cea5664af07892bc690400fa214536c2981d527962f86092736ff429fedfc5

### Blockers & Gaps in New Changes
No soundness or ABI blockers were found in `adjacent.lsrm` or `expert`: both preserve pass prefixes, self-edges, handlers (`reg >= 256` no-op), dirty refusal, and `limit == 0 / ALL`; `adjacent.lsrm` stays within caller-saved `x0..x15`, `v0..v7`, `v16..v23`. However, several case-coverage and comparability issues remain:

1. **Replay gaps**: `replay_rust` returns early on side-column length mismatches before invoking `expert`, leaving `expert`’s length-refusal branches untested. It also asserts uncapped `call::<5>` equals capped `expected`, showing no replay case exercises cap-induced early termination.
2. **Rescan coverage**: `verify` checks `rescan_quick` (`call::<1>`) on Ibex3 functions but omits `rescan_compact` (tested only in `replay`).
3. **Timed-loop asymmetry**: `alternate::<4>` (`rows_tuned`) calls `price(&g, limit, 2).0` inside the timed region, executing `u128` charge math and `assert!(cost <= 10_000_000)` that K’s `affordable` does not perform.
4. **Placement verification**: `alternatives.py` verifies address movement across link orders for K symbols (`_authored_*`, `_incumbent_*`), but not for Rust controls (`expert`, `same_rust`, `integrated`, `original`), leaving Rust code-placement sensitivity unverified.

### Challenging the Optimized & Shipping Rust Comparisons
- **Tuned Rust (`rows_tuned` / `live_tuned`) is contract-bound, not a native ceiling**: At the prepared boundary, safe Rust pays bounds checks on indirect lookups (`inc[a/4]`, `inc[b/4]`, `edges[start/2..end/2]`, `inc[h/4]`) and relies on LLVM auto-vectorization of `[u64; 4]`. At the full boundary, `live_tuned` and `live_uncapped` force Rust through K’s `CheckedView` writer (`write_graph`), fixed 256-bit columns, and `convert` back to native output—charging Rust for K’s FFI layout.
- **Shipping/specialized Rust (`live_original`, `live_specialized`) is context, not an optimized native baseline**: `live_original` reflects shipping code rather than a tuned native Rust solver (which would use basic-block summarization, worklists, and dynamic bit-width—e.g., 1 word when `regs <= 64`—without `CheckedView` round-trips). Beating `live_original` does not establish parity against optimized native Rust.

### How K Could Beat Rust with the Same Guarantees
Currently, `adjacent.lsrm` **loses algorithmically** to `expert` on pass 2+:
1. **Add pass-2+ dirty-skip**: `expert` skips fallthrough rows whenever `!dirty`, avoiding `defs`/`uses`/`after` loads and `after`/`incoming` stores. `adjacent.lsrm` unconditionally loads and stores every row every pass. Tracking a dirty bit in a GPR across fallthrough runs preserves exact pass prefixes and cuts pass-2+ memory traffic.
2. **Split pass 1 from pass 2+**: `adjacent.lsrm` reads `uses` twice (in `scan` and pass 1) and loads zeroed `after` on pass 1. Splitting pass 1 eliminates the `uses` pass in `scan` and skips `ldp q18, q19` / `eor` on pass 1.
3. **Skip unchanged stores on pass 2+**: Only execute `stp` for `after`/`incoming` when `prev_after ^ new_after != 0`.
4. **Press K’s structural advantage**: Once K matches `expert`’s dirty-skip, `reuse fields` elides the indirect bounds checks safe Rust must retain, and explicit NEON avoids auto-vectorization variance (with further headroom if a post-freeze compiler elides handler bounds checks on `w13`/`w11`).

No ratification; keep Rust in production.
