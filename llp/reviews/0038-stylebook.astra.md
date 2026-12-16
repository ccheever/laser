# LLP 0038, Styled paragraph edits — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the first implementation, research draft and measurements. Each reviewer received the same packet.
**Input:** Laser-StyleBook.pik5lQ/panel/stylebook.txt, SHA-256 da2a62df24dc14e0c5d2d6dd5db4296344562cc8e572b06fb2856383aec85e63

**Revise and retain as experimental code only.** The research establishes a useful storage optimization. K’s performance remains insufficient for adoption.

**Comparisons.** At 96 rich runs, K beats shipping Rust by 55.08% on metadata changes but loses to indexed Rust by 31.63%, rising to 34.17% at 1,024 runs. The matched control deserves priority. Both benefit from payload indexing and spare reuse. Rust’s inlining advantage is legitimate, though a separate out-of-line control would isolate ABI costs. Shipping layout also includes unrelated module differences. All matched layout comparisons remain unresolved. Construction and window regressions matter.

**Most important retest.** Investigate why 1,024-run rich layout takes 71 μs versus 254 μs at 96 runs. The midpoint changes script and potentially reflow distance. Hold pivot script, surrounding content and edit geometry constant across sizes. Record reshaped runs and revisited lines per edit. Repeat paired measurements across independent builds, including varied edit positions and cold starts.

**Correctness and memory.** Exclusive staging and commit-by-swap protect live pieces against dropped edits. Test repeated shaping failures followed by shorter successful edits with poisoned spare contents, deleted atomic markers and forced wide fallback. Verify payload identity and epoch consistency. The immutable dictionary retains deleted payloads until paragraph destruction. Measure deletion-heavy lifetimes alongside the 49,216 additional warm heap bytes versus base at 1,024 runs. Include stack costs.

**Verification and ergonomics.** Differential coverage is encouraging. The 55 portable checks establish neither semantic equivalence nor native correctness. Result postconditions are empty. Guarded offsets help certification, but raw word indices, wrapping arithmetic and duplicated classification invite maintenance errors.

**Improvements.** Share a typed classifier, specialize full projections to bypass page copying while preserving empty-text filtering, and profile generated code for redundant checks and missed inlining. Retain bounds checks, rollback and overlap handling. Benchmark equivalent Rust improvements too.

No public language change is justified. Investigate result-field contracts and checked fixed-width row iteration in a research sub-RFC, with measurable authoring and code-generation evidence.
