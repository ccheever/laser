# Laser K compiler requests from the Exact3 port

## Status on compiler 9d7587d8

[observed] Each number selects the files with that prefix in [repro/](repro/).
**Fixed** means the reported fault is absent, including cases where the compiler
now rejects an invalid program. **Changed** means part of the request remains.
**Open** includes language rules that still require a different spelling in K.
The evidence column quotes output fragments. A passing three-arm test compares
native -O3, ASan/UBSan and Pilot. Wasm results come from separate builds and calls.

| # | Request | Status and evidence |
|---|---|---|
| 01 | Compare a variable needle with `eq_at` | **Fixed**. `01-needle-nonliteral.lsrk` gives `"passed":1,"failed":0`. The mixed file gives `[LSR0105] eq_at needle must be a byte slice` and `[LSR0106] expected eq_at(offset, needle) with two positional inputs`. Guard short windows. |
| 02 | Diagnose missing callees | **Fixed**. ``[LSR0102] unknown K function `close` `` and ``[LSR0107] unknown method `starts_with` for this receiver``. |
| 03 | Round constant and literal arithmetic at `f32` precision | **Fixed**. `"passed":4,"failed":0`. Wasm gives `laser_test_fc_const status 0 result 1` and `laser_test_fc_literal status 0 result 1`. |
| 04 | Protect the wasm stack | **Fixed**. `stack frame size (65552) exceeds limit (65536) in 'laser_sf_probe'`. The layout override gives `wasm32 requires --stack-first to protect static data`. |
| 05 | Preserve signed slice elements and type arena bindings | **Changed**. `uint32_t laser_sk_first(LaserSliceI64 s, int64_t *out_ret);` and `status=0 first=-5 expected=-5`. The arena header takes `LaserArena * rows`. Rust has `// C only. No Rust ABI for ab_refresh.` Wasm says `Wasm Arena, Pool and Handle values must stay inside a call.` |
| 06 | Enforce the same arena byte budget | **Fixed**. ``pilot=Ok(1500) arm1=`test_ab_1500 0 1500` arm2=`test_ab_1500 0 1500` ``. All five counts agree. Boolean assertions give `5/5 passed`. |
| 07 | Reject duplicate names | **Fixed**. ``[LSR0102] duplicate constant `DC_UNIT` `` and ``[LSR0102] duplicate function `dp_pick` ``. Both checks identify line 2 as the first declaration. |
| 08 | Terminate on a keyword field | **Fixed**. ``[LSR0002] expected field name; found `out` ``. Exit 2 under a six-second, 1 GiB bound. |
| 09 | Use internal arenas and pools on wasm32 | **Fixed**. Native builds both. Calling both operations in one three-arm test gives `"passed":1,"failed":0`. Wasm gives `laser_ar_grow status 0 result 1` and `laser_po_keep status 0 result 1`. |
| 10 | Share records and import library code | **Changed**. Float fields give `built 2 modules` and `laser_test_md_point status 0 result 1`. A shared `f32`, `f64` record passed to a third module works on both targets. A public `bool` field gets `public record fields require a fixed-width integer, f32 or f64`. K `use std.sha256` gets `K line 2: unexpected token in K`. |
| 11 | Build loops with computed bounds | **Fixed**. Both bound files give `7/7 CheckIr sites approved by Lean`, the index file `LEAN 3/3`. The `count+1` build succeeds with `1/4 CheckIr sites approved by Lean, 3 residual`. |
| 12 | Lend initialized bytes of a local arena | **Fixed**. Both read and edit tests give `"passed":1,"failed":0`. Wasm gives `laser_test_al_view status 0 result 1` and `laser_test_mut status 0 result 1`. A borrowed parameter is outside this case and gets `[LSR1003] as_slice requires a local owner of type Arena[u8]`. |
| 13 | Raise Pilot fuel and avoid repeated slice copies | **Fixed**. Default `"fuel_exhausted":1`. With `--pilot-fuel 200000000`, `"passed":1,"failed":0,"pilot_fuel":200000000,"fuel_exhausted":0`. Slice test `"elapsed_ms":269.675`. Both native builds pass. Wasm gives `laser_test_pf_large status 0 result 1` and, with a larger stack, `laser_test_pc_probe status 0 result 1`. |
| 14 | Carry data in a sum | **Changed**. `check 14-sum-payload.lsrk: OK`. A private `i32` case with a match passes on all arms and wasm. A `u32` case gets `K line 2: expected a variant name or Variant(field: i32)`. |
| 15 | Pass a function as a parameter | **Open**. ``[LSR0005] expected type; found `fn` ``. |
| 16 | Declare a trait or generic record | **Open**. Both give `K line 2: expected fn or pub fn`. |
| 17 | Call a host function | **Open**. `extern` gives `K line 2: expected fn or pub fn`. The assembly probe gives `native K build: K line 3: expected a named register or shift below 64, got #0x80`. |
| 18 | Store arrays in records and owners, use typed rows | **Changed**. Record arrays and nested record slices each give `"passed":1,"failed":0` and build on both targets. Wasm gives `laser_test_ra_pairs status 0 result 1` and `laser_test_rs_ok status 0 result 1`. Fields get `expected one typed field per line` or `invalid or duplicate owner field`. `[LSR0102] FixedArray[T, N] requires positive integer length N <= 1048576`. |
| 19 | Link checked `u64` multiplication | **Fixed**. `built 19-u64-multiply-wasm32 (wasm32 freestanding, -O3, 945 bytes`. `laser_mu_product status 0 result 63n` for 7 × 9. Maximum times two returns a nonzero status. |
| 20 | Call for effects | **Changed**. A `unit` statement gives `"passed":1,"failed":0`. Discarding the original `bool` gives `[LSR0105] a call statement must return unit`. |
| 21 | Match an integer | **Open**. `K line 4: handle each variant explicitly with Type.Variant: or Type.Variant(name):` |
| 22 | Assign `o.inner.x` | **Fixed**. `"passed":1,"failed":0` and `laser_test_ns_assign status 0 result 1`. |
| 23 | Shift `u64` by `8*i` with `i: u32` | **Fixed**. `"passed":1,"failed":0` and `laser_test_sh_byte status 0 result 1`. |
| 24 | Supply scalar operations on both targets | **Changed**. `laser_test_fm_mod status 0 result 1`. Floor, truncation and both population counts pass on all arms and wasm. ``[LSR0102] unknown K function `u32_to_f32` ``. |
| 25 | Select an owner target and return a record | **Open**. Both targets with `--owner` give `--target requires check, verify, build or native test on a source file`. `native K build: only scalars and private messages may cross a persistent owner boundary`. |
| 26 | Certify recursive traversal | **Open**. `"passed":1,"failed":0`, then `Lean cannot check this recursive call.` Wasm gives `error: wasm32 Lean certify gate failed (0/3 sites Lean-certified)`. |
| 27 | Share an atomic counter | **Open**. ``[LSR0101] unknown type `AtomicU64` ``. |
| 28 | Evaluate boolean bitwise OR in Pilot | **Fixed**. `"passed":1,"failed":0` and `laser_test_bo_either status 0 result 1`. |
| 29 | Emit a C keyword as a field | **Fixed**. `"passed":1,"failed":0` and `laser_test_kw_field status 0 result 1`. Constructing and reading `default` also passes natively and on wasm32. |
| 30 | Honor linker arguments and reject unknown flags | **Fixed**. ``unknown or incomplete wasm32 build argument `--no-such-flag` ``. Both argument spellings give `stack bytes 1048576`. |
| 31 | Explain grouped `edit` permissions | **Fixed**. ``cannot write to read-only slice parameter `b` `` with ``If mutation is intended, declare `edit b`. Each parameter needs its own edit.`` |
| 32 | Invalidate private objects on export | **Fixed**. The second build gives `built visibility (-O3, compiled,`. Both warm and fresh archives give `0000000000000000 T laser_vs_value`. |
| 33 | Escape a file stem in generated C | **Fixed**. `"passed":1,"failed":0` and `laser_test_nd_const status 0 result 1`. Ordinary native and wasm builds pass. Owner and assembly paths still require identifier stems. |
| 34 | Diagnose slice equality before Clang | **Fixed**. ``[LSR0105] operator Eq cannot combine `Slice[u8]` and `Slice[u8]` ``. |
| 35 | Explain the exponent in `1e-9` | **Fixed**. `a number cannot touch a name. Write a decimal point before an exponent (for example 1.0e-9), or separate the statements`. |
| 36 | End a temporary view after comparison | **Fixed**. `check 36-loan-hint.lsrk: OK` and `laser_test_ln_loan status 0 result 1`. |
| 37 | Give usable guidance for stored views | **Fixed**. `Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.` The second declaration still gets ``[LSR0101] unknown type `Span` ``. |
| 38 | Raise a panic | **Open**. ``[LSR0102] unknown K function `panic_any` ``. |
| 39 | Read a field while passing its record as `edit` | **Open**. ``aliasing conflict on `c`: cannot acquire Shared access while Exclusive lock (from 176..209) is active (Law 1)``. The hint recommends a local. |
| 40 | Reorder labels or mix indentation | **Open**. ``[LSR0109] expected constructor field `left` `` and `mixed indentation. Use one tab or two spaces per level throughout the file`. |
| 41 | Archive with the system `ar` | **Fixed** on Ubuntu. `built 41-static-lib-ar` and `0000000000000000 T laser_sl_id` with `/usr/bin` first. macOS archiver and SDK cases untested. |
| 42 | Evaluate a function in a constant | **Open**. `[LSR0114] invalid constant CC_SIZE. expression does not match the declared constant type`. |
| 43 | Name failed tests in JSON | **Fixed**. `"failures":[{"test":"test_jf_fails","pilot":"Ok(0)","native-o3":"test_jf_fails 0 0","native-asan-ubsan":"test_jf_fails 0 0"`. The false test fails by design. |
| 44 | Check invariants under a dynamic `while` | **Fixed**. `laser_test_loop status 0 result 1`. Tightening `i<2` to `i<1` gives `while loop invariant failed` in Pilot only. The native arms report ``arm1=`test_loop 0 1` arm2=`test_loop 0 1` ``. |
| 45 | Keep simultaneous compiler row tests separate | **Fixed**. `test row_tests::initialized_rows_keep_stride_and_writes ... ok` and `test tests::natural_rows_widen_stored_and_literal_floats ... ok` in one two-thread run. |

## Reproduce the results

[observed] Ubuntu x86-64, Clang 21.1.8, LLD 22.1.6, Node 24.18.0 and the
matching Lean checker. The checkout's compiler sources match the pin.
Use a fresh output directory per input. Run from `repro/`, with `laser` on
`PATH`, `LASER_LEAN_CHECK` set and `STD` pointing at the repository's `std/`.

```sh
laser check "$file"
laser test "$file" --json
laser build "$file" --target=native64 --release --lean --emit-abi "$OUT"
laser check "$file" --target=wasm32
laser build "$file" --target=wasm32 --release -o "$OUT/a.wasm"
```

The table uses diagnostics from these commands even when a refusal stops
execution before any arm runs. Some files have no zero-argument test.
For wasm calls instantiate the module in Node, grow memory by one page and
pass the old byte length as the last argument for the result. For a boolean,
check status zero and read one byte there. A successful build alone says
nothing about the returned value.

### Reading the controls

- **01**. In `01-needle-forms.lsrk`, remove the three helpers and tests for
  `undefined`, `number` and `missing` to run the well-typed calls. Eight
  comparisons pass. The remaining two expect false outside the available
  window. All arms trap instead, including `slice.take(20) out of bounds (len=1)`.
  Test `off<=s.len` and `word.len<=s.len-off` before comparing when a short
  window should return false.
- **04 and 30**. Build `04-wasm-stack-frame.lsrk` with
  `--wasm-ld-arg=-zstack-size=131072 --wasm-ld-arg=--initial-memory=196608`.
  `node 04-wasm-stack-driver.js "$OUT/a.wasm"` prints
  `status 0 result 49 bytes changed below the stack 0`. With just the stack
  flag the driver's output pointer at `__heap_base` equals the end of memory
  (131072) and the call traps. The refused flag is `--wasm-ld-arg --no-stack-first`.
  For 30 compare `--wasm-ld-arg=-zstack-size=1048576` with
  `--wasm-ld-arg -z --wasm-ld-arg stack-size=1048576` using
  `__stack_high.value-__stack_low.value`. Append `--no-such-flag` separately.
- **05**. Build `05-slice-i64-export.lsrk`. Compiling `05-slice-i64-driver.c`
  against the generated C gets `passing 'LaserSliceU8' to parameter of incompatible type 'LaserSliceI64'`.
  In a copy replace `LaserSliceU8` with `LaserSliceI64` and `const uint8_t`
  with `const int64_t`. Link with `clang -I "$OUT" driver.c "$OUT/05-slice-i64-export.c" -o "$OUT/driver"`.
  For `05-arena-binding.lsrk` inspect both the header and the Rust file.
- **06**. The tests return counts, so the harness prints `0/5 passed`.
  Compare the three values in plain `laser test` output or change each result
  type to `bool` and each test body to `return ab_count(n)==n` using its
  budget of 8, 100, 1024, 1500 or 5000.
- **08**. Copy `08-keyword-field-hang.lsrk.txt` to a scratch `.lsrk`.
  Use `timeout 6 prlimit --as=1073741824 -- laser check "$file"`.
- **09 and 12**. The two exports have no tests. Join their files and append
  `pub fn test_both() -> bool:` with body `return ar_grow() and po_keep()`.
  In the edit variant of `12-arena-slice-view.lsrk`, after the push bind
  `let w=a.as_mut_slice()`, set `w[0]=3` and return `w[0]==3`.
  `12-borrowed-arena.lsrk` checks the owner restriction.
- **10**. Run `10-modules/app.lsrk`, `10-record-call/app.lsrk` and
  `10-records/app.lsrk` as entries. Each passes 1/1. The third constructs
  a point locally. For the cross-module call use the second graph with fields
  `x: f32` and `y: f64`, pass a point with values 1.0 and 2.0, and read `p.x`
  in the provider. This gives `built 3 modules` and `laser_test_read status 0 result 1`.
  `check 10-type-only.lsrk: OK`. Add `--std-dir "$STD"` for both SHA files.
  Beam `10-std-import-target.lsr` gives `LEAN 123/123` on wasm32.
  In a file named `app.lsrk`, `from "std:fmt_bytes" import to_lower_ascii`
  works on both targets. `from "std:sha256" import sha256_digest` gets
  `unknown bundled K module. Expected "std:fmt_bytes"`.
- **13**. Run `laser test 13-pilot-fuel.lsrk --pilot-fuel 200000000 --json`.
  The slice test makes 2,048 calls over 2 MiB. With the matching checker,
  2f0700f0 gives `"elapsed_ms":75112.924` on the same file. These are single
  runs. Wasm requires `--wasm-ld-arg=-zstack-size=4194304` here because of
  `stack frame size (2097152) exceeds limit (65536)`. Pilot fuel has no
  effect on that limit.
- **14, 18 and 29**. The declarations alone exercise parsing and emission.
  Additional tests match `SpAvailable.Definite(7)` and compare its binding to
  7, store `RaPair(left: 1, right: 3)` at `v[1]` and check `v[1].right==3`,
  and construct `KwVocab(default: 7)` and check `r.default==7`.
  `18-record-slice.lsrk` builds both functions with `LEAN 3/3`. Its boolean
  test returns true without calling them. Replacing 4 with 513 in the pair
  array gives `[LSR1003] local record arrays exceed 4096 bytes in this function (4104 requested, 4096 left)`.
- **17, 25 and 33**. Add `--check-asm` for `n17_host_call_asm.lsrk`.
  Use `--owner OrHolder` for `n25_owner_record_result.lsrk` and
  `--owner OwSnapshot` for `25-owner-target.lsrk`. With no target, the latter
  and `33-hyphen-file-name.lsrk` with `--check-asm` give
  `native K build: expected a named .lsrk module and valid identifiers`.
  Copying the owner to `holder.lsrk` gives `built holder owner OwSnapshot`
  by default. Both explicit targets still fail.
- **24**. In addition to `24-fmod-wasm32.lsrk` run `SOURCE` from
  `crates/laser-cli/tests/outcomes/numbers.rs`. `laser_test_numbers status 0 result 1`
  covers `f64_floor`, `f64_trunc`, `popcnt32` and `popcnt64`. The conversion
  `f64_to_f32(u32_to_f64(a))` builds. See `24-cast.lsrk` for the direct call.
- **32 and 41**. Build with `--static-lib "$OUT/lib.a"` and use `nm -g`.
  For 32 copy `32-cache-private.lsrk` then `32-cache-exported.lsrk` to the
  same `visibility.lsrk`, holding `LASER_CACHE_DIR` fixed. Compare the
  second header and archive against an empty-cache build of the export.
- **44**. Run `44-dynamic-loop.lsrk` with both invariant bounds. The wasm
  test returns true for both. Invariants serve as proof inputs and Pilot
  assertions. See [LLP 0041](../../../llp/0041-before-parallel-ports.research.md#invariants-on-dynamic-loops).
- **45**. From the repository root run
  `cargo test -p laser-emit-c --lib -- --test-threads=2 initialized_rows_keep_stride_and_writes natural_rows_widen_stored_and_literal_floats`.
  The tests use `laser-editable-rows-` and `laser-rows-` respectively.
