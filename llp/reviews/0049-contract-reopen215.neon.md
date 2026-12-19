# LLP 0049.017.011, restoring room after a pop, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results for the layout follow-up against the submitted schedule. The separate direct comparison against batch was still running.
**Input:** Laser-Ibex3.M7rKdG/panel/reopen215.txt, SHA-256 ceba1e84de9dc8d4972c91d4f8ff387141fce347980bd4eab4a6fc7263c1449c

**Verdict:** Valid, well-isolated layout follow-up. Keep as evidence; withhold runtime promotion until direct `pairFirst`-vs-`batch` results are in.

**Trial validity & proof reuse:** Confirmed. `pairFirst.lsrm` changes only `refill`'s branch direction (`b.ne pair` → `b.eq pop`) and moves `pop` after `pair`/`both`, keeping word count fixed (57/61 words) and all other procedures and 10 comparator listings bit-identical (`positions.py`). The proof proper (`Reschedule.lean`, `Window.lean`, `Scalar.lean`, `Eligible.lean`, `Recovery.lean`) transferred unchanged via `align_blocks 16` (`20→20`, `30→29`), standard axioms only. Generalizing `CheckMotion.lean` to label lookups and rechecking both proof libraries is sound.

**Safe performance conclusions:** Against author's `reopen`, moving `pop` out of the fall-through recovers most of the `append` (0.78–0.90×) and `capacity` (0.75–0.95×) regressions and improves `cycle` (0.92–0.96×) and 257/4096 `refill` (0.91–0.96×), while slightly regressing 17/257 `pairs` (1.01–1.03×) and 257 `walk` (1.03–1.05×). Do not chain ratios to original `batch`.

**Rust challenge & how K can beat Rust:** No shipping Rust exists here. `tuned` (`gale.rs`) violates K's exact write-log contract by eliding stores and inlining; `retained` adds volatile barriers; `renew.rs` matches policy but permits inlining without machine proofs. To beat contract-matched Rust, K should: (1) update `w11` incrementally (`min(len, w11 + 2)`) on pop/cancel instead of recomputing at `test`, (2) cache the live top in a register, and (3) widen to 4-input batching preserving all stores.

**Blockers:** Awaiting direct `pairFirst`-vs-`batch` parity across all original integrated cases; linked K selection remains experimental (`proved: false`).

No ratification.
