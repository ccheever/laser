# LLP 0038, Styled paragraph edits — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the first implementation, research draft and measurements. Each reviewer received the same packet.
**Input:** Laser-StyleBook.pik5lQ/panel/stylebook.txt, SHA-256 da2a62df24dc14e0c5d2d6dd5db4296344562cc8e572b06fb2856383aec85e63

**Recommendation: Revise** (experimental code only; do not adopt or ratify). Indexed storage accelerates repeated edits, but K trails matched Rust by 10–34% on edits and regresses construction and windowing.

**Research & Comparisons:** The research is candid on slowdowns and rejected postconditions, yet overstates shipping gains. `protocol.md` notes `ship` bundles other K modules, confounding -16.7% on `layout_big_rich` (`base` isolates -9.0%). The -44% to -60% `change_*` win over `base`/`ship` comes from Rust flat storage and `spare` reuse, not K, as `indexed.rs` beats K. Conversely, `rust` is asymmetric: `indexed.rs` inlines with `chunks_exact(4)`, while K pays `@export_abi` calls and redundant bounds checks. `forced` results from `protocol.md` are missing.

**Ergonomics & Syntax:** `styles.lsrk` is nearly 2× longer than `indexed.rs`, cluttered with wrapping operators (`+%`, `*%`), raw bitmasks, duplicated two-pass classification, and manual bounds guards (`p>=pieces.len or pieces.len-p<4`) written solely to appease the prover.

**Correctness, Memory & Stale State:** Rust's borrow checker (`Staged<'a>`) prevents reading logically dead `spare` data after failed edits, and `markers` never grows post-construction, though deleted marker payloads and `spare` capacity (+49 KB at 1,024 runs) persist until paragraph drop. `build_rich` doubles allocation calls (4,080 vs 1,920) by omitting `with_capacity`. `style_window` omits `style_edit`'s `kind==0 and marker!=0` check, and Rust indexes `markers` assuming K preserves marker tokens unchecked.

**Verification:** Only tier-1 portable Lean4 `no_alloc`/`no_trap` (55/55 sites) is proved (`assembly_verified: false`). Rejected postconditions leave semantic equivalence and token preservation unverified outside 330 Rust tests.

**Retest & Improvements:** Retest `layout_*` isolated from other K modules, include `forced`, and benchmark high window-to-edit ratios. To beat Rust safely: add a single-pass fast path for monotone pieces, bypass the 32-row copy on full windows, pre-size `new()`, and add cross-ABI LTO plus verifier-backed 4-word stride views.

**Language Changes:** No public syntax change is justified yet; prioritize verifier stride-bounds reasoning and backend inlining first.
