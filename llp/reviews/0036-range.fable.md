# LLP 0036.004 checked writes, original trial — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.004.
**Input:** Laser-Ranges.CevLgD/panel/range.txt, SHA-256 d36826732c08b4f724ade80d57b27f7b2db78d8520ea33399bb8fdd4813415b0

**Verdict: run 0036.004 as a narrow diagnostic; don't grow the trusted emitter on this evidence. No adoption.**

**Diagnostic: suggestive only.** Plain ASCII improves in every guarded arm (1807 → 1158–1305 ns), so removing per-store checks is real. But 2.15 → 1.52 µs is the best of five arms: equivalent arms span 1.52–1.87 on CRLF, and rows the edit shouldn't touch (`early`, `late`) spread 8–15%. No intervals, initialized storage only, and the script's vector-store count is 0 in every arm, so the mechanism is unconfirmed.

**Blockers (semantics, ownership)**
- `Vec<usize>`↔`Vec<u64>` identity rests on std's unspecified in-place collect; for reused `self.roots`, losing it allocates every step. Generate a `usize` binding under a 64-bit cfg with a layout assertion.
- `Ok(0)` is refusal for boundaries but success for zero bodies. Separate status from count first.
- `validate` hardcodes two parameters; output-only needs its own closed check.

**Simpler.** Version any fixed-trip loop with one cursor store and one increment: hoist `n==w` and capacity, keep the value expression arbitrary and sequential, let Clang vectorize. The two accepted shapes are exactly the two producers, which is overfitting.

**Ergonomics.** Roots needs a cursor loop plus clear/reserve/append against one Rust line; record that as a K loss.

**Fair Rust.** Parity bar per workload is the fastest of range, word and validating same-ABI Rust, frozen before timing and tuned by someone other than K's author. Rust gets every algorithmic change K gets. Report trusted-`&str` and opaque-bytes separately. Add rebuilt binaries with shuffled link order, a second architecture and real text.

**Faster K, same guarantees**
- ASCII is scanned three times (host `is_ascii`, `all_ascii`, LF pass). Scan once and hand off to the general loop at the first high-bit word, seeding history from the previous byte's class. Only true boundaries are written, so the suffix survives.
- Generate a 24×19 transition table from `advance`, exhaustively checked against the readable source; this targets the 125-versus-90 branch gap.

**Second producer: yes,** as a generality and non-inferiority control. Rust's `extend(0..n)` is already near-optimal and negligible in `solve`, so expect no win. The recognizer was shaped from it; find a held-out third writer.
