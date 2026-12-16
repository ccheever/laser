# LLP 0045, Ibex3 in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ibexdec01.txt, SHA-256 ef9e354f3b08e631b1147d90bb718e662c55bf7b7711ac6f57f86960324ea8fa

**Independent review of LLP 0045 — packet only, nothing run, not a ratification**

Hand-checked: `WIDTHS` has 164 entries with 148 nonzero; `CANON` has 47, matching 0x70..0x9e; every Rust arm in the excerpt agrees with K's operand placement. Unverified: arms outside the excerpt (notably 0x31's canonical op), `spec.rs`, `opcode.rs`.

**Issues, in priority order**

1. **Spec drift.** Widths, canon map and operand shapes are hand-transcribed strings and `w==` lists. Branch layout relies on numeric coincidence (`op<=0x93`), and the last `else` assumes a 4-byte displacement. Generate one table from `OPCODE_SPECS`. Gate on an exhaustive differential test (every wire byte × truncation length × operand bytes) with poisoned scratch rows.
2. **Neither baseline is fair.** Shipping Rust uses `Vec::new()`, dispatches three times (`from_u8`, `byte_len`, `match`), and builds a `DecodedOp` the disassembler appears not to read, so that benchmark mostly times `write!`. K plus conversion repeats the 148-arm match, so its ≤1 gate is likely unreachable by construction. Add Rust rewritten with K's flat rows and tables, and consumers that read flat rows. Add opcode histograms, branch misses, and synthetic uniform and malformed corpora.
3. **Boundary cost.** `decode_inst` returns 40 bytes by value across an uninlinable ABI. Make the batch the boundary and time K-native callers separately.

**Beating Rust with the same guarantees**

- One 256-entry descriptor table (width, canon, shape): total `u8` indexing, no range checks.
- Shape-driven extraction from one checked 8-byte load, replacing the if-chains.
- 24-byte rows written in place: `u32` pc, `i32` displacement (adapter rebuilds the wrapping target), `u16` c/d/e, no `status`.
- A width-only walker for disassembly, validation and exact sizing.

**Language change**

One port is not a case. Record candidates for the next module to confirm:

- named byte enums instead of magic hex;
- set-membership `match` lowered to bitmasks;
- `while` with a decreasing fuel measure (the unused `i`);
- ABI sum types replacing the adapter.
