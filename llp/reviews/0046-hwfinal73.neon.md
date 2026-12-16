# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/hwfinal73.txt, SHA-256 d324f2b2a4ce667bea633a07cd34095bfe7cbaafe8d947db840e595435c4b74f

**Verdict: No concrete blocking correctness defects found** in the supplied revision, including the newly supported signed fixed pair (`-64..63` scaled) and unsigned scaled single (`0..4095` scaled) displacements.

**Verification of new displacements and guards:**
- **Encoding & overlap:** Pair (`W/X/Q`: `0x28/0xa8/0xac`, `mode<<23`, `imm7<<15`, `Rt2<<10`) and single (`B/W/X`: `0x38/0xb8/0xf8`, `0x01000000` scaled `imm12<<10`, `0xc00/0x400` signed `imm9<<12`) encodings match AArch64 ISA. `delta % unit != 0` prevents Rust's truncating division from accepting misaligned negative offsets. Overlap checks reject writeback-base collisions and duplicate load destinations while permitting `stp` with identical sources.
- **Bounds & parity:** Across `Offset`, `Pre`, and `Post` with signed or unsigned deltas, `emit`, `words`, and the interpreter enforce the same invariant: `lo <= base <= hi`, `base - lo >= max(0, -delta)`, and `hi - base >= max(size + offset, wb, 0)`. Maximum positive extent (`32760 + 8 = 32768`) fits `u16` via `mov x20, #n; cmp x22, x20`; maximum negative reach (`1024`) fits `cmp` immediate (`<= 4095`). NZCV is preserved around guards, `origins` rejects mixed/uninitialized or non-`edit` store bases, and `linked()` verifies every emitted word before execution.

**Residual assumptions (non-defects, outside packet):**
- Parser callers must not combine `b.is_some()` with `op.ends_with('b')` (which would compute `bytes = 1` for a `W` pair) and must normalize whitespace and `Add`/`AddImm` shift/immediate ranges.
- `tbz`/`tbnz` 14-bit displacement can reject large expanded graphs (fail-closed capacity limit).
- On `Lrange`, the faulting step's trace entry is written before branching; harmless because `main` aborts on nonzero status.

**Challenging the Rust comparison & faster K route:**
Leaving the paired Rust benchmark unchanged with no speed claim is necessary: per-instruction allowance, trace, NZCV save/restore, and bounds instrumentation makes native timing against Rust meaningless, while comparing hand-written assembly against Rust does not measure K's compiler. A faster K route preserving guarantees is to retain the independent `words()` verifier and K/graph equivalence gate, but hoist bounds and fuel checks to loop/region entry using `origins`, slice extents, and `groups` monotonicity—emitting uninstrumented AArch64 inside verified loops instead of per-instruction guards and tracing.
