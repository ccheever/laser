# LLP 0038, Resuming after an edit (first version) — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first version of the experiment. Review predates the corresponding two-layout measurements. The research records the follow-up.
**Input:** Laser-ScanAgain.QM2Iya/panel/textgaps.txt, SHA-256 ec02d1a5c4160cadeecce9ceff2aad97a88bbf8d2c4777cda198eeb2b7b1d843

**Recommendation: Revise** (do not adopt; revise the architecture before full benchmarking).

**Correctness & Ownership:** Boundary handling in `normal_gap` is sound: because `normal_stable` checks `text[end-1]` against `text[end]`, backing off by one byte on a trailing space leaves a visible ASCII anchor on both sides and preserves UTF-8 boundaries. Ownership is clean—the caller retains the `Vec` and no pointers escape. However, the single-`Vec` path pays a hidden ownership tax: `bytes.resize(..., 0)` zero-fills every piece before `normal_write`, and `String::from_utf8` re-validates already-valid flanks and gaps. Even as a pilot, the data undercuts dismissing `stack.rs`: `stack` beats `Vec` by ~15–30% on long-gap inputs (`late`, `spread`, `bookends`, `transparent`) by avoiding full-buffer re-validation.

**Performance vs. Optimized Rust:** Gap resumption fixes the `spread` regression against prior K, but in pilot runs K still loses decisively to `resume` on `edges` (+963%), `late_multi` (+912%), `alternating` (+214%), and `clusters` (+203%), and trails algorithm-matched `equiv` (+5–76% on most rows). Two causes dominate: (1) non-ASCII edges defeat `normal_window`, forcing scalar `normal_clean` to rescan kilobytes before `normal_gap` scans them again; (2) FFI hops, `decode` overhead in `normal_special`, and redundant loop checks in `gap.s` (`w10`, `x12`, and `x14` are all checked per 16-byte step). K’s apparent win over `resume` on `transparent` (-92%) is an artifact of `resume.rs` rejecting blocks ending in space (`pair[15] != 32`), not a structural K advantage.

**Syntax & Proof Reach:** Defensive guards needed for Lean cutpoints (`end>=text.len or text.len-end<17`, `start<=end`) clutter `normal_gap` and survive into `gap.s`. `NormalWindow.lean` cleanly proves `resume` for abstract `Plan`s, but does not link `normal_gap`, `normal_clean`, `normal_write`, or UTF-8 preservation to the model—leaving silent semantic corruption unproved.

**Direction & Beating Rust:** K cannot beat optimized Rust with a multi-pass FFI pipeline. To beat Rust without losing guarantees, fuse scanning and writing into a single SIMD-resuming K pass (including SIMD in `normal_clean`), match bidi/ZWSP bytes directly, eliminate Lean-discharged loop guards in codegen, and enable cross-boundary inlining. **No language RFC is justified yet**—the primary deficits are algorithmic and codegen-level. Only after matching `resume` single-pass should a narrow RFC for write-only or UTF-8-preserving output slices be considered to eliminate zero-fill and `from_utf8`.
