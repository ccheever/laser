# LLP 0038, Reusing title text — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-TextSpans.3mTNrG/panel/titlespans.txt, SHA-256 82fd828a926f6192b41915741827034baa4a83ccc1d91a834e3a0450cd847803

**Recommendation: Revise** (no production switch; do not add to LLP 0038 as-is).

**Cuts, anchors, and verification.** `normal_window` is sound on valid UTF-8: `normal_stable` restricts flanks to ASCII `[32, 127]` without `"  "`, and backing off 1–2 bytes retains a visible `[33, 127]` anchor per side, preserving UTF-8 boundaries. Rejecting `0..31` is safely conservative. However, Lean’s 893/893 sites prove only trap/alloc safety, and `NormalWindow.lean` is detached. Missing obligations: proving `normal_window` establishes `Before`/`After`/anchors, proving `normal_clean`/`normal_write` match `reference_normal`, and proving `normal_write` preserves UTF-8.

**Ownership, UTF-8, CPU, and memory.** Allocations and peak bytes match shipping (navigation doubles peak via `into_owned` + `join`), and `Cow::Borrowed` is preserved. However, the dirty path wastes CPU zeroing `stop - begin` bytes (`bytes.resize(stop, 0)`) and running `String::from_utf8` over untouched ASCII flanks. In `window.s`, proof-driven guards (`hi<=lo`, `hi>text.len`) leak four extra branches into the backward SIMD loop, and each iteration issues two overlapping 16-byte loads.

**Rust comparisons, threshold, and local scratch.** Pilot `matched Rust` (`word.rs`) is scalar and unfair; `armwindow.rs` (NEON) is mandatory for the full run. Against safe `Spans Rust`, K loses heavily on `spread` (+279%), `threshold` (+150%), `runs` (+43%), and short inputs because outer-flank trimming leaves wide dirty middles to scalar K. The 64-byte threshold is reasonable—avoiding 3–7% short-string overhead while winning by 64–70 bytes—though 32–48 bytes merits testing. `local.rs` clearly earns its cost: validating only a ≤64-byte stack buffer eliminates `resize(0)` and full-string `from_utf8`, cutting narrow-window 4 KB times by ~25–48% with zero extra heap allocations.

**Tests and risks.** Direct tests cover alignments well, but omit invalid UTF-8 into `normal_window` and non-ARM64 targets. The main failure risk is the benchmark gate: pilot duplicate jitter (up to +47% on `middle`) will force `noise.py` to classify results `open` unless variance drops.

**Friction, RFC, and beating Rust.** Fuel loops, verbose `v128_*` calls, and manual proof guards add friction and bloat codegen, but do **not** warrant an RFC—explicit vectors already work. To beat Rust with guarantees intact: (1) adopt `local.rs` (e.g., 256 B); (2) fuse `normal_window` and `normal_clean` to cut FFI overhead; (3) carry one boundary byte across SIMD iterations instead of double-loading; (4) teach the verifier/compiler to elide redundant loop guards; (5) byte-match `0xd8`/`0xe2` in `normal_special` instead of full `decode`; and (6) skip clean interior spans with SIMD to fix `spread`.
