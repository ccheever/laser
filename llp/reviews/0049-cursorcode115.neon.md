# LLP 0049.007, Independent cursors — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/cursorcode115.txt, SHA-256 8a568344330afc718234bfb56856485e3d8a58381c85603b6ec0fa9cb706f7a8

**Verdict (Diff A):** No blocking correctness or semantics errors found in this diff. Ready to land once the caller theorem and concrete tests below pass.

**Diff Review**
- **Cast (`values.rs`, `ValueModel.lean`):** `PureExpr::Cast` guards `inner.ty() == U32`, `to: U64`, `sign_ext_bits: 0`, quoting to `K.widen` (`setWidth 32`→`64`). Correct unsigned widening.
- **Overflow (`values.rs`, `ValueModel.lean`):** `U32` `BinOp::Add` is accepted only as a top-level `Let`/`Assign` RHS; nested checked sums fail in `expr()`. `K.add32` checks `(a s).toNat + (b s).toNat < 2^32`, preserving traps even when prior passes elide checks.
- **Decoding & transfer (`ValueModel.lean`, `BlockTransfer.lean`):** `w &&& 0xffc00000 == 0x91000000` with `d,a < 16` decodes only unshifted 64-bit `ADD Xd, Xn, #imm12`, excluding SP/high regs, `ADDS`, 32-bit `ADD`, `LSL #12`, and `ADDG`/`SUBG`. `step`, `reads`, `dead` match.
- **Proof (`Compact`):** `direct`, `helper`, `copies` share `corresponds` and `K.countedFrom`; `nonzeroTest` bridges `>`/`!=`; `wrongCount` refutes `#2`.

**Concrete Tests Before Landing**
1. `values.rs`: reject nested `u32` `+` (`as_u64(w+1)`, `data[w+1]`, `(w+1) != 0`), `u64` checked `+`, and `sign_ext_bits != 0` or narrowing casts.
2. Lean `decodeAt`: accept `imm12 = 0, 4095`; reject `sh = 10/11` (`0x91800400`, `0x91c00400`).
3. Lean `K.add32`: `(2^32-2)+1 = .more`, `(2^32-1)+1 = .trap`.
4. Instantiate `Compact.verified` on actual `query region --value-input` output plus the `run_compact` caller theorem.

**Optional / Separate Work**
- Mask `K.add32` inputs with `setWidth 32` (matching `K.widen`) against future dirty-upper-bit `u32` sources.
- Verify `PureExpr::Cast { .. }` hides no semantic flags.

**Challenging Rust & Faster Checked K Control**
- `rust_compact` is a weak safe-Rust baseline: `get_mut(written)` + `return u64::MAX` forces a live bounds check and alters semantics, whereas panicking `data[written] = x` lets LLVM cold-path it; add a `u32`-indexed Rust control, and note shipping `Vec::retain` skips self-stores (forbidden here).
- **Faster checked K control (same guarantees, self-stores kept):**
  1. Drop hot-loop `add x.count, x.count, #1`; compute `(dst - base) >> 3` at `done` (saves 1 insn/dependency per survivor).
  2. Pair loads (`ldp`) with `orr`+`cbz` zero-pair skip to halve branches on 1/8-sparse data while preserving exact self-stores and Lean-verified bounds.
