# LLP 0038, Selecting whole runs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the sixteen-row candidate and first timings. See LLP 0038 for the follow-up controls and decision.
**Input:** Laser-LineChoice.ORuggq/panel/wholechoice.txt, SHA-256 e05df455ba766571c012b8566040b8de8351f9418bf53d2751d34fbcc2c4cec9

**Recommendation: Withdraw** (preserve only as a negative experimental record; no shipping change).

**Is projecting this window worth the complexity? No.** Per `protocol.md`, a local K specialization must pay for its projection at the caller. It does not:

- **Runtime/memory:** On primary `captures`, full prepare+layout is flat vs `initial` (+0.24% [-1.55, 1.96], noise 3%, open). In `choice_captures`, it is open vs `initial` (-10.8% [-12.03, -4.03], noise 7.9%) and **slower than `matched` Rust** (+25.04% [20.31, 41.29]). Even on `choice_switch`, beating `initial` (-32.8%) and `ship` (-14.1%) loses to `matched` Rust (+31.49% [28.09, 36.1]); `choice_mixed` loses by +25.61% [24.18, 28.82]. Heap metrics match `initial`, but inspecting the linked Arm64 helper exposes a 496-byte stack frame zeroing 448 bytes (`[RunCandidate::default(); 16]`) on every call, even when `n<2` exits early.
- **Correctness/ownership:** The host blindly trusts K’s count (`whole_until`), so an over-count would skip `check_run`. Padding absent glyphs with `first` implicitly couples `project()` to `whole_prefix()`, and `project()` copies already-borrowed `&[CachedRun]` data.
- **Syntax/authoring:** `whole_prefix` is readable, but replacing a 7-line Rust branch (`whole-rust.patch`) with three files, fixed `k0..k3` unrolling, and a 16-row marshaling adapter adds ceremony without improving author control.
- **Verification limits:** Lean checks `enclosed` and 944/944 portable safety sites, but `assembly_verified` is false, and neither `project()`, the padding convention, the `whole_until` loop, nor generated native code is proved to refine the baseline.

**Cheaper way to beat Rust:** Eliminate per-call marshaling. Store prepared run metadata in compact, K-readable SoA slabs at `prepare` time so K scans runs zero-copy in place, moving the whole `check_simple_ltr` selection loop into K while preserving `no_alloc`/`no_trap` and Lean invariants.

**What would change the decision:** (1) Zero-copy K access removing the 448-byte copy/zeroing; (2) statistically clear wins over `matched` Rust—not just `initial` K—on `choice_captures` and full `captures`; (3) verified refinement covering the adapter/boundary or eliminating the adapter altogether.
