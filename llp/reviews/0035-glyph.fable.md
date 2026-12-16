# LLP 0035 incremental line hashing — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the line hash port and bounded addition proposal, research and RFC excerpts, source, tests and paired results. Dispositions are in LLP 0035.
**Input:** Laser-Glyph.hEDwQp/panel/glyph.txt, SHA-256 bbe918ad201d94b496f5bc5b666a11c3c031cd757a709c3f11c3d365e7cdc2b5

**Keep Rust; no promotion.** Arithmetic and ownership hold up (`ZERO4` is `PRIME⁴`; K sees only projected copies).

**1. The layout gate cannot resolve any hash variant.** Hashing is about 6% of layout time (364/5,379 samples), so matched Rust's best standalone gain, −20%, projects to −1.3% per layout. The identical-binary control spans [−8.65, +7.85], and early/late splits flip sign. Make standalone replay of the recorded part streams primary; keep layouts as a regression guard with a stated margin.

**2. K's main gap is unrealised shortcut latency, not the boundary.** From `summary.csv`, without listings: shipping runs at the serial xor-multiply bound, about 0.85 ns per byte on all three workloads. The shortcuts cut a narrow glyph from 56 chain steps to 36, predicting −36% on long; Rust gets −20% and K −10%. K's gain over `byte`, 6.3 ns per glyph, matches the constant length-prefix collapse alone (5.9 ns). Batching recovers at most wire/rust, unresolved on long, and leaves k/wire at +12.98 [+2.71, +21.27].

- **Go faster:** read the `h` dependency chain in both glyph bodies; a zero test compiled as a select waits for the long arm. Classify each glyph once, off the chain, and dispatch to a straight-line 36-step certified body or the literal one. Mirror it in Rust; batch afterwards.
- **Falsified if:** the listings already branch with nothing extra on the chain; long stays short of about −30% against shipping in both languages; Rust reaches it and K does not behind the same ABI; or replayed traces mix glyph classes enough to cancel it.

**3. Evidence and adapter rest on things nothing guards.** Equality gates every match, so identical layout bytes cannot detect hash divergence. Only the traces and the 4,096-record test can, and that test never zeroes exactly one offset. The adapter assumes `finish()` exposes the whole hasher state and std's unspecified `Hash` encodings; `compile_error!` checks neither. Assert `ZERO4`/`ZERO8` against `PRIME` products rather than adding syntax.

**0035.003: defer.** The dead check costs a few instructions in a cold function and moves no timing. When a second kernel needs it, prefer admitting bounds on variables that relevant facts mention, capped, over the shape-specific search, and first establish whether `end ≤ MAX` exists as a hypothesis or is only filtered. Also defer new ABI, raw pointers, intrinsics, join changes.
