# LLP 0038, Single-line whitespace — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-SingleLine.M8btD9/panel/singleline.txt, SHA-256 1d77de32eff248230e74986684d4863cee95042de66ed5b429f8048c0f82ad56

**Recommendation: Defer** (no production switch). Keep Rust shipping until K's structural ABI overhead is resolved and benchmarks are rerun cleanly against a fair Rust baseline.

**UTF-8, Ownership & Fallback**
The K ABI accepts untyped `Slice[u8]`, relying on Rust's `&str` invariant and silent fallback (`unwrap_or_else`). Because K cannot prove UTF-8 preservation, every dirty input pays three structural taxes: a full-buffer zero-fill (`vec![0u8; text.len()]`), byte-by-byte writes with per-byte bounds checks (`n >= output.len`), and a redundant `String::from_utf8` pass. Meanwhile, `chrome_item_spec` immediately calls `.into_owned()`, neutralizing `Cow::Borrowed` in the primary caller. Keeping two implementations behind a silent fallback also introduces drift risk that only covered tests catch.

**Verification, Ergonomics & Syntax**
Lean certifies only `no_alloc`/`no_trap` (869–873 sites), leaving CSS Text 3 semantics, UTF-8 validity, and even `result.count <= output.len` unproved (rejected by the K frontend). Because the verifier failed on index+width and decrement loops, the author had to write an unnatural continuation-byte-skipping state machine that is harder to audit than Rust's `chars()`, alongside noisy named-argument call syntax.

**Rust Comparisons & Specialization**
The noisy pilot (concurrent builds; duplicate-K swings up to +114.9%) shows ordinary K beating stock Rust on clean ASCII (`-20.7%` to `-39.6%`) but regressing badly on dirty/control/ZWSP/run workloads (`+29.0%` to `+42.7%` vs. stock; up to `+54.0%` vs. `fused`). Neither Rust baseline is fair: `fused` still uses `char_indices()`, while `aligned` inherits K's zero-fill and `from_utf8` overhead. The `tuned` specialization does **not** earn its complexity: it hand-duplicates `white_text_tag`'s UTF-8 byte tables, slightly regresses `wide`, and hasn't been compared cleanly against a byte-fast-path `fused` Rust implementation.

**How K Could Beat Rust Without Losing Guarantees**
1. Verify a `Utf8Slice` ABI invariant so Rust can safely omit `from_utf8`.
2. Support uninitialized write-only output slices and record-field postconditions (`result.count <= output.len`) to eliminate zero-fill and per-byte bounds checks.
3. Bulk-copy unchanged spans (`memcpy`/SIMD ASCII scan) and expose a caller-buffer API for `chrome_item_spec`.

**Counterexamples & High-Value Tests**
- *Direct ABI counterexamples*: `"a \x80 b"` causes `normal_run` to skip `0x80` as a continuation byte and `normal_write` to emit invalid UTF-8 verbatim; `"\x80"` returns `true` from `normal_clean`.
- *High-value tests*: fuzz both exports on invalid UTF-8 bytes; test long ASCII strings with one trailing space or interior `\t` (exposing 2-pass + zero-fill + `from_utf8` cost); benchmark `tuned` directly against byte-level `fused` Rust under the quiet two-layout plan.

**Sub-RFC Verdict**
Yes—a focused sub-RFC for record-field postconditions, uninitialized out-buffers, and `Utf8Slice` is warranted; ad-hoc byte-table hand-tuning is not.
