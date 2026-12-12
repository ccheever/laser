# Laser v2 (Beam Syntax) Quickstart Card

This compact card summarizes Laser v2's Beam syntax, type/ownership rules, SIMD builtins, `std/` library, and CLI workflow (updated through Phase 19; the original Phase 3.5 blind-trial snapshot is archived in git history per `LLP 0017.001`).

---

## 1. CLI Commands (`laser`)

```bash
laser check <file.lsr|dir> [--std-dir <dir>] [--json]          # Fast Tier-0 + Tier-1 feedback (< 1 ms)
laser verify <file.lsr> [--std-dir <dir>] [--lean|--tier1-only] [--explain] [--json]  # Default-Lean fail-closed
laser test <file.lsr> [--std-dir <dir>] [--json]               # 3-arm parity (Native -O3 == ASan/UBSan == Pilot)
laser build <file.lsr|dir> [--std-dir <dir>] [--dev|--release] [--lean|--tier1-only] [--symbol-prefix <pfx>] [--emit-abi <dir>] [--emit-inline-header <file.h>] [--target=wasm32 ...]
laser fmt <file.lsr> [--check] [--stdout]                      # Self-verifying, comment- & hex-preserving CST fmt
laser query facts <file.lsr>:<line> | layout <file.lsr> <Type> | checks <file.lsr> <fn> [--std-dir <dir>] [--json]
laser spec-lock <file.lsr> [--std-dir <dir>] [--json]          # Public spec-header hash (above `{`)
laser audit <file.lsr> [--std-dir <dir>] [--lean|--tier1-only] [--json]  # Default-Lean TCB & vacuity audit
```

**Default-Lean policy:** `build`, `verify`, and `audit` require Lean 4 witness checking by default (including all imported dependency modules on multi-file programs; fail-closed if `laser-lean-check` is absent). Pass `--tier1-only` to opt out explicitly (stamped `UNVERIFIED --tier1-only` in generated banners).

**Test convention (`laser test`):** Every zero-argument `fn test_<name>() -> bool` (returns `true` to pass) or `fn test_<name>() -> u32` (returns `0` to pass) runs across all 3 arms (`-O3`, `ASan/UBSan` with all checks forced, and `Pilot`).

---

## 2. Syntax, Types, & Builtins

- **No semicolons** (newline-terminated statements). Comments use `// ...` (preserved verbatim by `laser fmt`).
- **Scalars & SIMD values:** `u8`, `u32`, `i32`, `u64`, `i64`, `usize`, `f64`, `bool`, `unit`, `v128` (16-byte portable SIMD), `v256` (32-byte portable / Two-TU AVX2 SIMD).
- **Casts & bit ops:** `as_u8(x)`, `as_u32(x)`, `as_i32(x)`, `as_u64(x)`, `as_i64(x)`, `ctz32(x)` (returns `0..=32`), `ctz64(x)` (returns `0..=64`), `shr_arith(x, sh)` (UB-free signed arithmetic right shift on `i32`/`i64`; `>>` is unsigned logical right shift only).
- **Checked vs. wrapping integer arithmetic:**
  - `+`, `-`, `*`, `/`, `%` are **checked** (trap on overflow/underflow/div-by-zero unless Tier-1 / Lean 4 proves them safe). Binary operands must match signedness (`LSR0105`).
  - `+%`, `-%`, `*%` are **explicit wrapping** (two's complement, never trap).
  - Bitwise: `&`, `|`, `^`, `<<`, `>>`, `~x`.
- **Strict explicit parenthesization (`LSR0012`):** Do NOT mix different binary operator families without parentheses — e.g. write `(a +% b) & 0xFF`, `(x < n) && (y < m)`, `(a << 8) | b`.
- **`if` is a statement, NOT an expression (`LSR0013`):** Initialize a `var` before `if` and assign inside branches.
- **Reserved keywords (do NOT use as variable names):** `fn`, `pub`, `let`, `var`, `in`, `out`, `inout`, `move`, `project`, `record`, `slab`, `sum`, `const`, `use`, `if`, `else`, `for`, `while`, `match`, `return`, `fail`, `try`, `give`, `with`, `break`, `continue`, `true`, `false`, `facets`, `requires`, `ensures`, `invariant`, `decreases`, `certify`, `tailcall`.
- **Bindings:**
  - `let x: T = expr` (immutable; required for derived slice views).
  - `var x: T = expr` (mutable scalar, record, sum, `FixedArray`, `Arena`, or `Pool`). Mutable record fields can be updated in place (`var s: Session = ...; s.tokens = ...`).
  - Discard unused return values with `let _: T = call(...)`.
- **Literals:** `123`, `0xFF`, `0x8080_8080`, `true`, `false`, byte chars `b'\0'`, `b'\r'`, `b'\x1b'` (`u8`), byte-slice literals `b"hello\x00"` (`Slice[u8]`, readonly ROM).
- **Module-scope constants:** `const NAME: u32 = 16`, `const LUT: Slice[u8] = b"..."` (ROM byte table).
- **Portable SIMD builtins (`v128` & `v256`, zero Lean IR extensions):**
  - `v128_load_u(slice, off)`, `v128_splat_u8`, `v128_splat_u16_le`, `v128_or`, `v128_and`, `v128_cmpeq_u8`, `v128_cmpeq_u16_le`, `v128_le_u8`, `v128_zext_lo_u8_u16`, `v128_zext_hi_u8_u16`, `v128_all_ascii`, `v128_all_highbit`, `v128_first_msb_u8` (`0..=16`), `v128_movemask_msb` (`0..=65535`).
  - `v256_load_u(slice, off)`, `v256_splat_u8`, `v256_splat_u16_le`, `v256_or`, `v256_and`, `v256_cmpeq_u8`, `v256_cmpeq_u16_le`, `v256_le_u8`, `v256_zext_u8_u16(v128)`, `v256_all_ascii`, `v256_all_highbit`, `v256_first_msb_u8` (`0..=32`), `v256_movemask_msb`.

---

## 3. Records, Sums, Fixed Arrays, Containers, & `std/`

```beam
use std.fmt_bytes.{append_bytes, append_u32_dec, append_i32_dec, eq_slice_exact, eq_slice_ci}
use std.sha256.{sha256_digest, verify_hmac_sha256_hex}
use std.utf8.{validate_utf8_range}
```

**Committed `std/` signatures (all 100% Lean-certified):**
- `std.fmt_bytes`:
  - `to_lower_ascii(in b: u8) -> u8`
  - `append_bytes(inout dst: MutSlice[u8], in pos: u32, in src: Slice[u8]) -> u32` (returns new `pos`)
  - `append_u32_dec(inout dst: MutSlice[u8], in pos: u32, in val: u32) -> u32` (returns new `pos`)
  - `append_i32_dec(inout dst: MutSlice[u8], in pos: u32, in val: i32) -> u32` (returns new `pos`)
  - `eq_slice_exact(in buf: Slice[u8], in start: u32, in end: u32, in pat: Slice[u8]) -> bool`
  - `eq_slice_ci(in buf: Slice[u8], in start: u32, in end: u32, in pat: Slice[u8]) -> bool`
- `std.sha256`:
  - `sha256_compress(inout h: FixedArray[u32, 8], in block: FixedArray[u8, 64]) -> u32`
  - `sha256_digest(in msg: Slice[u8]) -> FixedArray[u8, 32]`
  - `verify_hmac_sha256_hex(in key: Slice[u8], in msg: Slice[u8], in sig_hex: Slice[u8]) -> u32` (`1` = valid, `0` = invalid)
- `std.utf8`:
  - `validate_utf8_range(in bytes: Slice[u8], in start: u32, in end: u32) -> bool` (total RFC 3629 validator using `v128` + `u64` SWAR)

```beam
pub record Session {
  tokens: u32
  last_ts: u32
  active: u32
}

pub sum ParseRes {
  Ok(val: u32)
  Err(code: u32)
}
```

- **Named fields & arguments:**
  - Record/sum construction: `Session(tokens: 10, last_ts: 0, active: 1)`, `ParseRes.Ok(val: 5)`.
  - Calls with **2+ arguments require explicit parameter labels** (`foo(a: 1, b: 2)`); `inout`/`out`/`move` arguments must repeat the mode keyword (`foo(inout x: x, out y: y)`). Single-argument `in` calls may omit the label (`foo(x)`).
- **`FixedArray[T, N]`** (zero-heap stack array of scalar `T`, `1 <= N <= 1048576`):
  - `var buf: FixedArray[u8, 64] = fixed_new()`
  - Methods: `buf.len`, `buf.at(i)`, `buf.set(i, v)`, `buf.read_u16_le(off)`, `buf.read_u32_le(off)`, `buf.as_slice() -> Slice[T]`, `buf.as_mut_slice() -> MutSlice[T]`.
- **`Slice[T]` / `MutSlice[T]`** (second-class lexical views; cannot be stored in records/sums or `var`):
  - Methods: `s.len`, `s.at(i)`, `s.set(i, v)` (on `MutSlice`), `s.read_u16_le(off)`, `s.read_u32_le(off)`, `s.eq_at(off, b"...")`.
  - **Lexical sub-slicing (`tail` / `take`):**
    - `if off <= s.len { let t: Slice[u8] = s.tail(off); if len <= t.len { let sub: Slice[u8] = t.take(len); ... } }`
    - Mutable equivalents: `ms.tail_mut(off)`, `ms.take_mut(len)`.
    - **Scope lock rule:** Deriving a named `let m: MutSlice[u8] = arr.as_mut_slice()` locks `arr` until the end of the enclosing lexical block (`if true { let m = arr.as_mut_slice(); ... }` releases the lock at `}`). Unnamed temporary views passed directly to a value-returning call (`validate(arr.as_slice())`) release their lock immediately upon return.
- **`Arena[T]`** (contiguous bump array of `Copy` scalar `T`, `Copy` record `T`, or `Handle[R]`):
  - `var ar: Arena[u32] = arena_new(4096)` (byte budget; `0` = unbounded).
  - `ar.len`, `let ok: bool = ar.push(v)`, `ar.get(i)`, `ar.set(i, v)`, `ar.clear()` (keeps capacity, sets `len = 0`), `let ok: bool = ar.fill(count, val)` (bulk fill). Auto-dropped at scope exit.
- **`Pool[R]` & `Handle[R]`** (generational slab; **`R` MUST be a `Copy` `record` type**):
  - `var pool: Pool[Session] = pool_new(64)` (capacity).
  - `let h: Handle[Session] = pool.insert(Session(...))` (returns invalid handle if full; check `pool.is_live(h)`).
  - `pool.len`, `pool.is_live(h) -> bool`, `pool.get(h) -> R`, `pool.update(h, val)`, `pool.remove(h) -> bool`. Auto-dropped at scope exit.
- **Compositional Aggregate Ownership (`Copy` / `AffineRaii` / `LinearProtocol`):**
  - `record` and `sum` types may hold `Arena[T]`, `Pool[R]`, `FrameBuffer[T]`, or `HostArenaLease` fields (or nested owned aggregates); ownership is derived recursively (`laser query layout` reports `ownership`).
  - Owned values are passed by explicit `move x` (use-after-move is rejected statically) and `AffineRaii` aggregates auto-drop recursively on normal exit, `fail`, and traps. `LinearProtocol` aggregates must be consumed on every exit path.

---

## 4. Functions, Control Flow, Modes, & Verification (`verify_t1`)

```beam
pub fn parse_tlv(in buf: Slice[u8], out total: u32) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  var pos: u32 = 0
  var sum: u32 = 0
  while pos < buf.len {
    let b: u8 = buf.at(pos)
    sum = sum +% as_u32(b)
    pos = pos +% 1
  }
  total = sum
  return pos
}
```

- **Parameter modes:**
  - `in x: T` — read-only (immutable).
  - `inout x: T` — mutable in-place (works for scalars, records, sums, `FixedArray`, `MutSlice`, `Arena`, `Pool`).
  - `out x: T` — write-only output (scalars, Copy records, `FixedArray`, `MutSlice`; NOT `Arena`/`Pool`/`Sum`).
  - `move x: T` — transfers ownership of `Arena`/`Pool` into callee.
- **Facets & `certify:`:**
  - Add `facets: fuel` on functions with `while` loops (or `decreases <expr>`).
  - Add `facets: no_gc` on pure/non-GC functions.
  - `certify: no_alloc, bounds_eliminated, no_trap` enforces 0 heap allocations, 0 residual bounds checks, and 0 trapping ops (`Pool.get`/`Pool.update` have a runtime handle-liveness check, so functions calling `pool.get`/`pool.update` omit `no_trap`).
- **Control flow:**
  - `if cond { ... } else { ... }`
  - `for i in 0 .. n { invariant ...; ... }`
  - `while cond { ... }` (`break` and `continue` supported)
  - `match x { ParseRes.Ok(v) => { ... } ParseRes.Err(c) => { ... } }` or integer `match code { 0 => { ... } _ => { ... } }`
- **Tier-1 Octagon verification tips (to achieve 0 residual checks):**
  - Octagons track **2-variable linear inequalities** (`x <= y + c`, `x >= c`).
  - When indexing OR doing guarded checked arithmetic (`-`, `/`) with a record field (`s.max_tokens`, `c.off`), hoist it into a local (`let max_tok: u32 = s.max_tokens; if cur < max_tok { let room: u32 = max_tok - cur ... }`).
  - Use explicit wrapping `+%`, `-%`, `*%` for bit twiddling, hashes/CRCs, and loop counters whose bounds are already guarded by the `while` condition (`while i < n { ... i = i +% 1 }`).
  - Guard `read_u16_le(off)` with `if (off <= s.len) && ...` or better: slice `let t = s.tail(off)` then `if t.len >= 2 { t.read_u16_le(0) }` so the proof is purely 2-variable!
