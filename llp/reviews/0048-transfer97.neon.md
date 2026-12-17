# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer97.txt, SHA-256 a663991c85c056f70d528476878d3445774f35930b9917169310bc31742f88c7

**Outcomes:**
Typed vector operations unlocked `pairwise` `box_row` (0.50x safe Rust, 0.73–0.75x `libyuv` at n=960/961; ~1.00x NEON), while `split` lagged (2.0x NEON). On the independent stereo task, K beat safe Rust (0.72–0.75x) but lost to Rust NEON by 12% (`side`) and 25% (`center`). Neither workload met the `high <= 1.0` parity bar across all widths and orders (`pairwise` loses 2.0x to `libyuv` at n=16 and `checked_neon` upper CI exceeds 1.00).

**Limits, Blockers & Rust Comparison:**
The Rust comparisons are asymmetric: K decisively beats *safe* Rust, but loses to *unsafe* Rust NEON (`vld2q_s16` raw pointer casts) because K lacks widening multiply (`smull`/`vmull`), forcing longer chained `saddw` schedules. Hot buffers, uncharged trial admission time, no shipping application, Rust-hosted wrappers, and an unverified host-ABI boundary remain key blockers.

**How K Can Beat Rust With Equal Guarantees:**
Unlike unsafe NEON, K machine-checks memory footprints and encodings. Adding typed widening multiply/MAC, replacing Rust wrappers with inlined K-native shape checks (eliminating entry overhead at n=16), and propagating caller disjointness proofs would enable unrolled, scheduled vector loops that match or beat unsafe Rust intrinsics while preserving full memory safety.

**Recommendation & Next Priority:**
**Revise** (no ratification). Retain the Lean-decoded typed-vector foundation, but **prioritize widening multiply/MAC operations** to close the 12–25% stereo deficit, followed by native K wrapper elimination and host-ABI verification.
