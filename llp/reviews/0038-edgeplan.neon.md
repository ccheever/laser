# LLP 0038, Paired inline edges — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Edges.15kU5a/panel/edgeplan.txt, SHA-256 a520936c044a31f0c6c695f8e31b26ff5e6b576a1b78eec07f38e6db7b3848a1

**Recommendation: Revise** (keep the experiment and revise before the final 18-pair measurement; no adoption without parity, and no K language change is needed yet).

**Semantics & Correctness**
Stack, context, and split semantics match the reference. Opening edges push one-based links and box IDs into `rows`; closers pop links, propagate `split` bidirectionally (preserving splits on cancelled zero-sum widths), and record the active parent box in the upper 32 bits. Unmatched closers leave `active` at `None` (`0`) while retaining their own split bit. Absolute byte offsets stay in Rust (`Edge.byte`, `splits`, `flow.index`), untouched by K. On invalid input, `pair_edges` guards lengths, ranges, and `0x7fffffff` limits safely (returning a `0xffffffff` sentinel), though it mutates the prefix before failing and does not reject a corrupted `link` pointing to a matched closer.

**Scheduling & Memory Ownership**
Paid scheduling is sound: `pair` charges once, caps batches by `work.uninterrupted() + 1` (and 4,096), and advances `due_chunk(n - 1)`, preserving exact per-item accounting including non-box items. Exclusive `&mut [u64]` loans to K end synchronously before any `.await`, so pauses and drops (1,818 tested cancellations) free all owned buffers cleanly. However, holding `rows` and its `owners` iterator across subsequent `grow` and `gather` awaits bloats peak heap and future state (1,376 B vs. `ship`'s 1,240 B).

**K Syntax & Ergonomics**
K's `Slice[u64]`, `edit`, and `facets`/`certify` annotations are clean, and Lean discharged all 681 safety sites. Ergonomic friction shows in noisy `as_u32`/`as_u64` bit-packing casts, sentinel error returns, and proof-driven rewrites (replacing masked addition with guarded increments and keeping redundant `at`/`slot >= rows.len` checks).

**Performance & Rust Comparison**
The five-pair survey is too noisy (e.g., `paint`/`rtl` repeat swings) to infer parity. More importantly, comparing K against `ship`/`prior` overstates K's memory wins: `direct` and `fused` prove that pre-reserving capacity—not K—drove the allocation drop. Against `fused`, K uses one extra allocation and up to 2,768 B more peak heap because it keeps `rows` alive while still using `Parts<InlineBox>` + `gather` and redundantly asserting `owner(rows)` in release builds. (The unexplained +25–61% `public` regression vs. `ship`/`prior` despite `scheduled` gains also warrants investigation.)

K can beat optimized safe Rust without losing guarantees by:
1. Using `Plan.boxes` to allocate `Vec<InlineBox>` directly, eliminating `Parts`/`gather` copies (beating `fused` on allocations and peak heap).
2. Storing the previous active `parent`—not `count`—in an opener's upper 32 bits, eliminating the dependent `rows[slot]` read on close (openers' sequential IDs are already known).
3. Exploiting Lean's `no_trap` proof to elide inner-loop bounds checks (`rows[at]`, `rows[slot]`) that safe Rust (`matched.rs`) cannot prove away.

**Revisions & High-Value Tests**
Revisions: implement (1)–(3), downgrade `assert_eq!` owner cross-checks to `debug_assert_eq!`, drop `rows` early, and investigate the `public` anomaly before the 18-pair run. High-value tests: unclosed boxes at EOF across checkpoints/cancellations; heavy non-box (`Tab`) interleaving across 256/4,096 boundaries; cross-window split propagation on non-nested spans; and corrupted `link`-to-closer refusal checks.
