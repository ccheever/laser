# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joincode65.txt, SHA-256 06c6187a13a0335de091c60836fa11167c16181132424b433a4565f94d86b0bf

### Assessment (No Ratification)
The Arm64 encodings (`ldp`/`cmn`/`b.eq`/`lsr`/`cmp`/`b.hs`/`add`/`ldp`), branch displacements, masks (`0xffffffff`, `0xffffffffffffffff`), register-bank isolation (`w9..w15`/`x9..x15`, caller-saved `v0..v7, v16..v31`), and Lean dual-path transfer proofs are internally consistent. Resolve the blockers below before landing.

### Prioritized Blockers
1. **P1 — Unchecked `len`/shift widths vs 32-bit `cmp wT, wCap`:** `render()` passes `(uint64_t)(len / 4u)` in `x{n+3}` without a `_Static_assert` on `len` width, `Reverse.lean` assumes `len < 2^32` as a hypothesis, and `indexed::prefix` omits type checks on `offset >> 2`, `target < (incoming.len >> 2)`, and `target << 2` (unlike `portable::value`, which enforces `U64`).
   - *Counterexample:* If `Slice.len` is 64-bit with `incoming.len = 2^34`, `lo = 0, hi = 4, offset = 4, marker = 0`, portable K sees `target = 1 < 2^32` (takes branch), while `cmp w9, w7` truncates `w7` to `0` (`1 >= 0`, `b.hs` skips branch).
   - *Fix:* Enforce `ScalarTy::U32` in `indexed::prefix` and `_Static_assert(sizeof(l_X.len) == 4)` in `render()`.
2. **P2 — Unchecked FFI aliasing in `@export_abi try_rows`:** `exclusive_edits` is a caller obligation, unverified at the ABI boundary.
   - *Counterexample:* If an FFI caller aliases `incoming` with `defs` (`lo = 0, hi = 4`), portable K writes `incoming[0]` before reading `defs[1]`, whereas asm loads `defs[0..3]` (`ldp q4, q5, [x0, #-32]!`) before storing `incoming[0..3]`.
   - *Fix:* Guard pointer disjointness in `@export_abi` wrappers or restrict export.
3. **P3 — Missing `iv`/parameter overwrite guard in `indexed::prefix`:** Unlike `portable::step`, `inner` does not reject `S::Let`/`S::SliceLoad` targeting `iv` or `f.params` (defense-in-depth gap).

### Non-Blocking Notes
- `Laser.Reverse.Indexed.Call` omits `lens.length = d.descriptor + 1`, requiring a separate `hi ≤ len` hypothesis.
- `render()` assumes Clang AAPCS64 HVA register placement for `{sym}_state` without an ABI test; `indexed::encode` accepts `x0..x15` and `a == b` (rejected later by `decode`).
- `instrumented_fuel: false` leaves spans up to `2^32 - 4` unthrottled.

### Rust Comparisons & How K Can Beat Rust
Comparing hand-scheduled asm against shipping Rust risks measuring per-lane bounds checks and split-run spills rather than Rust's ceiling. A fair optimized safe Rust baseline must slice as `&[[u64; 4]]` (`chunks_exact(4)`) and use `incoming.get(target)` so LLVM eliminates all 4-word inner bounds checks and keeps `[u64; 4]` in NEON registers.

K can beat optimized safe Rust with identical safety guarantees by:
1. **Eliminating `cmp w9, w7; b.hs`** via a pass-level verified `ValidGraph` refinement (removing a per-row branch safe Rust cannot drop without `unsafe`).
2. **Hoisting `defs`/`uses` `ldp`s before `cmn`/`b.eq`** (already permitted by `pre`) to hide load latency on mispredicted branches under Lean equivalence.
3. **Adding a proved carry-reset path** to fuse general jumps and eliminate caller run-splitting overhead.
