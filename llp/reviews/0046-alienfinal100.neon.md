# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienfinal100.txt, SHA-256 def3a3c004a0b68ec1bbfb5727433d65017df8dd44501f5aeeecd689b179c6e4

**Assessment of Dispositions (No Ratification)**

All eight dispositions remain justified as private-trial outcomes, with clear separation between current evidence and future needs:

- **001 (KEEP diagnostics only):** Justified. `diagnose` separates root, epoch, units, stride, lane, coverage, and frozen intent across 749/585/4200/5698 cases plus negative controls. *Future need:* verified IR-level fact propagation before any check discharge.
- **002 (KEEP test-only observer):** Justified. `bindings.rs` checks post-binding `Arc::ptr_eq` identity, ranges, independent formal names/units, and sticky-first-error counts. *Gap/future need:* hardcoded to two read-only fixtures (`<=2` visits); no evidence for mutable writebacks or untaken paths.
- **003 (KEEP closed placement check):** Justified. `placement.py` rejects producer-only mutation at fixed source and relies on `test-region` to catch semantic faults (`swapped`). *Gap:* shared LLVM lineage (`llvm-mc`/`clang`/`llvm-objdump`) limits toolchain independence; *future need:* independent assembler and ABI verification.
- **004 (DEFER calls):** Justified. `channels` (2 words) cannot amortize `>=5`-word call overhead with 7 live registers; the shared-branch alternative (`joined`) regresses `center` mode up to `1.50x` vs NEON at `n=257/1024`. *Blocking gap to reopen:* a heavy multi-site helper plus LR modeling in Pilot.
- **005 (WITHDRAW syntax) & 006 (DEFER element params):** Justified. Shared-length syntax saves zero tokens (1 line) once public guards remain; the 116-file/282-function inventory finds zero dual-width `Slice` pairs. *Gap:* purely syntactic scan; *future need:* two real dual-width clients.
- **007 (WITHDRAW automatic projection):** Justified. `--inline-record` (`copied`) removes `_laser_decode_inst` calls and full-record stack copies; reusing decoded rows (`ready-copied`, `1.13–1.15x`) remains faster. *Nuance:* `_copied_cache_use` still retains dead-operand format checks (`direct-copied`, `1.03–1.09x`).
- **008 (WITHDRAW checked worker):** Justified. Ordinary C (`carry`) and `always_inline` (`portable`) emit identical machine code to `exact` (1216B, 20 stack refs); only `noinline` (`plain`) pays the call boundary (`0.90–0.92x`).

**Challenging the Rust Comparisons**

Headline K wins over **shipping** Rust reflect algorithmic and allocation differences rather than codegen superiority:
- **Decoder (`shipping-copied`, `0.21–0.22x`):** Shipping Rust calls `decode_all` (210–276 allocations, 61 KB peak), while K streams with zero allocations. Against streaming `direct_rust`, `copied` K loses by `3–9%` and `direct` K ties (`0.99–1.00x`).
- **Liveness (`live_kportable`, `0.79–0.81x`):** Shipping Rust uses a non-compact layout with extra allocations. Against matched safe Rust (`rows_portable` `1.18–1.20x`, `live_direct` `1.04x`) and tuned compact Rust (`live_tuned` `1.08–1.09x`), K is consistently slower.
- **Stereo:** K beats scalar `safe` Rust (`0.22–0.56x`) via hand-written Arm64 NEON, but ties Rust `neon` (`0.996–1.000x`) for `n>=257`, with no shipping baseline.

Shared-host noise also causes large absolute-time swings across link orders (e.g., `rows_unchanged mini`: 23.4 vs 31.0 µs), making paired ratios essential.

**How K Could Beat Rust With the Same Guarantees**

1. **Row-typed/aligned slice views (`Slice[[u64; 4]]`):** Safe Rust indexes 4-word rows directly; K's flat `tail(b)` yields unaligned `ldr`/`ldur q3 [x8,#8]`/`ldr` loads in `_portable_solve` and extra bounds checks. Row views enable aligned `ldp q0, q1` loads.
2. **Verified bounds-check discharge:** Safe Rust retains inner-loop bounds checks after `valid()`. Formally proving graph-index invariants in Lean/IR (never unverified hints) would let K soundly eliminate checks Rust cannot, reversing the `19%` `rows_portable` deficit.
3. **Remove C-backend artifacts:** Suppressing redundant C stack-canary checks (present on `seen[256]` in `_copied_cache_use`) when K proves memory safety, and statically proving table invariants to fold dead format checks, lets K beat streaming Rust with equal soundness.
