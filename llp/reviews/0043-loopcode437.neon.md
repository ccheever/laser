# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode437.txt, SHA-256 ebcbf1d01c4d91de0f72ac9c7a2490c2cb21a8a0df5a7fea0e82dee7aab3236f

**Blocker review (scoped Vx deltas)**
No concrete correctness or regression blockers appear in the provided diffs. `popcnt32`/`popcnt64` bounds `(0, 32)` and `(0, 64)` are sound, isolated from local/imported shadows, and guarded by the 32-bit `unsigned int` `_Static_assert`. `explain_k_returns` respects `k_end` and `Privilege::FirstClass`.

Two minor hardening gaps:
1. `resources::payload` filters `ScalarTy` with a denylist (`Unit | Bool | Usize(_)`). An explicit fixed-width numeric allowlist prevents future pointer-width or non-numeric variants from leaking into `size_align()` and `Debug`-formatted output.
2. `explain_k_returns` only matches `Ty::Slice { .. }`; if mutable slices use a separate `Ty` variant, they fall back to the generic view message instead of the slice recipe.

**Challenging the Rust comparisons**
- **Popcnt parity:** `portable_scalar.c.in` gates `__builtin_popcount(ll)` on `__clang__` plus `__aarch64__`/`__wasm__`/`__POPCNT__`. Baseline x86-64 (no `-mpopcnt`) or GCC builds silently use SWAR, skewing native comparisons against Rust `count_ones` unless target CPU flags match identically.
- **Payload parity:** Comparing logical `FixedArray` bytes to Rust `size_of` omits alignment, stack frames, and SROA/DCE differences.
- **Slice-return parity:** Comparing K's index-return plus `tail`/`take` idiom to Rust borrowed-slice returns conflates ABI cost with extra caller-side bounds checks.

**Speedups preserving guarantees**
- Use a single 64-bit SWAR sequence in `lk_scalar_popcnt64` fallback instead of two 32-bit calls, and allow `__GNUC__` under matching ISA guards.
- Add constant-mask bounds (`popcnt(x & C) <= popcnt(C)`) to discharge smaller table checks soundly.
- Propagate verified `(start, len)` postconditions so caller `tail`/`take` windows elide redundant bounds checks, matching Rust's zero-check borrowed slice returns.
