# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/validated82.txt, SHA-256 e0e33101ef725459a9cf372bb9afba0243a8307e8748d0e607a7482311307349

**Direction, Cost, and Correctness**
0046.040.002.000 is narrow for its cost. Adding `validated` syntax and a post-elaboration CFG pass—restricted to exact immutable parameter slots, no projections, no loops, and no guard erasure—only avoids *duplicate* validation across sibling private helpers. In `ibex3`, `valid` already runs once in `solve`; removing geometry validation entirely saves only 3.3–3.5% integrated (`Live`), and this trial still pays the first scan. An opaque validated loan/view (0046.040.002) is a stronger direction: it reuses ownership rules, survives locals and loops without a CFG pass, and bridges to construction-time validation.

**Critical Alternate Paths**
Before implementation, close four bypasses visible in this codebase:
1. **`emit_fn_sig` linkage:** When `!self.opts.static_internal && self.module.pointer_width.is_none()`, private functions emit external linkage (`""`), and Wasm export-all exposes them. Force internal linkage unconditionally.
2. **`elaborate_joined_k`:** Appended Beam code shares `IrModule` past `k_end`, bypassing K-only checks (`laws::check_grouped`) and calling obligated K helpers unchecked.
3. **Direct entry:** `PilotState::eval_fn` and `Region::compare_inner` can invoke private helpers by name, bypassing the K caller.
4. **Validator impurity:** Without requiring pure, deterministic validators, "returned true" is unsound.

**Challenging Rust Comparisons & How K Can Beat Rust**
Safe Rust already enforces this protocol at zero cost via a private newtype (`ValidGraph<'a>`). K trails matched Rust by 1.5–2.0%, admission-priced Rust by 1.1–1.3%, and specialized Rust by 2.4–3.4%, beating only scheduled Rust (3.3–4.2%) and rebuild (27%). Protocol parity won't beat Rust while Rust's optimizer elides inner-loop checks. To beat safe Rust with equal guarantees, K must verify validator postconditions once to *erase* inner-loop bounds, alignment, and fuel checks, and fuse construction with validated metadata (active lanes, maximal counted runs) where safe Rust needs unverified `unsafe`.

**Usefulness Without a General Optimizer**
Expose a validated immutable view carrying a small, fixed set of verifier-checked facts (alignment, stride, 4-word footprint). Ordinary K elides guards locally from those facts; handwritten regions accept the same view as an input contract, checked via `Region::caller_sample` instead of standalone entry.
