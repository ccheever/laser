# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/equivcode46.txt, SHA-256 3bd45b6c078567b6953d693a90e6f788dd7e876c64729c6a62e8044c3942820b

**Always-true conclusions:** None slip through `Equivalent`: `agree` maps `none` to `False`, `decode_closed` is kernel-checked, and `w : Nat → Word` is universally quantified.

**Decoder masks & typed K extraction:**
- Masks in `vectorStep`/`step` cover all 32 bits (including `umov` bit 16 and `mul` `Ra=XZR`), but `Program` omits `reads_nzcv`.
- `portable.rs` skips `u64` checks on `f.params` when `bytes == 0` (unused non-`u64` params bind `arg`) and accepts out-of-order, repeated, or unaligned `SliceReadLe` offsets that Lean's `portable` rejects (`i == used`).
- *Fix:* Validate `f.locals[id].ty == WORD` on params, enforce `i % 8 == 0` in `portable.rs`, relax Lean `portable` to `i % 8 == 0 && i + 8 ≤ p.bytes` (tracking a read bitmask like `loads`), and check `readsFlags`.

**Proof type & axioms:**
- `check_axioms` rejects valid zero-axiom proofs (`rfl`, `decide +kernel`), where Lean prints `does not depend on any axioms` rather than `depends on axioms: [...]`.
- *Fix:* Accept that line as `[]`.

**Offline workflow & unsupported cases:**
- `driver.py` runs bare `lean` instead of `lake env lean` (toolchain/path drift), and its fixed `simp` script is brittle on general arithmetic/`csel` proofs.
- `MachineLeaf` admits `rev`, `rbit`, `clz`, `cnt`, and `addv`, which `MachineResult.lean` silently drops to `none`.
- *Fix:* Use `lake env lean`, expand `BitVec`/flag lemmas (still excluding `bv_decide`/`ofReduceBool`), and reject unsupported opcodes upfront.

**Linked word reporting:**
- `observe` hardcodes Mach-O `_laser_` prefixes (breaking Linux/ELF) and omits leading `\s*` in the `llvm-objdump` regex, failing on standard indented disassembly.
- *Fix:* Parameterize the platform symbol prefix and add leading `\s*` to the instruction-line regex.

**Rust comparisons & beating Rust:**
- Comparing against scalar or autovectorized Rust is unfair; shipping Rust (`core::str`, `memchr`, `simdutf`) uses explicit `std::arch::aarch64` NEON, unrolled loops, and overlapping tails.
- K can beat shipping Rust *with stronger guarantees* by adding `ldp q` (halving load instructions) and 128B unrolling to the verified subset, using `block inline` register contracts to eliminate LLVM codegen jitter, and pairing Lean block equivalence with K's loop-invariant bounds elimination.
