# LLP 0038, Resuming after an edit (revised clean decision) — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the revised clean decision of the experiment. Review predates the corresponding two-layout measurements. The research records the follow-up.
**Input:** Laser-ScanAgain.QM2Iya/panel/checkgaps.txt, SHA-256 e4cb4a1f78c5834e646916fe7c3ef723c6ab497870ec0b5b6b28cf232bdcc258

**Verdict: Defer** (do not keep without pending benchmark data and targeted revisions).

**Insufficient Evidence:** All `lazy` benchmark runs are pending, leaving zero empirical support for this revision. Absence of production input distributions and non-Arm64 timings also leaves the 64/128-byte thresholds unvalidated.

**Fundamental Flaw:** Runtime validation enforces memory and UTF-8 safety, not normalization correctness. As `fault.rs` proves, an in-range dirty `normal_gap` (or false-positive `normal_clean`) silently corrupts output, while `NormalWindow.lean` remains detached—assuming K’s scanner, classifier, clean test, and writer refine the cell model without machine-code linkage. Architecturally, Rust also zero-fills every piece via `bytes.resize` and re-validates the entire output with `String::from_utf8`, even for already-valid `&str` slices.

**New Clean Decision:** Calling `normal_gap` before `normal_clean` fixes non-ASCII bookends around long ASCII middles, but forces two full passes (`normal_gap`, then `normal_clean`) on clean gapless non-ASCII text (e.g., long Arabic/CJK) and adds per-gap FFI crossings on fragmented inputs.

**Optimized Rust Comparison:** `resume.rs` wins structurally via single-pass streaming without FFI, zero-fill, or UTF-8 re-validation, yet is still suboptimal (`pair[15] != 32` stalls on trailing spaces). Meanwhile, `swar.rs` rejects spaces (`0x21`), breaking on every word boundary and acting as an artificially weak safe-Rust baseline on spaced prose.

**Making K Faster Safely:** Without weakening guarantees, (1) fuse vector skipping directly into `normal_clean` and `normal_write` to eliminate FFI ping-pong and double scans, (2) add a printable-ASCII (`33..=127`) fast path to K’s scalar loops, and (3) UTF-8-validate only K-written slices in a scratch buffer before pushing onto `String`.
