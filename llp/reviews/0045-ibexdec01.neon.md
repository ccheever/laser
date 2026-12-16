# LLP 0045, Ibex3 in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ibexdec01.txt, SHA-256 ef9e354f3b08e631b1147d90bb718e662c55bf7b7711ac6f57f86960324ea8fa

**Independent Review — LLP 0045 (Ibex3 K Decoder)**

**1. Performance & Rust Baselines (P0)**
- **Challenge baselines:** Shipping Rust `decode_all` uses `Vec::new()` (reallocating), and `disassemble_module` builds `DecodedOp` then discards it to re-read raw bytes via `OPCODE_SPECS`. Make reusable-buffer Rust (`Vec::clear`/`&mut [DecodedInst]`) and a non-redundant Rust disassembler co-primary baselines; otherwise K beats avoidable Rust overhead.
- **Adapter tax:** K returns a 40-byte `Instruction` by value, then Rust converts it to `DecodedInst`, doubling memory traffic and dispatch.
- **How K beats tuned Rust (same guarantees):**
  1. Replace the hex `if/else` cascade with a 256-entry `const` descriptor table (width, canonical op, format tag): one lookup + ~10-arm format switch beats a 148-arm `match` on I-cache and branch prediction.
  2. Pack `Instruction` (`pc`/`target` as `u32`, since slices ≤ `u32::MAX`) and port the disassembler/verifier to K to eliminate FFI conversion.
  3. Prove `n <= code.len - start` once to elide inner `bytes[..]` bounds checks.

**2. Correctness & Maintainability (P0)**
- Magic hex lists (`w==0x0a or ...`) and ASCII `WIDTHS` (`-48`) duplicate `OPCODE_SPECS` without exhaustiveness checks; ISA drift will silently misdecode. Generate K tables from `OPCODE_SPECS` and test all 256 wire bytes plus truncation boundaries against Rust.

**3. Language & Authoring (P1)**
- ASCII `WIDTHS` and `if`-chains show a concrete language case only if K lacks typed `const` arrays and exhaustive `match` on enums/byte ranges. Prioritize those general features over decoder-specific syntax.

**4. Ownership & Verification (P1)**
- `decode_all` mutates `edit rows` before failing, relying on an unenforced Rust-adapter rule to hide partial writes. Encode committed-prefix ownership in the return/slice type.
- Replace the dummy `for i in 0..<code.len` fuel loop with a `width >= 1` termination proof.
