# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/extentcode85.txt, SHA-256 043be4c7514cb74d59bc8982b911233e8f724f754268d911791612751bad303f

**Soundness & Call Enforcement**
- `extent::prove` is sound: it is untrusted search emitting standard `FarkasCG` (`div: 1`) certificates self-checked by `ProofCert::verify` and verified by Lean. No TCB changes.
- `inline_records.rs` preserves call boundaries: `select_named` only enables C `always_inline` for private `no_gc` helpers with `slice.len >= u32` preconditions on immutable `In` slices. Call lowering still emits `LASER_TRAP_CONTRACT` before argument moves or callee writes, preserving forced-check mode and unproved callers.

**Coverage, Bugs & Costs**
- **Starvation bug (`extent.rs`)**: `triples` applies `.take(CANDIDATES)` (8) *before* checking `aliases[a]`/`aliases[b]` reachability. Functions with >8 earlier `tail` bindings silently drop later targets (`old`, `current`).
- **Coverage limits**: `PREMISES=256` and `MAX_PACK=32` still miss deep premises and the exception-loop `end` slot. Only constant lower bounds (`x >= k`) are proved—not variable indices or indirect graph offsets (`a`, `b`, `h`).
- **Cost**: Bounded (≤8 Bellman-Ford runs × 8 rounds × ≤256 edges per miss), though `paths(src, &edges)` is recomputed for repeated `src`.

**Assumptions & Test Needs**
- Do not ratify. Add tests for: (1) >8 earlier 3-term premises before a provable tail; (2) >256 premises / `MAX_PACK` overflow; (3) negative-weight cycles in `extent::prove`; (4) mixed proved/unproved callers verifying trap-before-write parity with Pilot in normal and forced-check modes; (5) fallback rejection on non-`U32` literals, reversed inequalities, or `edit` slices.

**Challenging Rust & Beating It Safely**
- Comparing flat `Slice[u64]` K against matched flat Rust is weak. Shipping optimized Rust uses `&[[u64; 4]]` (`chunks_exact(4)`), autovectorizes 4-lane bitwise ops, and avoids 64-byte `Row` return-struct overhead—eliminating per-lane checks without `unsafe`.
- **How K can beat safe Rust with equal guarantees**:
  1. **Validated-invariant propagation**: Safe Rust cannot elide bounds checks on graph-loaded indices (`a`, `b`, `h`, `start..end`) without `unsafe`. Propagating `validated valid(...)` invariants into Lean proofs eliminates indirect checks *provably*, beating safe Rust.
  2. **Fixed 4-word rows (`Slice[[u64; 4]]`)**: Removes `.tail()` temporaries, relieves `MAX_PACK`, and unlocks 256-bit SIMD.
  3. **Fix `extent::prove`**: Filter `triples` by `aliases` reachability before capping candidates; cache `paths(src, &edges)`.
