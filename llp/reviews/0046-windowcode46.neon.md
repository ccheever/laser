# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/windowcode46.txt, SHA-256 d5c31fa6b0bcdd0b3e071b831c063fe192e1a88da2778ec9b53f91335e441f63

**Implementation Review (.017 / .018 & K Calls)**

Encodings for `load` (`0x3dc00000`), `orr.16b` (`0x4ea01c00`), and `umaxv` (`0x6e30a800`) are sound, and `umov w10` safely zero-extends before `lsr x10, #7`. Critical gaps remain:

- **Correctness & K-call flaws:** `windows.lsrk` drops `certify` (`bounds_eliminated`, `no_trap`) from `scan`. Each 64B iteration constructs `data.tail(i)`, re-checks `len < 64u`, and runs a `volatile` `"memory"`-clobbered block, inhibiting loop optimization. Unchunked `scan` also risks `u32` wrap on `i += 64` near `u32::MAX` (unlike Rust's 2 GiB chunking).
- **Validation & evidence gaps:** `direct.rs` only checks JSON/C text. Missing: Arm64 execution, linked-binary word checks against LLVM, 32B/48B prefixes, all 33 schedules, an order-sensitive payload (OR/`umaxv` hides offset swaps), short-input bounds/sentinel checks at every byte `0..64`, `umaxv` value and 0..255 lane tests, register aliasing, and differential-fault controls.

**Baseline & Comparison Challenge**

The shipping baseline already uses inline safe Rust SWAR for `<32B` (830/836 stored literals; only three are `>=64B`) and Lean-certified `v128` for `>=32B`. Long-buffer microbenchmarks misrepresent Ibex's literal histogram, while static literals miss dynamic JSON/string lengths. With per-iteration slicing, redundant guards, and memory clobbers, `windows.lsrk` will likely trail both shipping `v128` and optimized Rust.

**How K Can Beat Rust With Equal Guarantees**

Retain Lean-certified loop bounds to safely elide inner `len < 64` guards; pass `(ptr, offset)` rather than `data.tail(i)`; replace `"memory"` clobbers with alias-tested read-only operands; add paired `ldp q` loads; and inline K's short-string SWAR path without FFI status overhead.

**Benchmark & Evidence Plan**

Compare end-to-end: (1) shipping hybrid, (2) portable certified `v128` K, (3) independent Rust (safe SWAR + explicit `aarch64` NEON `vld1q`/`vorrq`/`vmaxvq`), and (4) generated K schedules (16/32/48/64B permutations). Measure short, long, early/last-byte failures, the 836-string table, and dynamic traces. Do not ratify.
