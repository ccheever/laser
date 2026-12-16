# LLP 0035 owner profile training — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the owner profile plan, control definitions, measured distributions and source excerpts before timing. Dispositions are in LLP 0035.
**Input:** Laser-Owner-Profile.mjhxM9/panel/rates.txt, SHA-256 c6ff5fde6facbe0201ecf09e564794cc72f5f6ffb5562f820cd272b75fafbf1f

**Direction critique**
*Evidence*: Across `retained`, `large`, and `grid`, 91.6%–97.4% of chunk heads survive (runs up to 256), while `kkf` trails `base` by +5.15% (`[1.74, 7.83]`) and `rrr` by +2.37% (`[0.09, 5.44]`). Yet `repeat,kkf` spans `[-4.01, 2.12]`, and `kearly,kkf` (`-1.89%`) stayed unresolved (`[-4.90, 0.90]`).
*Inference*: Native PGO is likely a distraction. Branch layout in a small owner rarely clears a ~6%-wide noise floor end-to-end when host directory lookups dominate.

**Correctness & measurement risks**
*Evidence*: Clang 22 optimization is trusted outside Lean; K’s `complete` guards every `consume`/`enqueue` with fatal `return 5`; `burst` has zero chunk heads; training uses synthetic streams.
*Inference*: PGO widens trusted-codegen exposure on cold error paths (`3`, `5`). Synthetic streams risk profile drift against real rollover runs. The ≥1% gate is underpowered against `repeat,kkf`’s ~6% interval, inviting false negatives or noise-driven false positives. `burst` only detects code-size/I-cache regressions, not owner gains.

**Rust comparison**
*Evidence*: K checks `consume`/`enqueue` returns (`return 5`) that Rust omits after `q.room()`, across different storage and compiler pipelines.
*Inference*: Within-language PGO deltas are valid, but PGO may flatter K merely by outlining K’s redundant `return 5` branches—masking an erasable invariant cost as a profile win.

**Author ergonomics**
*Inference*: Two-pass instrumented builds, synthetic corpus maintenance, and Clang profile-format coupling add heavy build friction and brittle performance drift whenever checked K code changes.

**Stronger ways to win**
*Evidence*: When `following.is_some()`, the host sets `flags = 16` and passes 6 `u32`s, bypassing the `flags==0 && rows.len()==3` fast path into `plan_tickets`, `FixedArray`, and host gather/scatter loops.
*Inference*: Keep full guarantees by adding a Lean-checked rollover fast path (`flags==16 && rows.len()==6`), proving `consume`/`enqueue` infallible post-capacity check to erase `return 5` branches, and emitting static cold hints on error returns.

**Simpler approach & decisive test**
Skip PGO infrastructure. Run one decisive test: on microbenchmark `(a)` and a hardware-counter profile of `large`, compare one-off PGO on unchanged `complete` against the checked rollover fast path plus static cold hints. If `complete` is too small a share of layout time to yield ≥1%, or static/checked changes match PGO, drop profile feedback.
