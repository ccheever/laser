# LLP 0038, Paired glyph searches — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first paired implementation and preliminary replay results. See LLP 0038 for revisions and retests.
**Input:** Laser-GlyphPlans.sIZJg4/panel/glyphpair.txt, SHA-256 84991435ffda0764e02e7b8b2049f78ddec2b4fcd931c88bac4e04b616eda41c

**Verdict: revise.** Keep the paired K in the experimental overlay only, as a calling-convention simplification with no speed claim. I agree with dropping the 1–2 row branch and keeping Rust shipping.

**Timing evidence**
- K trails shipping Rust by 46% and 54% on the primaries, and paired Rust by 33% and 44%. Same algorithm, so the gap is boundary and codegen.
- Paired Rust is slower than shipping Rust in five of six cases (indirect, via K medians). Pairing shows no value in either language.
- The control is not clean: it uses bounds-checked `gs[a]` where std is unchecked, and applies `recovery.patch`, which is absent from the packet. Add an unchecked variant and a direct ship-versus-matched contrast.
- Whole + other ≠ all (K: 143 vs 171 µs), so partitioned replays carry order effects larger than the effect under test.
- `short.txt` has a `pair` arm the supplied `query.py` cannot produce. "Open" there is underpowered, not null.

**Semantics on arbitrary inputs**
- Policy and direction match the removed Rust on my reading.
- Guard failures return `0..0` with `reuse: true`, a silent empty line. Lean models this as `none`; K needs a distinct state.
- `.unwrap()` on `cache_plan` adds an undocumented panic path. Define and test the error case.
- Unordered parity pins to std `partition_point` internals, which are unspecified and have changed. Use an in-crate reference probe for the wide path and the oracle.
- `safe_at` truncates `byte as u32` (pre-existing) while `cache_plan` takes u64. Tests only probe `u32::MAX` and `usize::MAX`; add `2^32+5`.

**Verification limits**
- Lean relates `both` to `probe`, hand-transcribed from K, omitting the `rtl` swap, u64 comparisons, wrapping and policy.
- The 2^32 bound appears three times (33, `wide`, Lean) with no shared source.
- `cache.rs.in` (`lookup`, `offsets`, `build_for_flow`, `from_run`) is missing, so those paths are unreviewed.
- The timed checksum ignores `target.start`, `selected.end` and edges. State whether the 16,023 comparison used full dumps.

**Test gaps**
- Unordered rows with inverted ranges (`lo > hi`): the exhaustive case only queries `3..600`, so lo-true implies hi-true.
- Unordered rows above n=8: add a randomized differential, both directions.
- Wide path and the 33-step ceiling: parameterize the threshold so they are reachable.
- Crossing counts, to back "one fewer crossing".

**Ergonomics and ownership**
- `+%` with hand-written carry checks, dead guards (`half>n`), adjacent `lo, hi: u64`, and a flattened seven-field `CachePlan` all obscure intent.
- Public mutable `glyphs` forces every call to re-derive what build already knew.

**Outperforming Rust**
Not at per-decision granularity. Two realistic options:
- Batch a line's decisions per crossing.
- Make `CachedRun` fields private and validate at build, so the 89% whole-run case returns `0..len` in O(1). This helps Rust equally.
