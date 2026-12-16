# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/families322.txt, SHA-256 8440ec11692e1bfda62df77cb878a2a8b8bfa71dcb6ca86a26ec717cf105ef8b

**Verdict:** Record-only generics do not yet earn a place.

**Evidence gaps:** Request 16 cites 74 directories needing traits/generics, yet the scan found only 14 multi-field record groups—all private, mostly tiny 2–4 field nominal types (`spatial`, `layout`). Meanwhile, the real client (`pages`: `Entry[K, V]`, `paged_index.rs`, `blocks.lsrk`) is blocked by field loans (`borrow.lsrk`), parameterized operations/callbacks, and ownership—not field-list repetition. Named specializations (`SpacePoint3 = Triple[f32]`) barely move the port.

**What moves the port forward:** Prioritize field loans, safe callback/operation parameterization (e.g., key comparators), and page-ownership ergonomics.

**Wrong-code risks:**
- Collapsing distinct nominal types (`SpaceBasis3` vs `SpacePoint3`) or breaking constructor/label resolution when type arguments unify adjacent field types.
- Bypassing `pub record` checks (fixed-width, no `usize`, duplicate/imported fields) during instantiation, corrupting ABI or interface hashes.
- Misordering expansion relative to `owners::lower` / `fixed::expand`, or corrupting `SourceMap` span attribution.

**Falsification:** This critique fails if record-only generics unblock a substantial share of the 74 directories end-to-end without generic functions or loans.

**Rust comparison & K speedups:** The 1.29× host microbenchmark (0.47–3.62× spread, no allocations/destructors) cannot establish parity with shipping Rust. K can surpass Rust—preserving guarantees—by exploiting closed-world private layouts (field reordering/niche packing for `LaOptionalUnit`/`LaFixed`), specializing static callbacks instead of host round-trips, and using verified `requires`/`ensures` contracts to elide overflow/bounds checks that Rust (`overflow-checks`) retains.
