# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerarg410.txt, SHA-256 2e4c8758ca00938700898f8c8701cb4463ab649bffaf5eb50d00be41163d30a4

**Verdict: Do not ratify.** Demand remains thin: `CorePagedColumn` is the sole build refusal (343 lines), already resolved by a trivial scalar split. Constructors in `GcResourceLists`, `GcStageDirectory`, `mount.lsrk`, and `GcBreakPage` illustrate ergonomics, not new source refusals.

**RFC Critique:**
- **.000:** Allowing one 1–4-field plain record is arbitrary yet duplicates `check_result` origin, collision, and private-message precedence logic.
- **.001:** Scalar-expanding into C avoids padding hazards, but adds input-schema versioning, `values::` coupling, and wrapper reconstruction—all achievable today via a tiny Rust client adapter over the split.
- **.002 (Blocker):** Flattening to ordered Wasm scalars still lets hosts swap same-width fields, incurring schema-version and export-prefix churn without ABI-level type safety.
- **.003:** Sound falsifiers, but benchmarking one FFI call per row against in-process Rust `PagedColumn` conflates boundary overhead with algorithm cost.

**Challenging Rust & Safe K Speedups:**
Native `get`/`remove` pay per-call session/poison checks plus `CoreColumnRead::default()` zero-initialization before C overwrites `out`, whereas Rust returns `Option<u64>` in registers. Preserving all guarantees, K can speed up by: (1) eliminating duplicate `core_pages_get` lookups in `remove` and `insert` (return the checked index from `ensure`); (2) using `MaybeUninit` for `out` on `LASER_OK`; (3) batching operations via slices to amortize session checks.

**Criteria:** Withdraw unless genuine refusals recur; otherwise prefer client-side Rust adapters over compiler and ABI expansion.
