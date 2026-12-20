# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exchange249.txt, SHA-256 87c0d2c3a67a78336813a13b4481389be92a8cee5191f0c1c27c4edf1539d5ec

### Blockers
1. **Unconnected evidence:** `Use`/`Prefix` (list model), `Return` (local Arm64 dataflow), and `portable.json` (CheckIr bounds) share no formal link. Neither leaf semantics nor parser consumption past the first operand is proved.
2. **Fixture publication blockers:** `delegate` is missing from `cases.json` (the 4.7M-input oracle), the tuned Rust binary lacks a reference digest, and duplicate noise (`repeat` vs `shipping`) reaches 12–18%, masking real effects. Publishable only as a disclosed baseline/negative control, not a qualification fixture.
3. **`Return.lean` soundness gaps:** The `752`-byte `x29`–`SP` distance is hardcoded in `cuts.py` without checking the prologue. `Return` ignores the `CBNZ` failure continuation, assumes no stack wrap or aliasing from unmodeled instructions, and only checks one operand use without proving what it means.

### Semantics, Cost, and Rust Controls
- **Cost/progress (`Use`/`Prefix`):** Charging `1 + work + reads + rate * output` cleanly rules out zero-progress retries, and `Prefix` proves `3p + 18` for widths 1–16. However, it models neither hardware cycles nor mid-stream provider handoff (like O5’s suffix delegation).
- **Mismatched Rust controls:** Shipping Rust inlines and vectorizes; K pays an FFI `bl`, a stack out-parameter (`out32`), and a status `assert_eq!`. Matching K only to scalar FFI Rust (`matched`) proves parity on a losing strategy (3.3–3.9× slower on `plain4096`).
- **How K can beat Rust with the same guarantees:** (1) Drop the `out32` stack-spill ABI for register returns or cross-language LTO/inlining; (2) pair K’s `bounds_eliminated`/`no_trap` proofs with verified 16-byte SIMD/SWAR (which `Prefix.lean` already models), eliminating safe Rust’s bounds checks without `unsafe`.

### More General Solution & Concrete Tests
- Replace `Return.lean`’s ad-hoc window matcher with a CFG-level post-call obligation over decoded Arm64 blocks (checking prologue frame distance and both `CBNZ` exits).
- **Tests:** Add `delegate` to `cases.json`; add a negative `Return` test where the prologue changes `x29 - SP` or the failure branch rejoins the success path; add an inlined/register-return SIMD Rust control.

### Allocation
Charlie’s 60/25/15 split is appropriate given O’s progress, provided K’s 60% machine work shifts immediately from scalar leaves to verified SIMD and ABI/inlining, and the 25% transfer budget stays a small proof library—not a common IR—until independent authors clear a second domain.
