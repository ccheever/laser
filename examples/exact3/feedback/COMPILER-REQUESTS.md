# Laser K compiler requests from the Exact3 port

Lanes porting Exact3 from Rust to Laser K record the compiler limits they meet.
This report merges those records into 43 items (two more are in the status section below), each reproduced with a
standalone file in `repro/`, classified and ranked. The matching workarounds
are in `workarounds.md`.

## Status on compiler 2f0700f0

Reproducers 01 to 13, 19, 41 and 44 were run on 2f0700f0 (`compiler/k-checked-windows`), and the compiler's own
tests for 45. The items below keep the text written against dc92ac9b.

| # | On 2f0700f0 |
|---|---|
| 01 `eq_at` with a needle that is not a literal | **Fixed.** Any `Slice[u8]` needle compares bytes (1/1 on three arms); a malformed call is LSR0105 or LSR0106 |
| 02 call to an undeclared name | **Fixed.** LSR0102 `unknown K function`, LSR0107 `unknown method` |
| 03 `f32` arithmetic with a literal or a constant | **Fixed.** Each operation rounds as `f32` in native code and wasm32: 4/4 on three arms, and `idx+hook*0.45` gives 0x42daa19a on every arm, as Rust does |
| 04 frame larger than the wasm stack | **Fixed, by refusal.** `stack frame size (65552) exceeds limit (65536) in 'laser_sf_probe'`, with the remedy `--wasm-ld-arg=-zstack-size=N`; `--no-stack-first` is an error |
| 05 `Slice[i64]` and an exported `edit Arena[T]` | `Slice[i64]` **fixed**. A function with an `Arena` parameter gets no Rust binding (`// C only. No Rust ABI for ab_refresh.`); the C header declares it |
| 06 `arena_new(n)` budget | **Fixed.** Native code and the Pilot agree at every budget |
| 07 duplicate declaration | **Fixed.** LSR0102 ``duplicate constant `DC_UNIT` ``, ``duplicate function `dp_pick` ``, each with the line of the first declaration |
| 08 record field named with a Beam keyword | **Fixed.** ``[LSR0002] expected field name; found `out` ``, exit 2, at once |
| 09 `Arena` and `Pool` on freestanding wasm32 | Open. `use of undeclared identifier 'LaserArena'`, `'LaserPool'` |
| 10 a program of several files | **Mostly fixed.** `--target` builds a two-file program (wasm32, 1,088 bytes, Lean 1/1); a record goes to a function of another module (1/1); a file of declarations alone checks. Open: `public record fields require a fixed-width integer` for a float field, and `unexpected token in K` for a `std` import |
| 11 Lean gate and loop bounds | **Fixed.** No reproducer fails the gate: 7 of 7 and 3 of 3 sites approved, and `count+1` builds with 1 of 4 approved and three checks kept at run time. The message names the loop |
| 12 an `Arena` lent as a slice | Open. ``[LSR0107] unknown Arena method `as_slice` `` |
| 13 Pilot step limit and slice copying | Open. `Trap(FuelExhausted)` at 5,000,000 steps; the slice-copy test takes 18 s |
| 19 checked `u64` multiplication on wasm32 | **Fixed.** Builds (945 bytes) with no `__multi3`; the new multiply agrees with 128-bit arithmetic on 297 million pairs |
| 41 `--static-lib` with the system `ar` | **Fixed** |
| 44 `invariant` under a `while` with a dynamic condition | **Fixed.** The clause is kept and checked: a false invariant traps on three arms, and none of the 26 port files that hold the form draws a diagnostic. An invariant must be among the first lines of the loop body |
| 45 two compiler tests sharing a temporary file | **Fixed.** Each test has its own file; 338 of 338 tests pass |

2f0700f0 also refuses three forms it used to accept: an `edit` argument that is a field, an element, a `let` or a
plain parameter (LSR1003), a contract clause that is not a `bool` over declared names (LSR0105, LSR0102), and an
unknown wasm32 build argument. No port file holds the first two, and no port script was found to pass the third.

### Still open, most wanted first

The order is by how much port work each one costs: the count of lanes that report it, and what the port tree at
hub commit ff3c572c (8,784 `.lsrk` files) holds to get round it.

1. **09: `Arena` and `Pool` on freestanding wasm32.** `repro/09-arena-wasm32.lsrk`, `repro/09-pool-wasm32.lsrk`.
   A program that holds either has no wasm32 build, so each growable container becomes a caller-lent slice of
   fixed capacity with a refusal path, or the crate keeps one storage design for each target. 1,061 port files
   name an `Arena`. 17 lanes.
2. **The rest of 10: float fields in public records, and `std` imports in K.** `repro/10-records/app.lsrk`,
   `repro/10-std-import.lsrk`. A record with an `f32` or `f64` field cannot cross a file, so a crate that shares
   one still joins its sources by script and copies its dependencies. 2,091 record declarations hold a float
   field; 201 files that declare one are vendored copies, in 74 crate directories. 5,789 of the 8,784 files are
   vendored copies and 6,914 pass `check` only once joined.
3. **12: an `Arena` lent as a slice.** `repro/12-arena-slice-view.lsrk`. A helper that takes a slice is written
   again for arenas, or the bytes are copied out. With 05, no arena crosses the Rust boundary either. 11 lanes.
4. **18: arrays of records, arrays in records and owners, the `FixedArray` cap.** `repro/18-array-of-records.lsrk`,
   `repro/18-array-record-field.lsrk`, `repro/18-array-owner-field.lsrk`, `repro/18-record-slice.lsrk`,
   `repro/18-array-length-limit.lsrk`: all five are refused on 2f0700f0. Rows are kept as numbers at a fixed
   stride with hand-written offsets. 2,475 port files use `FixedArray`. 14 lanes.
5. **13: the Pilot's 5,000,000 steps a test, and a copy of every slice argument on every call.**
   `repro/13-pilot-fuel.lsrk`, `repro/13-pilot-slice-copy.lsrk`. Tests are split and full vectors kept for the
   native arms only, so the Pilot arm covers less. The larger lane test programs take from 150 s to more than
   420 s under `laser test` on a loaded machine. 12 lanes.
6. **17: host calls from K.** `repro/17-host-call-extern.lsrk` (`K line 2: expected fn or pub fn`). K returns a
   request, the host performs it and re-enters: one state machine for each effectful operation in the file
   system, scene and SQLite store crates. 3 lanes.
7. **33: a hyphen or a leading digit in a file name reaches C identifiers.** `repro/33-hyphen-file-name.lsrk`.
   The build fails in clang until the file is renamed.

## What was tested

- **Compilers.** Every reproducer was run on two commits: af0e038d, built from
  `git archive af0e038d` with `cargo build --release -p laser-cli`, and
  dc92ac9b, the binary the lanes now use (it accepts imports of integer-only
  records). The two give the same output apart from timings for every item
  except item 10, where both outputs are shown. "Both commits" below means
  that.
- **Host.** macOS on arm64, Homebrew clang and LLD 22.1.8, Node 24.21,
  `LASER_LEAN_CHECK` set to the built Lean checker, LLVM `ar` first on `PATH`.
- **Lane reports.** 55 `BLOCKERS.md` files, 4,209 lines, as they stood on
  2026-12-15 at 00:18 local time. A lane is named under an item when its
  report describes that limit.
- **Commands.** `laser` is the compiler, `$OUT` an empty scratch directory,
  `$STD` the repository's `std` directory. Run from `repro/`. Clang source
  context lines are left out of the quoted output; nothing else is.

Classes: **(a)** soundness: a program is accepted and the result is silently
wrong, or two arms of `laser test` that must agree do not; **(b)** missing
capability; **(c)** misleading or missing diagnostic, including a compiler
that does not terminate; **(d)** not a compiler limit: a language rule with a
plain K form, or the host toolchain.

Count by class: (a) 7, (b) 21, (c) 10, (d) 5.

## Ranked index

The number is the reproducer's file prefix. The order is the ranking:
soundness first, then the non-terminating compiler, then each class by the
number of lanes that reported the limit.

| # | Class | Limit | Lanes |
|---|---|---|---|
| 01 | a | `eq_at` compares zero bytes unless the needle is a literal | 6 |
| 02 | a | A call to an undefined function or method compiles to zero | 5 |
| 03 | a | `f32` arithmetic with a constant or literal runs in double in native code | 2 |
| 04 | a | A frame larger than the wasm stack is accepted and can overwrite static data | 3 |
| 05 | a | `Slice[i64]` is emitted as a byte slice; an exported `Arena` parameter gets a wrong Rust binding | 2 |
| 06 | a | The byte budget of `arena_new` is enforced differently by native code and the Pilot | 2 |
| 07 | a | A duplicate constant silently replaces the first; duplicate functions reach clang | 2 |
| 08 | c | A field or variant named with a Beam keyword: the compiler never returns | 1 |
| 10 | b | A program of several files: no `--target`, no records across files, no `std` from K | 35 |
| 11 | b | The Lean build gate rejects loops whose bound is not a plain local, naming only a function index | 31 |
| 09 | b | `Arena` and `Pool` are missing from the freestanding wasm32 runtime | 17 |
| 18 | b | No arrays of records, no array in a record or owner, `FixedArray` capped at 1,048,576 | 14 |
| 13 | b | Pilot: fixed 5,000,000 steps a test; every slice argument copied on every call | 12 |
| 12 | b | An `Arena` cannot be lent as a slice | 11 |
| 19 | b | Checked `u64` multiplication does not link on wasm32 (`__multi3`) | 11 |
| 16 | b | No traits or generics | 9 |
| 20 | b | A call cannot stand as a statement | 9 |
| 15 | b | No function-typed parameters | 8 |
| 14 | b | No payloads on sum variants in K | 7 |
| 23 | b | A shift count expression must have the type of the shifted value | 6 |
| 24 | b | `f64_fmod` missing on wasm32; no floor, truncation, `u32` to `f32` or population count | 5 |
| 17 | b | K cannot declare or call a host function | 3 |
| 22 | b | No assignment to a nested field | 3 |
| 25 | b | Owners: no `--target`; only scalars cross the owner boundary | 3 |
| 21 | b | `match` on an integer is refused in K | 2 |
| 26 | b | Recursion fails the Lean build gate | 2 |
| 27 | b | No atomics | 2 |
| 28 | b | The Pilot rejects `\|` on bools that native code accepts | 1 |
| 42 | b | A constant cannot be computed by a function call | 1 |
| 31 | c | `edit a, b: T` makes only `a` editable; the errors point elsewhere | 6 |
| 29 | c | A field or parameter named with a C keyword passes `check` and fails in clang | 4 |
| 35 | c | `1e-9` is reported as an unknown identifier `e` | 3 |
| 36 | c | Loan errors: a view in a `let` holds its lock to the end of the block; hints are in Beam syntax | 3 |
| 30 | c | `--wasm-ld-arg=VALUE` and unknown build flags are dropped without a message | 2 |
| 33 | c | A file name with a hyphen or leading digit reaches C identifiers | 2 |
| 43 | c | `laser test --json` does not name the failing test | 2 |
| 32 | c | After a visibility edit the build reuses the cached object and omits the export | 1 |
| 34 | c | `==` on two slices passes `check` and fails in clang | 0 |
| 41 | d | Host toolchain: `ar rcsD`, SDK stubs, linker names | 18 |
| 40 | d | Argument order, labels and indentation rules | 9 |
| 37 | d | A record cannot store a view (the hint names a type that does not exist) | 5 |
| 39 | d | A call cannot read a value it also passes as `edit` | 4 |
| 38 | d | No panic or unwinding | 1 |

---

## Soundness

### 01. `eq_at` compares zero bytes unless the needle is a byte-string literal

- **Class** (a). **Lanes** contract-syntax-lead, game-input, game-math,
  kernel-schema, store-small, svg-parse. Both commits.
- **Rust** `a == b` and `starts_with` on `&[u8]` and `&str` where the right
  side is a variable or a named constant: keyword tables, schema keys,
  reserved prefixes, expected-text comparisons in tests.
- **Repro** `repro/01-needle-nonliteral.lsrk`, `repro/01-needle-forms.lsrk`,
  `repro/33-hyphen-file-name.lsrk` (constant needle).

```
$ laser test 01-needle-nonliteral.lsrk
  FAIL test_nd_differs: pilot=Ok(0) arm1=`test_nd_differs 0 0` arm2=`test_nd_differs 0 0`
3-arm parity test 01-needle-nonliteral.lsrk: 0/1 passed (Native -O3 == ASan/UBSan == Pilot)
```

  The test asserts that `"other"` does not equal `"range"`; all three arms say
  it does. `laser check` passes, and `laser build --release --lean` succeeds
  with this in the emitted C:

```
    if (((uint64_t)(0u) >= (uint64_t)(l_0.len))) { return LASER_TRAP_BOUNDS; }
    static const uint8_t _ndl_0[0] = {};
    l_2 = laser_bytes_eq_at(l_0.ptr, (uint32_t)(0u), _ndl_0, 0u);
```

- **Forms affected** (`laser test 01-needle-forms.lsrk`, 1/13 passed). Only
  `s.eq_at(0, b"range")` compares bytes. The needle is taken as empty when it
  is a parameter, a `let` bound to a literal, a literal in parentheses,
  `word.take(5)`, `a.as_slice()`, or a `const` byte string. A parameter
  needle is empty whether the haystack is a slice, a `FixedArray` or an
  `edit` slice, and when the needle is longer than the haystack. The call is
  also accepted, with the same empty needle, when the second argument is an
  undefined name, the number `12345`, or absent (`s.eq_at(0)`). With a
  parameter needle and the offset equal to the haystack length, the Pilot
  returns true and both native arms return a bounds trap.
- **Cause seen in the source** `crates/laser-ir/src/elaborate_calls.rs` lines
  197 and 311: the needle is `bs.clone()` for `Some(Expr::ByteStr(..))` and
  `Vec::new()` for anything else.
- **Wanted** Compare the bytes of any `Slice[u8]` needle; reject a second
  argument that is missing or not a byte slice.
- **Workaround** An explicit byte loop (`workarounds.md` 01). Cost: a helper
  and a Lean-checked loop at every comparison, and every existing call has to
  be audited by hand because nothing fails.

### 02. A call to an undefined function or method compiles to zero

- **Class** (a). **Lanes** canvas-vector (`u32_to_f32`), engine-core-eval
  (`f64_floor`; the lane counted 2,956 wrong outputs of 14,252),
  filesystem (`openat`, `getpid`), game-data (`panic_any`), scene
  (`f64_trunc`, `f64_floor`). Both commits.
- **Rust** `as` casts, `f64::floor`, libc calls, `panic_any`; any helper whose
  K name is misspelt or was not joined in.
- **Repro** `repro/02-undefined-call.lsrk`: `close`, `is_open` and
  `s.starts_with` are defined nowhere.

```
$ laser check 02-undefined-call.lsrk
check 02-undefined-call.lsrk: OK (1.14 ms, 0 diags, 0/0 checks deleted)
$ laser verify 02-undefined-call.lsrk --lean
verify 02-undefined-call.lsrk: CHECKED (no entry certify claims or postconditions)
  LEAN CHECKED (5.42 ms, 3/3 sites Lean-certified, fail-closed mask applied)
$ laser build 02-undefined-call.lsrk --release --lean --emit-abi $OUT
built 02-undefined-call (-O3, compiled, ...)
  3/3 CheckIr sites approved by Lean, output writes completed
```

  Emitted bodies:

```
uint32_t laser_uc_close(int32_t l_0, int32_t *out_ret) {
    int32_t l_1 = 0;
    *out_ret = l_1;
    return LASER_OK;
}
uint32_t laser_uc_starts(LaserSliceU8 l_0, bool *out_ret) {
    bool l_1 = false;
    *out_ret = l_1;
    return LASER_OK;
}
```

```
$ laser test 02-undefined-call.lsrk
  FAIL test_uc_close: pilot=Err("Trap(Unsupported(\"binary operand type mismatch\"))") arm1=`test_uc_close 0 0` arm2=`test_uc_close 0 0`
  FAIL test_uc_starts: pilot=Err("Return(Unit)") arm1=`test_uc_starts 0 0` arm2=`test_uc_starts 0 0`
3-arm parity test 02-undefined-call.lsrk: 1/3 passed
```

  The third test, which expects `false` from the undefined `is_open`, passes
  in all three arms. An unknown method on an `Arena` is diagnosed (LSR0107);
  an unknown method on a slice or scalar and an unknown function are not.
- **Cause seen in the source** `elaborate_calls.rs` near line 1157: an
  unresolved name becomes a generic builtin call of unknown type, for which
  the C emitter writes nothing.
- **Wanted** An error for every call that resolves to no function, builtin or
  method.
- **Workaround** None in K. A test that fails on a zero result for every call
  (`workarounds.md` 02). Cost: the defect is invisible in any path the tests
  do not pin to a nonzero value.

### 03. `f32` arithmetic with a constant or literal operand runs in double in native code

- **Class** (a). **Lanes** game-math, game-host. Both commits.
- **Rust** `f32` expressions with constants: `1.0 - t`, `x * 0.5`,
  `const HALF: f32`.
- **Repro** `repro/03-f32-literal-precision.lsrk`. `x` is 2^-24, so in
  binary32 `(1+x)-1` is +0.

```
$ laser test 03-f32-literal-precision.lsrk
  FAIL test_fc_const: pilot=Ok(1) arm1=`test_fc_const 0 0` arm2=`test_fc_const 0 0`
  FAIL test_fc_literal: pilot=Ok(1) arm1=`test_fc_literal 0 0` arm2=`test_fc_literal 0 0`
3-arm parity test 03-f32-literal-precision.lsrk: 2/4 passed
```

  Emitted C for the constant and for the literal form, then for a typed local:

```
    l_1 = laser_f32_to_bits(((((1.00000000000000000e0) + (l_0))) - (1.00000000000000000e0)));
    l_2 = laser_f32_to_bits(((((l_1) + (l_0))) - (l_1)));
```

  The first line adds a C `double` constant to a `float`, so the sum is kept
  in double. The same forms built for wasm32 return 0x33800000 instead of 0.
  A comparison `(FC_ONE+x)==FC_ONE` is affected the same way.
- **Wanted** Emit `f32` constants and literals as C `float` (suffix or cast),
  so that native code matches the Pilot.
- **Workaround** Bind each constant or literal to a local first
  (`workarounds.md` 03). Cost: a binding per constant per function, and no
  diagnostic when one is forgotten.

### 04. A frame larger than the wasm stack is accepted and can overwrite static data

- **Class** (a). **Lanes** engine-small (overwrite), game-host and sdui-wire
  (trap on the default stack). Both commits.
- **Rust** large local buffers and test vectors (`[u8; N]`, a `Vec` ported as
  a `FixedArray`).
- **Repro** `repro/04-wasm-stack-frame.lsrk` with
  `repro/04-wasm-stack-driver.js`: a 65,545-byte local array on the default
  65,536-byte stack.

```
$ laser check 04-wasm-stack-frame.lsrk --target=wasm32
check 04-wasm-stack-frame.lsrk: OK (0.18 ms, 0 diags, 1/2 checks deleted)
$ laser build 04-wasm-stack-frame.lsrk --target=wasm32 --lean --release -o $OUT/stack.wasm --wasm-ld-arg --no-stack-first
built 04-wasm-stack-frame (wasm32 freestanding, -O3, 927 bytes, ..., LEAN 1/2)
$ node 04-wasm-stack-driver.js $OUT/stack.wasm
stack_low 1024 stack_high 66560
status 0 result 49 bytes changed below the stack 9
```

  `--no-stack-first` selects the layout that linkers before LLD 22 use by
  default (static data below the stack); a lane on such a linker saw the same
  result with no extra argument. With LLD 22's default layout the same build
  ends in `RuntimeError: memory access out of bounds` instead.
- **Wanted** Reject, or report, a frame that cannot fit the configured stack;
  or link with the stack first and document the size and the flag.
- **Workaround** `--wasm-ld-arg -z --wasm-ld-arg stack-size=N` as two
  arguments (see 30), and caller-lent buffers. Cost: the size has to be
  guessed per module.

### 05. `Slice[i64]` is emitted as a byte slice; an exported `Arena` parameter gets a wrong Rust binding

- **Class** (a). **Lanes** base (`Slice[i64]`), game-spatial-music (`Arena`).
  Both commits.
- **Rust** `&[i64]` keys for ordering and binary search; `&mut Vec<u32>`
  passed across the boundary.
- **Repro** `repro/05-slice-i64-export.lsrk` with `05-slice-i64-driver.c`,
  `repro/05-slice-i64-local.lsrk`, `repro/05-arena-binding.lsrk`.

```
$ laser build 05-slice-i64-export.lsrk --release --lean --emit-abi $OUT
built 05-slice-i64-export (-O3, compiled, ...)
  1/1 CheckIr sites approved by Lean, output writes completed
05-slice-i64-export.h:14:uint32_t laser_sk_first(LaserSliceU8 s, int64_t *out_ret);
05-slice-i64-export.rs:50:    pub fn laser_sk_first(s: LaserSlice<i64>, out_ret: *mut i64) -> u32;
$ clang -w -I $OUT 05-slice-i64-driver.c $OUT/05-slice-i64-export.c -o $OUT/driver && $OUT/driver
status=0 first=251 expected=-5
```

  `s[0]` reads one byte of the first key. A `FixedArray[i64, N]` viewed as a
  slice inside K fails in clang instead:

```
$ laser test 05-slice-i64-local.lsrk
<stdin>:1319:27: error: incompatible pointer types initializing 'const uint8_t *' (aka 'const unsigned char *') with an expression of type 'int64_t[1]' (aka 'long long[1]')
```

  For an exported `edit rows: Arena[u32]` the two generated declarations
  disagree; the Rust one cannot hold an arena. The binding was not called.

```
$ laser build 05-arena-binding.lsrk --release --lean --emit-abi $OUT
14:uint32_t laser_ab_refresh(LaserArena * rows, uint32_t id, bool *out_ret);
50:    pub fn laser_ab_refresh(rows: *mut u64, id: u32, out_ret: *mut bool) -> u32;
54:pub unsafe fn ab_refresh(rows: &mut u64, id: u32) -> Result<bool, LaserError> {
```

- **Cause seen in the source** `crates/laser-emit-c/src/ffi.rs` line 41: the
  slice type table ends in `_ => "LaserSliceU8"`. `Slice[u8]`, `u32`, `u64`,
  `i32`, `f32` and `f64` are correct; `Slice[usize]` is diagnosed.
- **Wanted** A `LaserSliceI64`, an error for any element type without a C
  slice type, and either an arena type in the Rust binding or a refusal to
  export an arena parameter.
- **Workaround** `Slice[u64]` bit patterns with `as_i64` (`workarounds.md`
  05). Cost: a conversion at every comparison.

### 06. The byte budget of `arena_new` is enforced differently by native code and the Pilot

- **Class** (a). **Lanes** secrets, engine-core-lead. Both commits.
- **Rust** a capacity limit on a growing buffer (`MemoryBackend::write_record`,
  a retained delta smaller than its receipt).
- **Repro** `repro/06-arena-budget.lsrk`. Each test returns the number of
  one-byte pushes an `Arena[u8]` accepts for the budget in its name.

```
$ laser test 06-arena-budget.lsrk
  FAIL test_ab_8: pilot=Ok(8) arm1=`test_ab_8 0 1024` arm2=`test_ab_8 0 1024`
  FAIL test_ab_100: pilot=Ok(100) arm1=`test_ab_100 0 1024` arm2=`test_ab_100 0 1024`
  FAIL test_ab_1024: pilot=Ok(1024) arm1=`test_ab_1024 0 1024` arm2=`test_ab_1024 0 1024`
  FAIL test_ab_1500: pilot=Ok(1500) arm1=`test_ab_1500 0 1024` arm2=`test_ab_1500 0 1024`
  FAIL test_ab_5000: pilot=Ok(5000) arm1=`test_ab_5000 0 4096` arm2=`test_ab_5000 0 4096`
```

  (These tests return a count, so each is listed; the arms agree only at
  1024.) `docs/beam-quickstart.md` calls the argument a byte budget. Native
  code admits pushes past a small budget and refuses pushes within a budget
  that is not a power of two. For `Arena[u32]` and a budget of 8 the Pilot
  accepts 2 pushes and native code 256.
- **Wanted** One rule in all three arms: the budget counts stored bytes.
- **Workaround** `arena_new(0)` and an explicit length check
  (`workarounds.md` 06). Cost: the limit is repeated at every push site.

### 07. A duplicate constant silently replaces the first; duplicate functions reach clang

- **Class** (a) for constants, (c) for functions and records. **Lanes**
  game-input (two functions, different arity: the call was blamed),
  svg-parse (two constants of different type: an earlier use was blamed).
  The silent same-type case was found during this triage. Both commits.
- **Rust** private items of the same name in different modules, which become
  one namespace when K files are joined (item 10).
- **Repro** `repro/07-duplicate-const.lsrk`, `repro/07-duplicate-function.lsrk`.

```
$ laser check 07-duplicate-const.lsrk
check 07-duplicate-const.lsrk: OK (0.47 ms, 0 diags, 0/0 checks deleted)
$ laser test 07-duplicate-const.lsrk
  FAIL test_dc_first: pilot=Ok(0) arm1=`test_dc_first 0 0` arm2=`test_dc_first 0 0`
```

  `dc_first`, written between `const DC_UNIT: u32=1` and
  `const DC_UNIT: u32=2`, returns 2.

```
$ laser check 07-duplicate-function.lsrk
check 07-duplicate-function.lsrk: OK (0.45 ms, 0 diags, 0/2 checks deleted)
$ laser test 07-duplicate-function.lsrk
<stdin>:1311:10: error: redefinition of 'laser_dp_pick'
```

  A duplicate record is reported only as LSR0109 and LSR0106 at its uses.
- **Wanted** An error at the second declaration of any top-level name, naming
  both lines.
- **Workaround** A per-file name prefix and a scan of the joined file
  (`workarounds.md` 07).

---

## The compiler does not terminate

### 08. A record field or sum variant named with a Beam keyword

- **Class** (c). **Lanes** scene (field `out`, stopped above 54 GiB). Both
  commits.
- **Rust** field names `out`, `var`, `fail`, `project`, `with`, `give`, `in`.
- **Repro** `repro/08-keyword-field-hang.lsrk` (`record` with `out: u32`).
  Run it only under a memory or time bound.

```
$ laser check 08-keyword-field-hang.lsrk
KILLED: resident memory passed 2000 MB after 1050 ms
```

  The last line is the bounding wrapper's; the compiler prints nothing. One
  unbounded run reached 99 GB resident in 68 s. Field names seen to do this:
  `extern`, `const`, `true`, `false`, `use`, `pub`, `type`, `fn`, `let`, `var`,
  `in`, `out`, `inout`, `move`, `project`, `with`, `give`, `for`, `while`,
  `if`, `else`, `match`, `return`, `fail`, `try`, `tailcall`, `break`,
  `continue`, `comptime`; also a sum variant named `out`, and a Beam
  `record { out: u32 }`. The same words as a parameter, local or function
  name get a proper `[LSR0002]`.
- **Wanted** A diagnostic at the field name, and error recovery that cannot
  loop.
- **Workaround** Suffix the name (`out_`).

---

## Missing capabilities

### 10. A program of several files: no `--target`, no records across files, no `std` from K

- **Class** (b). **Lanes** (35) base, canvas-vector, color, crypto,
  engine-core-eval, engine-core-lead, engine-small, filesystem,
  game-core-lead, game-data, game-host, game-input, game-math,
  game-spatial-music, game-store-lead, gpu-manifest, grants, kernel-schema,
  layout-api-lead, layout-unit, markdown, model, modules-small, motion-lead,
  plan-lead, plan-values, route, scene, small-a, store-collection-api,
  store-conf-sqlite, store-operation, store-reader, store-small, svg-parse.
- **Rust** modules and crates: `mod`, `use`, a `struct` used in the
  signatures of functions in other modules, a dependency such as `sha2`.
- **Repro** `repro/10-modules/`, `repro/10-records/`, `repro/10-record-call/`,
  `repro/10-type-only.lsrk`, `repro/10-std-import.lsrk`,
  `repro/10-std-import-target.lsr`.
- **`--target` needs a single file** (both commits):

```
$ laser test 10-modules/app.lsrk
3-arm parity test 10-modules/app.lsrk: 1/1 passed
$ laser build 10-modules/app.lsrk --target=wasm32 --release --lean -o $OUT/app.wasm
--target requires a standalone K or Beam source file
$ laser build 10-modules/app.lsrk --target=native64 --release --lean --emit-abi $OUT
--target requires a standalone K or Beam source file
$ laser build 10-modules/app.lsrk --release --lean --emit-abi $OUT
built 2 modules (-O3, 0/2 CAS hits, ..., LEAN 1/1)
```

- **Records across files** differ by commit:

```
$ laser test 10-records/app.lsrk            (a record with f32 fields)
af0e038d: app.lsrk: K line 2: 10-records/fields.lsrk: K line 2: expected fn or pub fn
dc92ac9b: app.lsrk: K line 2: 10-records/fields.lsrk: K line 3: public record fields require a fixed-width integer
$ laser test 10-record-call/app.lsrk        (an integer record passed to an imported function)
af0e038d: provider.lsrk: K line 2: 10-record-call/fields.lsrk: K line 2: expected fn or pub fn
dc92ac9b: app.lsrk: K line 3: [LSR0203] public symbol provider.md_pos cannot be imported into K because argument 1 is neither a scalar nor a slice
```

  At dc92ac9b a `bool` field is refused like a float field, and a record
  result is refused with `its result is not scalar`.
- **A file of declarations only** (both commits):
  `laser check 10-type-only.lsrk` gives
  `K: expected a nonempty function or block`.
- **`std` from K** (both commits): `laser check 10-std-import.lsrk` gives
  `K line 2: unexpected token in K`. From Beam,
  `laser test 10-std-import-target.lsr --std-dir $STD` passes and the build
  with `--target=wasm32` gives
  `--target requires a standalone K or Beam source file`.
- **Wanted** `--target` for a module graph; records with float, bool and
  record fields as parameters and results of imported functions, private
  fields included; `std` imports in K; a check of a declarations-only file.
- **Workaround** Concatenate the sources into one file and build that
  (`workarounds.md` 10). Cost: one namespace (see 07), one indentation style
  across all files, line numbers of the joined file in every diagnostic, and
  no separate checking of an interface.

### 11. The Lean build gate rejects loops whose bound is not a plain local, naming only a function index

- **Class** (b), with a diagnostic part. **Lanes** (31) color, crypto,
  engine-core-eval, engine-core-lead, engine-small, filesystem,
  game-core-lead, game-data, game-host, game-math, game-store-lead,
  gpu-device, gpu-painter, grants, js-value, kernel-schema, layout-unit,
  location, markdown, model, modules-small, plan-lead, route, scene,
  sdui-wire, secrets, small-a, store-operation, store-reader, store-small,
  svg-parse. Both commits.
- **Rust** `for i in 0..self.count`, `0..n / 4`, `0..len(x)`, `0..hi - lo`,
  `stack[stack.len() - 1]`.
- **Repro** `repro/11-lean-loop-bound.lsrk` (fails),
  `repro/11-lean-loop-bound-local.lsrk` (the same with each end bound to a
  `let`; builds), `repro/11-lean-loop-count-plus-one.lsrk`,
  `repro/11-lean-loop-index-expression.lsrk`.

```
$ laser check 11-lean-loop-bound.lsrk
check 11-lean-loop-bound.lsrk: OK (0.38 ms, 0 diags, 1/1 checks deleted)
$ laser test 11-lean-loop-bound.lsrk
3-arm parity test 11-lean-loop-bound.lsrk: 1/1 passed
$ laser build 11-lean-loop-bound.lsrk --release --lean --emit-abi $OUT
Lean certify gate failed on `11-lean-loop-bound` (7 residual site(s)): function 1 failed Lean cutpoint check, function 2 failed Lean cutpoint check, function 3 failed Lean cutpoint check, function 4 failed Lean cutpoint check, function 5 failed Lean cutpoint check, function 6 failed Lean cutpoint check, function 7 failed Lean cutpoint check
```

  Functions 1 to 5 each hold one loop; 6 and 7 only call them. A wasm32 build
  of such a file says `wasm32 Lean certify gate failed (0/N sites
  Lean-certified)`.
- **Forms** As the end of a `for` range, these fail: a record field (`r.n`),
  a call, a cast (`as_u32(n)`), a quotient (`s.len/8`, `n/4`), a wrapping
  difference (`hi-%lo`), a `var` assigned inside the loop. These pass: a
  parameter, a `let`, an unassigned `var`, `s.len`, `a.len`, `n+1` after a
  guard; a start bound that is a parameter, a quotient or a field; nested
  loops; `while` with `break`. Two further forms fail: an index `pending.at(pending.len-1)`
  inside a `while` (binding the index first passes), and two loops ending at
  `let size=count+1` with no guard on `count`
  (`11-lean-loop-count-plus-one.lsrk`).
- **Diagnostic** The build names functions by index. `laser verify --lean`
  names them and the line of the declaration, with the hint `Check loop
  invariant clauses ... and ensure call graph is acyclic`; it points at the
  loop bound only when the field belongs to a local record. Every caller of a
  failing function fails with the same message.
- **Wanted** Evaluate a range end once and treat it as the local it is; in
  the build message, the function name, the line of the loop, and a mark on
  callers that fail only by inheritance.
- **Workaround** Bind the end to a `let` (`workarounds.md` 11). Cost: one
  line per loop, after a failed build that does not say which loop.

### 09. `Arena` and `Pool` are missing from the freestanding wasm32 runtime

- **Class** (b). **Lanes** (17) base, contract-syntax-lead, engine-api,
  engine-core-eval, engine-core-lead, game-core-lead, game-data, game-host,
  game-spatial-music, game-store-lead, gpu-painter, js-value, layout-unit,
  plan-lead, secrets, store-collection-api, store-reader. `Pool` was probed
  only in this triage. Both commits.
- **Rust** `Vec<T>`, `String`, ordered maps, any container that grows.
- **Repro** `repro/09-arena-wasm32.lsrk`, `repro/09-pool-wasm32.lsrk`.

```
$ laser check 09-arena-wasm32.lsrk --target=wasm32
check 09-arena-wasm32.lsrk: OK (0.29 ms, 0 diags, 0/0 checks deleted)
$ laser build 09-arena-wasm32.lsrk --release --lean --target=wasm32 -o $OUT/a.wasm
wasm32 clang failed (exit status: 1):
<stdin>:1302:5: error: use of undeclared identifier 'LaserArena'
  (12 errors in all; for Pool, 'LaserPool' and 20 errors)
$ laser build 09-arena-wasm32.lsrk --release --lean --target=native64 --emit-abi $OUT
built 09-arena-wasm32 (-O3, compiled, ...)
```

- **Cause seen in the source** `crates/laser-emit-c/src/rt_h.rs`: the arena
  and pool runtime is inside `#ifndef LASER_FREESTANDING`.
- **Wanted** An allocator contract for wasm32 with recoverable growth
  failure; until then an error from `check --target=wasm32`.
- **Workaround** Caller-lent `edit` slices with a count (`workarounds.md`
  09). Cost: this is the heaviest item to work round. Every growable
  container becomes a fixed capacity with a refusal path, or the crate keeps
  two storage designs, one per target.

### 18. No arrays of records, no array in a record or owner, `FixedArray` capped at 1,048,576

- **Class** (b). **Lanes** (14) engine-api, engine-core-lead, game-core-lead,
  game-host, game-math, grants, layout-api-lead, layout-shapes, location,
  markdown, motion-lead, plan-lead, route, store-reader. Both commits.
- **Rust** `[Rect; 4]`, `&[ImageSize]`, `Vec<Pose>`, a `struct` with a
  `[f64; 48]` field, test outputs above one megabyte.
- **Repro** `repro/18-array-record-field.lsrk`, `18-array-owner-field.lsrk`,
  `18-array-of-records.lsrk`, `18-array-length-limit.lsrk`,
  `18-record-slice.lsrk`.

```
18-array-record-field.lsrk: K line 3: expected one typed field per line
18-array-owner-field.lsrk: K line 3: invalid or duplicate owner field
  [LSR0102] Error line 6:2 (180..220): FixedArray requires a scalar element type and a length
  [LSR0102] Error line 3:2 (150..195): FixedArray[T, N] requires positive integer length N <= 1048576
  [LSR0102] Error line 10:1 (332..370): a record element type needs edit rows: Slice[Row] or a read-only SlabView[Row]
  [LSR1003] Error line 13:1 (433..478): edit Slice[RsPose]: field `t` needs a fixed-width numeric type
```

- **Wanted** `FixedArray[Record, N]`; array fields in records and owners;
  read-only slices of records, including nested records; a way for a test to
  get scratch storage larger than 1,048,576 elements.
- **Workaround** The array beside the record; rows as numbers at a fixed
  stride (`workarounds.md` 18). Cost: hand-written offsets in place of typed
  fields.

### 13. Pilot: a fixed 5,000,000 steps a test, and every slice argument copied on every call

- **Class** (b). **Lanes** (12) api-small, engine-core-lead, game-math,
  game-spatial-music, gpu-manifest, js-admit, js-value, location, markdown,
  model, route, store-reader. Both commits.
- **Rust** tests that replay large vectors: megabyte inputs, 200,000-case
  loops, full hash vectors.
- **Repro** `repro/13-pilot-fuel.lsrk`, `repro/13-pilot-slice-copy.lsrk`.

```
$ laser test 13-pilot-fuel.lsrk
  FAIL test_pf_large: pilot=Err("Trap(FuelExhausted)") arm1=`test_pf_large 0 1` arm2=`test_pf_large 0 1`
$ laser test 13-pilot-slice-copy.lsrk
3-arm parity test 13-pilot-slice-copy.lsrk: 1/1 passed (Native -O3 == ASan/UBSan == Pilot) in 18995.42 ms
```

  The second file makes 2,048 calls that each read one word of a 2 MiB
  array; the same reads written without a call finish in under a second. The
  step count is the literal `5_000_000` in `crates/laser-cli/src/main.rs`;
  `laser test` has no option for it. Lanes report runs of minutes and one of
  811 MB; this triage measured the time only.
- **Wanted** A per-run or per-test fuel option; slices passed to the Pilot by
  reference.
- **Workaround** Split tests, index arrays in the loop body, keep full
  vectors for the native arms (`workarounds.md` 13). Cost: the Pilot arm
  covers less than the native arms.

### 12. An `Arena` cannot be lent as a slice

- **Class** (b). **Lanes** (11) engine-core-lead, filesystem, game-core-lead,
  game-spatial-music, game-store-lead, grants, js-value, plan-lead, route,
  store-collection-api, store-reader. Both commits.
- **Rust** `&vec[..]`, `vec.as_slice()`, `&buf[a..b]` passed to a function
  that takes `&[u8]`.
- **Repro** `repro/12-arena-slice-view.lsrk`.

```
$ laser check 12-arena-slice-view.lsrk
  [LSR0107] Error line 7:2 (227..257): unknown Arena method `as_slice`
```

  `slice`, `view`, `bytes`, `as_mut_slice`, `loan`, `lend` and `span` are
  unknown too. The methods are `push`, `set`, `get`/`at`, `clear`, `pop`,
  `fill` and `len`.
- **Wanted** A lexical read-only (and editable) slice loan of an arena that
  ends before the next growth.
- **Workaround** Index the arena, or copy out (`workarounds.md` 12). Cost:
  each slice helper is duplicated for arenas, or bytes are copied.

### 19. Checked `u64` multiplication does not link on wasm32

- **Class** (b). **Lanes** (11) color, game-data, game-spatial-music,
  game-store-lead, grants, layout-unit, motion-lead, scene, small-a,
  store-collection-api, text-small. Both commits.
- **Rust** `a * b`, `checked_mul`, `saturating_mul` on `u64`.
- **Repro** `repro/19-u64-multiply-wasm32.lsrk`.

```
$ laser build 19-u64-multiply-wasm32.lsrk --target=wasm32 --release --lean -o $OUT/mul.wasm
wasm32 clang failed (exit status: 1):
wasm-ld: error: <object>: undefined symbol: __multi3
clang: error: linker command failed with exit code 1 (use -v to see invocation)
$ laser build 19-u64-multiply-wasm32.lsrk --release --lean --target=native64 --emit-abi $OUT
built 19-u64-multiply-wasm32 (-O3, compiled, ...)
```

  `u32*u32`, `i64*i64` and `u64 *% u64` link. A guard `b<=MAX/a` followed by
  `a*%b` fails with the same symbol: the optimizer rewrites the guard as a
  wide multiply.
- **Wanted** A lowering of the `u64` overflow check that needs no
  compiler-rt symbol, or the symbol supplied in the freestanding runtime.
- **Workaround** A product of 32-bit halves (`workarounds.md` 19). Cost: 12
  lines in place of `a*b`, with edge cases the lane's tests must cover.

### 16. No traits or generics

- **Class** (b). **Lanes** (9) crypto, engine-api, game-data, game-host,
  game-store-lead, location, store-conf-sqlite, store-operation,
  store-reader. Both commits.
- **Rust** `trait Engine`, `impl<T: Ord>`, `Map<K, V>`.
- **Repro** `repro/16-trait.lsrk`, `repro/16-generic-record.lsrk`: each gives
  `K line 2: expected fn or pub fn`. A generic function
  (`fn gn_id[T](x: T)`) gives `use fn name(parameters) -> type:`.
- **Wanted** Checked specialization over a type parameter, at least for
  records and functions over scalar element types.
- **Workaround** One copy per type; a tag for a closed set of
  implementations (`workarounds.md` 15, 16).

### 20. A call cannot stand as a statement

- **Class** (b). **Lanes** (9) base, canvas-vector, crypto, engine-core-lead,
  game-input, layout-shapes, model, store-operation, store-reader. Both
  commits.
- **Rust** a call made for its effect on a `&mut` argument.
- **Repro** `repro/20-bare-call-statement.lsrk`:
  `K line 7: use an explicit return, binding or assignment`.
- **Wanted** A call statement, at least for a function that returns unit.
- **Workaround** `let _=f(...)`.

### 15. No function-typed parameters

- **Class** (b). **Lanes** (8) engine-small, game-data, game-host,
  game-store-lead, location, scene, store-conf-sqlite, store-reader. Both
  commits.
- **Rust** `fn(u32) -> bool`, `impl FnMut`, visitors and callbacks.
- **Repro** `repro/15-function-parameter.lsrk`:
  `K line 2: [LSR0005] expected type; found `fn``.
- **Wanted** A function-typed parameter whose loan ends with the call.
- **Workaround** A sum that names the operations (`workarounds.md` 15), or a
  request and response pair with the host (17). Cost: an open set of
  callbacks stays in Rust.

### 14. No payloads on sum variants in K

- **Class** (b). **Lanes** (7) contract-syntax-lead, engine-api,
  engine-core-lead, game-core-lead, layout-api-lead, layout-unit,
  motion-lead. Both commits. LLP 0034.010.000 records this as deferred.
- **Rust** `enum` variants with data: `LayoutRefused(Key)`, `Definite(i32)`.
- **Repro** `repro/14-sum-payload.lsrk`:
  `K line 3: expected one fieldless variant per line`. A fieldless K sum with
  an exhaustive `match` passes, and so does a Beam sum with payloads.
- **Wanted** Payload variants and destructuring `match` in K.
- **Workaround** A fieldless tag beside a record (`workarounds.md` 14). Cost:
  invalid tag and payload pairs are representable.

### 23. A shift count expression must have the type of the shifted value

- **Class** (b). **Lanes** (6) api-small, crypto, model, slice-painted-host,
  store-collection-api, store-small. Both commits.
- **Rust** `v >> (8 * i)`, `x << (64 - n)`.
- **Repro** `repro/23-shift-count-type.lsrk`.

```
  [LSR0105] Error line 3:2 (226..241): binary operands have different integer types: `u64` and `u32`
    hint: Use a typed constant or explicitly convert the operands to the same integer type.
```

  `v>>i` with `i: u32`, and `v>>count` after `let count: u32=8*i`, are
  accepted.
- **Wanted** Type the count expression on its own.
- **Workaround** Bind the count to a typed local.

### 24. `f64_fmod` missing on wasm32; no floor, truncation, `u32` to `f32` or population count

- **Class** (b). **Lanes** (5) svg-parse (`f64_fmod`), canvas-vector
  (`u32_to_f32`), engine-core-eval (`f64_floor`), scene (`f64_trunc`,
  `f64_floor`), text-tables (`count_ones`). Both commits.
- **Rust** `%` on `f64`, `f64::floor`, `f64::trunc`, `n as f32`,
  `count_ones`.
- **Repro** `repro/24-fmod-wasm32.lsrk`.

```
$ laser test 24-fmod-wasm32.lsrk
3-arm parity test 24-fmod-wasm32.lsrk: 1/1 passed
$ laser build 24-fmod-wasm32.lsrk --release --lean --target=wasm32 -o $OUT/f.wasm
<stdin>:1304:11: error: call to undeclared function 'laser_f64_fmod'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
```

  The other four names are absent from `crates/laser-ir/src/builtins.rs`;
  calling them is item 02.
- **Wanted** `f64_fmod` in the freestanding runtime; `f64_floor`,
  `f64_trunc`, `u32_to_f32`, a population count.
- **Workaround** `workarounds.md` 24 (exact remainder) and 02 (floor,
  truncation, cast).

### 17. K cannot declare or call a host function

- **Class** (b). **Lanes** (3) filesystem, scene, store-conf-sqlite. Both
  commits.
- **Rust** libc and platform calls (`openat`, clocks, child processes), the
  SQLite C API.
- **Repro** `repro/17-host-call-extern.lsrk`: `K line 2: expected fn or pub
  fn`. `repro/n17_host_call_asm.lsrk` with `--check-asm`: `native K build: K
  line 3: expected a named register or shift below 64, got #0x80`.
- **Wanted** A typed import of a host function with declared effects and
  loans that end at the call.
- **Workaround** K returns a request, the host performs it and re-enters
  (`workarounds.md` 17). Cost: a state machine per effectful operation.

### 22. No assignment to a nested field

- **Class** (b). **Lanes** (3) engine-api, js-value, layout-api-lead. Both
  commits.
- **Rust** `s.safe_area.right = v`, `t[a.last].next = x`.
- **Repro** `repro/22-nested-field-assignment.lsrk`:
  `K line 9: invalid assignment target`.
- **Workaround** Copy the inner record out, assign, write it back.

### 25. Owners: no `--target`; only scalars cross the owner boundary

- **Class** (b). **Lanes** (3) engine-core-lead, plan-lead, scene. Both
  commits.
- **Rust** a long-lived `struct` with methods that return structured values.
- **Repro** `repro/25-owner-target.lsrk`,
  `repro/n25_owner_record_result.lsrk`.

```
$ laser build 25-owner-target.lsrk --owner OwSnapshot --target=wasm32 -o $OUT/o.wasm --lean --release
--target requires standalone check, verify, build or native test
$ laser build n25_owner_record_result.lsrk --release --lean --owner OrHolder --emit-abi $OUT
native K build: only scalars and private messages may cross a persistent owner boundary
```

  `--target=native64` is refused like `wasm32`. `laser check` passes for
  both files.
- **Wanted** One spelling of the target for owner and module builds; owners
  on wasm32; copied records as owner results.
- **Workaround** Native default for owners; scalar accessors.

### 21. `match` on an integer is refused in K

- **Class** (b). **Lanes** api-small, model. Both commits.
- **Repro** `repro/21-integer-match.lsrk`:
  `K line 4: handle each variant explicitly with Type.Variant:`.
- **Workaround** A chain of `if`.

### 26. Recursion fails the Lean build gate

- **Class** (b). **Lanes** game-data, gpu-device. Both commits.
- **Rust** recursive descent over trees and schemas.
- **Repro** `repro/26-recursion-lean.lsrk`. `laser test` passes 1/1; the
  build gives `Lean certify gate failed on `26-recursion-lean` (3 residual
  site(s)): function 0 failed Lean cutpoint check, function 1 failed Lean
  cutpoint check`; `laser verify --lean` gives `[LEAN_RECURSIVE_OR_FORWARD_CALL]
  ... function `rc_skip` makes a direct recursive call (rejected fail-closed
  by Lean acyclic call checker)`.
- **Wanted** Bounded recursion with a decreasing measure, or the verify
  message in the build output.
- **Workaround** An explicit stack (`workarounds.md` 26).

### 27. No atomics

- **Class** (b). **Lanes** engine-api, gpu-device. Both commits.
- **Repro** `repro/27-atomic.lsrk`: `[LSR0101] ... unknown type `AtomicU64``,
  printed twice.
- **Workaround** None in K; the counter stays in the host.

### 28. The Pilot rejects `|` on bools that native code accepts

- **Class** (b). **Lanes** game-math. Both commits.
- **Repro** `repro/28-pilot-bool-or.lsrk`: `laser check` passes;
  `laser test` gives `pilot=Err("Trap(Unsupported(\"bool op BitOr\"))")` with
  both native arms returning true.
- **Workaround** `or`.

### 42. A constant cannot be computed by a function call

- **Class** (b), with a misleading message. **Lanes** game-math. Both
  commits.
- **Rust** `const` items computed by `const fn`.
- **Repro** `repro/42-const-call.lsrk`: `[LSR0114] Error line 4:1
  (221..256): invalid constant CC_SIZE. expression does not match the declared
  constant type`. The call returns the declared type.
- **Wanted** Constant evaluation of pure K calls, or a message that says
  calls are not allowed.
- **Workaround** Write the value, or compute it at start-up.

---

## Misleading or missing diagnostics

### 31. `edit a, b: T` makes only `a` editable

- **Lanes** (6) engine-core-eval, engine-small, grants, small-a,
  store-operation, store-small. Both commits.
- **Repro** `repro/31-grouped-edit.lsrk`.

```
  [LSR1003] Error line 4:2 (259..265): cannot `.set(...)` on read-only `in Slice`
  [LSR0107] Error line 9:2 (387..453): parameter mode mismatch for `b` of `ge_fill`: passed `InOut`, expected `In`
    hint: Pass parameter `b` using `In` mode.
```

- **Wanted** Apply `edit` to the whole group, or point at the declaration.
- **Workaround** `edit a: T, edit b: T`.

### 29. A field or parameter named with a C keyword passes `check` and fails in clang

- **Lanes** (4) base (parameter `signed`), contract-syntax-lead (`default`),
  js-admit and small-a (`short`). Both commits.
- **Repro** `repro/29-c-keyword-field.lsrk` (`default: u32`).

```
$ laser check 29-c-keyword-field.lsrk
check 29-c-keyword-field.lsrk: OK
$ laser test 29-c-keyword-field.lsrk
<stdin>:1300:14: error: expected member name or ';' after declaration specifiers
```

  Seen with `default`, `switch`, `case`, `int`, `char`, `float`, `double`,
  `long`, `short`, `signed`, `unsigned`, `void`, `static`, `struct`, `union`,
  `enum`, `typedef`, `register`, `auto`, `volatile`, `goto`, `do`, `sizeof`,
  `inline`, `restrict`, `bool`.
- **Wanted** Mangle emitted field and parameter names.
- **Workaround** A suffix.

### 35. `1e-9` is reported as an unknown identifier

- **Lanes** (3) color, sdui-wire, svg-parse. Both commits.
- **Repro** `repro/35-float-literal.lsrk`: `[LSR0105] ... type mismatch:
  expected `f64`, found `u32`` and `[LSR0102] ... unknown identifier `e``.
- **Wanted** Accept an exponent without a fraction, or say so.
- **Workaround** `1.0e-9`.

### 36. Loan errors: a view in a `let` holds its lock to the end of the block; hints are in Beam syntax

- **Lanes** (3) game-data, game-host, kernel-schema. Both commits.
- **Repro** `repro/36-loan-hint.lsrk`.

```
  [LSR1003] Error line 5:2 (321..327): aliasing conflict on `a`: cannot acquire Exclusive access while Shared lock (from 82..97) is active (Law 1)
    hint: Scope derived slice views inside a sub-block (`if true { let v = ... }`) or close the `with` lock block before mutating the owner.
```

  Line 4 is `let same=a.as_slice().eq_at(0, b"ab")`; its result is a bool.
- **Wanted** End a temporary view with its statement; write hints for K
  sources in K.
- **Workaround** Make the view in a call argument (`workarounds.md` 36).

### 30. `--wasm-ld-arg=VALUE` and unknown build flags are dropped without a message

- **Lanes** game-host, sdui-wire. Both commits.
- **Repro** `repro/30-wasm-ld-arg-ignored.lsrk`.

```
$ laser build 30-wasm-ld-arg-ignored.lsrk --target=wasm32 --lean --release -o $OUT/ld.wasm --wasm-ld-arg=-zstack-size=1048576 --no-such-flag
built 30-wasm-ld-arg-ignored (wasm32 freestanding, -O3, 829 bytes, ...)
stack bytes 65536
$ laser build ... -o $OUT/ld2.wasm --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576
stack bytes 1048576
```

- **Wanted** An error for an unrecognized option. With item 04 this turns a
  mistyped flag into memory corruption.

### 33. A file name with a hyphen or leading digit reaches C identifiers

- **Lanes** engine-core-lead, store-small. Both commits.
- **Repro** `repro/33-hyphen-file-name.lsrk` (a `const` byte string).
  `laser check` passes; `laser test` gives `<stdin>:1299:34: error: expected
  ';' after top level declarator` at `laser_rom_33-hyphen-file-name_ND_WORD`.
  The emitted header guard (`#ifndef LASER_MOD_05-SLICE-I64-EXPORT_H`) draws
  clang warnings. `--owner` and `--check-asm` builds refuse such a name with
  `native K build: expected a named .lsrk module and valid identifiers`.
- **Wanted** Escape the stem, or refuse it in every command.

### 43. `laser test --json` does not name the failing test

- **Lanes** model, engine-core-lead. Both commits.
- **Repro** `repro/43-test-json-names.lsrk`:
  `{"ok":false,"passed":1,"failed":1,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":798.774}`.
  The plain output names the test and each arm's result.
- **Wanted** The failing names and arm results in the JSON.

### 32. After a visibility edit the build reuses the cached object and omits the export

- **Lanes** crypto. Both commits.
- **Repro** `repro/32-cache-private.lsrk` then `repro/32-cache-exported.lsrk`,
  each copied to the same path and built with the same cache.

```
$ laser build $OUT/visibility.lsrk --lean --target=native64 --release --emit-abi $OUT/abi1 --static-lib $OUT/libvis1.a
built visibility (-O3, compiled, ...)
$ laser build $OUT/visibility.lsrk --lean --target=native64 --release --emit-abi $OUT/abi2 --static-lib $OUT/libvis2.a
built visibility (-O3, CAS HIT, ...)
abi2/visibility.h: uint32_t laser_vs_value(uint32_t x, uint32_t *out_ret);
nm -g libvis2.a: no text symbol
```

  With an empty cache the second file alone gives
  `0000000000000000 T _laser_vs_value`. The build reports success and writes
  an archive that does not match its header; the failure appears later as an
  undefined symbol at link time.
- **Wanted** Visibility and export attributes in the cache key.
- **Workaround** A fresh `LASER_CACHE_DIR`.

### 34. `==` on two slices passes `check` and fails in clang

- **Lanes** none; found in this triage. Both commits.
- **Repro** `repro/34-slice-equality.lsrk`: `error: invalid operands to
  binary expression ('LaserSliceU8' and 'LaserSliceU8')`.
- **Wanted** Reject it, or define it as byte equality (which would also give
  item 01 a direct spelling).

---

## Not compiler limits

### 41. Host toolchain

- **Lanes** (18 in all). `ar rcsD` rejected by the macOS `ar`: engine-small,
  game-data, game-spatial-music, game-store-lead, grants, kernel-schema,
  layout-unit, location, route, slice-painted-host, store-operation,
  text-tables. `ld64.lld` refusing the SDK's arm64e stubs: engine-small,
  game-spatial-music, grants, kernel-schema, location, route. Clang asking
  for a versioned `wasm-ld`: canvas-vector, engine-core-eval, game-input,
  scene, secrets, store-collection-api.
- **Repro** `repro/41-static-lib-ar.lsrk` with the system `ar` on `PATH`:
  `ar: illegal option -- D`, `ar rcsD failed (exit status: 1)`; with LLVM's
  `ar` the archive is written. The SDK and `wasm-ld` cases were not run here.
- **Request** An `--ar` option or `AR` variable, and no `D` flag when the
  archiver does not take it (`crates/laser-cli/src/build_cmd.rs` line 512).

### 40. Argument order, labels and indentation rules

- **Lanes** (9) color, crypto, store-reader (labelled arguments must follow
  declaration order: `[LSR0109] expected constructor field `left``); model,
  modules-small, motion-lead (`mixed indentation. Use one tab or two spaces
  per level throughout the file`, met when joining files); engine-core-lead,
  game-input, gpu-device (labels on every argument).
- **Repro** `repro/40-constructor-order.lsrk`,
  `repro/40-mixed-indentation.lsrk`. Both commits. These are language rules
  with clear messages. Punning (`f(edit s:, n:)`) already shortens labels.

### 37. A record cannot store a view

- **Lanes** (5) engine-api, game-data, game-spatial-music, game-store-lead,
  scene. Both commits. Law 1/2 makes views second-class by design.
- **Repro** `repro/37-stored-view.lsrk`: `[LSR1001] ... record `SvRun` field
  `text` stores a second-class view type (violates Law 1/2)` with the hint
  `Store a value `Span` cursor or `Handle[T]` instead of a view`; a field of
  type `Span` then gives `[LSR0101] unknown type `Span``.
- **Request** A hint that names a type that exists.
- **Workaround** Offsets in the record, bytes beside it (`workarounds.md`
  37).

### 39. A call cannot read a value it also passes as `edit`

- **Lanes** (4) filesystem, js-admit, markdown, route. Both commits.
- **Repro** `repro/39-edit-and-read.lsrk`: `[LSR1003] ... aliasing conflict
  on `c`: cannot acquire Shared access while Exclusive lock ... is active
  (Law 1)`.
- **Workaround** Read the scalar into a local before the call.

### 38. No panic or unwinding

- **Lanes** game-data. A refusal is returned as data (`workarounds.md` 38).
  The lane's probe called `panic_any`, which is item 02.

---

## Reported, not reproduced

- **Lean cutpoint failures without a standalone source.** kernel-schema (a
  nested `for` whose lower bound follows a cursor), model (a nested scan with
  an early exit), grants (`while true` with `break`; a `rows.tail(...)`
  argument inside a counted loop), location (a short-circuit `while`
  condition), markdown (`for i in END..<END+8`), js-value (a `u32` comparison
  before a counted loop). Reduced forms of each were written and build on
  both commits. crypto, scene and store-operation report large functions that
  pass after being split; their reports hold no source.
- **canvas-vector: LSR0010 names no source line.** Here the message was
  `K line 2: [LSR0010] mixing operator precedence classes requires explicit
  parentheses`.
- **layout-shapes: a `certify no_trap` claim lost on a checked widening
  add.** No standalone source; not attempted.
- **text-tables: `laser verify` prints success beside Pilot counterexamples.**
  No reproducer in the report; not attempted.
- **kernel-schema: LSR1002 when a helper returns a subslice of a constant.**
  Not attempted.
- **game-data: Lean cannot bound an index masked with 15.** The reduced form
  builds; the bounds check stays in the code
  (`[LEAN_NONLINEAR_OR_WRAP] bitwise/shift expression is non-linear`). Not a
  failure.
- **game-math: a differential failure in `acos`; base: failures in a
  generated ordering test.** Both depend on lane sources that are not in the
  reports. They are consistent with items 03 and 05.
- **js-admit and route: Pilot runs of 811 MB and of more than five minutes.**
  Item 13 reproduces the growth in time; memory was not measured.

## Limits found during triage that no lane had reported

Item 34 (slice `==`), the same-type duplicate constant of item 07, `Pool` on
wasm32 in item 09, and the forms of item 01 beyond a parameter needle. Item 08
was found here and then reported independently by one lane.
