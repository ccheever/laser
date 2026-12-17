# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/regcode80.txt, SHA-256 60800ab0865d79a7c5fbd1e4b3860f3a37336cce8edabb2e06205fcac4e006f3

### Concrete Issues to Fix

1. **`always_inline` + `.globl _laser_site` (`registers.c`)**: Calling `physical()` with `observe=1` and `observe=0` from two sites—or LLVM cloning/jump-threading on `observe` at `-O2`—duplicates `_laser_site` and fails assembly. Make the asm wrapper `noinline` so both modes genuinely share one literal site.
2. **Unchecked `at()`/`groups()` in `direct::value` (`direct.rs`)**: `Address(i, Some(j))` and `Groups(i, j, d)` omit the cursor-bounds, `a <= b`, and divisibility checks in `bind_frame()`. If `bind_frame()` is skipped when `observe==0`, invalid inputs silently wrap. Validate unconditionally before pinning.
3. **`"memory"` clobber defeats dead-store elimination**: Because `frame` is file-scope `static` and the asm clobbers `"memory"`, Clang cannot eliminate `bind_frame()` stores to `frame.reg`. Gate `bind_frame()` with `if (observe)` on the timed path so `observe==0` does not still pay to build `frame`.
4. **`Width::W` return masking (`registers.c`)**: `physical()` returns unmasked 64-bit `k{out}` and compares all 64 bits to `watch.result`. An aliased `W` output without a 32-bit write leaks high poison bits. Mask `Width::W` results to `(uint32_t)` and compare only the low 32 bits.
5. **Hardening**: Reject duplicate or out-of-range bindings in `direct::site()` rather than silently dropping them; record `x18` (Darwin platform register) in `saved()`.

### Most Informative Tests

- **Single-site `observe=1`→`0` at `-O2`**: Confirm one `_laser_site`, zero `frame.reg` traffic when `observe=0`, and report caller stack spills.
- **`observe=0` invalid bounds**: Out-of-range `at()`, `a > b`, and `(b-a)%d != 0` in `groups()`.
- **Aliased `W` output** (poisoned high half) and **distinct output** cases.
- **Nearly-empty leaf**: Isolates pure handoff, clobber-spill, and skip-branch cost from solver work.
- **Fault injection**: Corrupt an unused binding, a callee-saved register (`d8`/`x19`/`fpcr`), and a `bl` target to verify `_laser_enter`, `_laser_leave`, and `linked_site()`.

### Challenging the Rust Comparison & Beating Rust

Comparing an FFI-wrapped call—paying per-call `laser_inner` loan/aliasing/entry checks, two `cbz x16` skips, and a 40-register + `"memory"` clobber wall—against inlined shipping Rust conflates harness overhead with solver speed. Shipping Rust discharges aliasing and alignment statically via `&[T]`/`&mut [T]` and only spills registers LLVM uses.

To beat safe Rust with the same guarantees, K should: (1) check loans, aliasing, and alignment statically in the caller; (2) emit exact clobbers from the verified leaf's actual register/memory footprint; (3) inline the verified leaf in release builds; and (4) exploit its static bounds/credit certificate to elide inner-loop bounds checks and use authored Arm64/NEON scheduling that safe Rust/LLVM cannot prove or auto-vectorize.
