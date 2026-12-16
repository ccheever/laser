# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode288.txt, SHA-256 a6b988d344d2bdccfdcc412ba0e9075fee59cda33a62cc09afcf2675147b3f53

**No concrete blockers.**

Earlier P1s are resolved: `check_call_signature` enforces positional labels across all arguments, `transferable` restricts other arguments to `In` mode (preventing `moved` overwrite and excluding temporaries), and `skip` is a static operation slot, not a method receiver. Pilot's `slice_views::writeback` moves the owned `Val::Slice` directly into the `FixedRows` root under strict invariant checks, and cross-module calls retag all outputs before publishing.

**Rust comparison & K speedups:**
Comparing K's per-entry zeroed `FixedArray` to Rust is skewed unless Rust enforces identical checked arithmetic, trap ordering, and non-elided zeroing; Pilot's allocation counts also omit peak live memory and timings. K can accelerate while preserving guarantees by: (1) cloning unshared `Val::Slice` directly in `lib.rs:578` instead of creating a throwaway `Arc` via `share()`, (2) eliding dead zero-stores overwritten before observation, (3) reusing stack slots across disjoint branches, and (4) folding bounds checks against static `FixedRows` lengths.
