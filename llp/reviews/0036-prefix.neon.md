# LLP 0036.003 initialized output — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.003.
**Input:** Laser-ASCII.WDtqRV/panel/prefix.txt, SHA-256 9712a20cbb6d3b6151bc8d37c742077038599525d30dab4d6a56266467665e6f

### Blockers Before Implementation
1. **Flagship target fails its own checker:** `boundaries` in `kernel.lsrk.in` violates three proposed rules: it forwards `offsets` to `ascii_offsets`; `ascii_offsets` batches `offsets[n+j]` followed by `n+=8` instead of adjacent store-plus-`n+=1` pairs; and `boundaries` finishes with `offsets[n]=...; return n+1` rather than returning the cursor. Complying forces manual inlining and de-optimizing the 8-wide loop.
2. **TCB expansion for Rust UB:** Trusting an unverified IR pattern-matcher to authorize `Vec::set_len` over uninitialized memory moves memory-safety UB into an ad-hoc emitter pass outside Lean.
3. **Wrapper & error edge cases:** `FUNCTION_append` must clamp `limit` to `min(limit, spare_capacity, u32::MAX)` and assert `ret <= limit` before `set_len`. Returning `0` conflates valid empty output with failure.

### Design, Ergonomics, and Safe Publication
Avoiding surface syntax is sensible for a trial, but CLI-gated structural induction (`--prefix-output`) has poor ergonomics: innocuous refactors (helper calls, unrolled writes) silently break eligibility. Safe publication is sound only if C never reads `offsets`, no `Break`/`Continue`/`Return` intervenes between store and increment, and traps never publish. Enforcing this via AST-like pattern matching on `IrStmt` is brittle compared to a type-level guarantee.

### Performance and the Rust Comparison
`cost.txt` shows pre-zeroing costs ~1.38 µs on ASCII and ~0.95 µs (~3%) on mixed text. That cannot close K’s +16–35% non-ASCII deficit, nor explain K’s +33–45% loss to *zeroing* fused Rust on ASCII—which stems from K’s byte-by-byte `high |= text[i]` pre-scan and loop checks. Against a fair non-zeroing Rust (`Vec::with_capacity` + `push`), `append K` will still trail.

### Simpler Alternative and How K Could Beat Rust
Defer the structural checker. Instead, add a minimal write-only `OutBuf[T]` primitive exposing only `push` and `remaining`. Contiguous initialization becomes true by construction—preserving Lean’s TCB, composing cleanly across helpers like `ascii_offsets`, and mapping directly to `Vec::spare_capacity_mut`.

To beat Rust without weakening guarantees, K must address the real gaps:
- Replace the scalar ASCII check with a 64-bit `read_u64_le` OR-reduction.
- Eliminate the 21 remaining runtime checks inside hot loops via Lean.
- Carry a verified UTF-8 slice invariant across FFI to avoid redundant decoding.
