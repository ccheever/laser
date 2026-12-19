# LLP 0049.017.011, read rule and split checks, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the additional tests and transfer results.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer206.txt, SHA-256 7053b51f70b2a91d8c6f14938b472f0b53fcce3a890c9b9e641f4009a7af9e79

**Transfer & Scope**
The added evidence is sound and well-scoped. `Pop.lean`’s `lastZero` and `alias` (both `[propext]`-only across all four `step` images) cleanly close the symbolic-alias, repeated-zero-write, and missing-memory gaps without introducing non-aliasing premises. The eight-image `reproof` logs close the outstanding `Prefix.consume` replay. Ibex3’s `Field.lean` and `Schedule.lean` demonstrate genuine cross-domain transfer of `ForwardReads` across five placements and two apps, though those incidental timings carry no production authority.

**Added Assertions**
`CHECK_SPLITS` exhaustively tests 236,196 two-visit ternary cases (including even splits, empty chunks, and guard cells) under ASan/UBSan, and `build.sh` verifies all six K procedure words match the timed binary. One minor scope gap: `splits()` exercises integrated `impl[j]` (`settle`) only, not isolated `calls[pass][j]`.

**Measurement**
The ABBA proof-cost probe is a material finding: while `ForwardReads` compiles in 0.23s, the revised `ElmFeedMachine.lean` rises from 9.9–11.6s (~692 MB peak) to 16.0–16.1s (~945 MB peak), a ~49% time and ~37% memory regression from tactic expansion.

**Unresolved Issues**
No ratification. Because writers and the timed harness are unchanged, all prior performance/benchmarking gaps (cancelling-pairs loss, size-17 overhead, odd-only timed splits, non-idiomatic Rust controls) plus `proved=false`, `selectable=false`, and proof-text splicing remain open.
