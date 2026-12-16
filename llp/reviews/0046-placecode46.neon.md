# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/placecode46.txt, SHA-256 7f26028e09c64102cb1e0a972307359126051063ed148f2feeed1b71da305572

**Substantive Issues & Remedies**

1. **Invalid Rust Comparisons**: Under `--placement`, `flat.rs` uses `#[inline(always)]` with fat LTO, eliminating call overhead, while K pays an FFI call per function. `flat.rs` also scans a 512-byte `u8` table with LLVM-elided checks, whereas K runs `--force-all-checks` on a `u16` table; neither is shipping `ibex_bc` (which lacks a PC-column API).
   *Remedy*: Process whole modules per K FFI call (or match boundaries with `#[inline(never)]`), align table width and check policy, and report shipping `ibex_bc` separately.

2. **Clobbers, Aliasing & Scheduling**: Moving unwritten inputs (including existing unannotated blocks) to `"r"` while keeping `"+&r"`/`"=&r"` for written/result registers preserves ABI and view provenance (`view` keeps `integer` false until overwritten). However, `"memory"` on read-only views imposes a full read-write barrier when inlined into loops writing `dst[i]`, and pinning `x9`/`x10` in `__asm__ volatile` for a 1-instruction `ubfx` restricts Clang allocation/scheduling.
   *Remedy*: Replace `"memory"` with a read-only memory input (`"m"(*(const uint8_t (*)[16])ptr)`) after alias testing; restrict inline physical blocks to multi-instruction idioms Clang misses.

3. **Parser Panic & Brittle Verification**: `MachineLeaf::parse` indexes `inputs[0]` under `view` without guarding empty `inputs`. `placement.py` skips `check_walk` on `_replay_` and hardcodes exact instruction offsets.
   *Remedy*: Use `inputs.first().copied()`, inspect `_replay_`, and check CFG/dataflow edges.

4. **Beating Rust with Equal Guarantees**: Discharge bounds/fuel checks statically in K (`--lean`), batch module walks inside K to amortize FFI, adopt the `u8` table, and apply verified SIMD/multi-byte blocks where safe Rust retains checks or aliasing barriers.
