# Laser K compiler requests from the Exact3 port

[Open requests by cost](#still-open-most-wanted-first) · [Commands](#reproduce-the-results) · [Additional cases](#additional-requests) · [Workarounds](workarounds.md)

## Status on compiler 91ed8193

[observed] Compiler `91ed8193ec878057442a32463ff2c33e4a7b57be` with its matching
Lean checker. **29 fixed, 52 still open**, including partly fixed cases.
The new request is [81](#81-specify-the-width-of-slice-indices-and-extents).
All open and partly fixed cases were checked on this pin. The 26
original fixed rows retain the evidence from `9d7587d8`. The three
additional fixes are [46](#46-keep-high-and-guarded-products-in-freestanding-wasm32),
[47](#47-give-the-storage-test-a-consistent-stack-export) and
[80](#80-prove-unsigned-widening).

[observed] The item numbers identify the inputs in [repro/](repro/) or the linked port directory.
**Fixed** means the reported fault is absent, including cases where the compiler
now rejects an invalid program. **Changed** means part of the request remains.
**Open** includes language rules that still require a different spelling in K.
Diagnostics pair the code with the message, omitting location and severity
where space is tight. A passing three-arm test compares
native -O3, ASan/UBSan and Pilot. Wasm results come from separate builds and calls.

| # | Request | Status and evidence |
|---|---|---|
| 01 | Compare a variable needle with `eq_at` | **Fixed**. `01-needle-nonliteral.lsrk` gives `"passed":1,"failed":0`. The mixed file gives `[LSR0105] eq_at needle must be a byte slice` and `[LSR0106] expected eq_at(offset, needle) with two positional inputs`. Guard short windows. |
| 02 | Diagnose missing callees | **Fixed**. ``[LSR0102] unknown K function `close` `` and ``[LSR0107] unknown method `starts_with` for this receiver``. |
| 03 | Round constant and literal arithmetic at `f32` precision | **Fixed**. `"passed":4,"failed":0`. Wasm gives `laser_test_fc_const status 0 result 1` and `laser_test_fc_literal status 0 result 1`. |
| 04 | Protect the wasm stack | **Fixed**. `stack frame size (65552) exceeds limit (65536) in 'laser_sf_probe'`. The layout override gives `wasm32 requires --stack-first to protect static data`. |
| 05 | Preserve signed slice elements and type arena bindings | **Changed**. `uint32_t laser_sk_first(LaserSliceI64 s, int64_t *out_ret);` and `status=0 first=-5 expected=-5`. The native [owner](repro/n25_signed_owner.lsrk) also reads and writes signed slices, including `i64::MIN`. The arena header takes `LaserArena * rows`. Rust has `// C only. No Rust ABI for ab_refresh.` Wasm says `Wasm Arena, Pool and Handle values must stay inside a call.` |
| 06 | Enforce the same arena byte budget | **Fixed**. ``pilot=Ok(1500) arm1=`test_ab_1500 0 1500` arm2=`test_ab_1500 0 1500` ``. All five counts agree. Boolean assertions give `5/5 passed`. |
| 07 | Reject duplicate names | **Fixed**. ``[LSR0102] duplicate constant `DC_UNIT` `` and ``[LSR0102] duplicate function `dp_pick` ``. Both checks identify line 2 as the first declaration. |
| 08 | Terminate on a keyword field | **Fixed**. ``[LSR0002] expected field name; found `out` ``. Exit 2 under a six-second, 1 GiB bound. |
| 09 | Use internal arenas and pools on wasm32 | **Fixed**. Native builds both. Calling both operations in one three-arm test gives `"passed":1,"failed":0`. Wasm gives `laser_ar_grow status 0 result 1` and `laser_po_keep status 0 result 1`. |
| 10 | Share records and import library code | **Changed**. Float fields give `built 2 modules` and `laser_test_md_point status 0 result 1`. A shared `f32`, `f64` record passed to a third module works on both targets. A public `bool` field gets `public record fields require a fixed-width integer, f32 or f64`. K `use std.sha256` gets `K line 2: unexpected token in K`. |
| 11 | Build loops with computed bounds | **Fixed**. Both bound files give `7/7 CheckIr sites approved by Lean`, the index file `LEAN 3/3`. The `count+1` build succeeds with `1/4 CheckIr sites approved by Lean, 3 residual`. |
| 12 | Lend initialized bytes of a local arena | **Fixed**. Both read and edit tests give `"passed":1,"failed":0`. Wasm gives `laser_test_al_view status 0 result 1` and `laser_test_mut status 0 result 1`. A borrowed parameter is outside this case and gets `[LSR1003] as_slice requires a local owner of type Arena[u8]`. |
| 13 | Raise Pilot fuel and avoid repeated slice copies | **Fixed**. Default `"fuel_exhausted":1`. With `--pilot-fuel 200000000`, `"passed":1,"failed":0,"pilot_fuel":200000000,"fuel_exhausted":0`. Slice test `"elapsed_ms":269.675`. Both native builds pass. Wasm gives `laser_test_pf_large status 0 result 1` and, with a larger stack, `laser_test_pc_probe status 0 result 1`. |
| 14 | Carry data in a sum | **Changed**. `check 14-sum-payload.lsrk: OK`. A private `i32` case with a match passes on all arms and wasm. This tests no public ABI. The `u32` case in `14-unsigned-payload.lsrk` gets `K line 2: expected a variant name or Variant(field: i32)`. |
| 15 | Pass a function as a parameter | **Open**. ``[LSR0005] expected type; found `fn` ``. |
| 16 | Declare a trait or generic record | **Open**. Both give `K line 2: expected fn or pub fn`. |
| 17 | Call a host function | **Open**. `extern` gives `K line 2: expected fn or pub fn`. The assembly probe gives `native K build: K line 3: expected a named register or shift below 64, got #0x80`. |
| 18 | Store arrays in records and owners, use typed rows | **Changed**. Both targets build the [private record](repro/18-array-record-field.lsrk) and [owner declaration](repro/18-array-owner-field.lsrk) as standalone files. `built queue owner AfQueue` with the native owner interface. Local nested rows still get `[LSR1003] local record arrays require flat numeric fields`. `[LSR0102] FixedArray[T, N] requires positive integer length N <= 1048576`. |
| 19 | Link checked `u64` multiplication | **Fixed**. `built 19-u64-multiply-wasm32 (wasm32 freestanding, -O3, 945 bytes`. `laser_mu_product status 0 result 63n` for 7 × 9. Maximum times two returns a nonzero status. |
| 20 | Call for effects | **Changed**. `20-unit-call.lsrk` gives `"passed":1,"failed":0`. Discarding the original `bool` gives `[LSR0105] a call statement must return unit`. |
| 21 | Match an integer | **Open**. `K line 4: handle each variant explicitly with Type.Variant: or Type.Variant(name):` |
| 22 | Assign `o.inner.x` | **Fixed**. `"passed":1,"failed":0` and `laser_test_ns_assign status 0 result 1`. |
| 23 | Shift `u64` by `8*i` with `i: u32` | **Changed**. `"passed":1,"failed":0` and `laser_test_sh_byte status 0 result 1`. The masked count gives ``[LSR0105] binary operands have different integer types: `u64` and `u32` ``. |
| 24 | Supply scalar operations on both targets | **Changed**. `laser_test_fm_mod status 0 result 1`. Floor, truncation and both population counts pass on all arms and wasm. ``[LSR0102] unknown K function `u32_to_f32` ``. |
| 25 | Select an owner target and return a record | **Open**. Both targets with `--owner` give `--target requires check, verify, build or native test on a source file`. `native K build: only scalars and private messages may cross a persistent owner boundary`. |
| 26 | Certify recursive traversal | **Open**. `"passed":1,"failed":0`, then `Lean cannot check this recursive call.` Wasm gives `error: wasm32 Lean certify gate failed (0/3 sites Lean-certified)`. |
| 27 | Share an atomic counter | **Open**. ``[LSR0101] unknown type `AtomicU64` ``. |
| 28 | Evaluate boolean bitwise OR in Pilot | **Fixed**. `"passed":1,"failed":0` and `laser_test_bo_either status 0 result 1`. |
| 29 | Emit a C keyword as a field | **Fixed**. `"passed":1,"failed":0` and `laser_test_kw_field status 0 result 1`. Constructing and reading `default` passes. With `signed,short: i32` parameters, `laser_test_params status 0 result 1`. |
| 30 | Honor linker arguments and reject unknown flags | **Fixed**. ``unknown or incomplete wasm32 build argument `--no-such-flag` ``. Both argument spellings give `stack bytes 1048576`. |
| 31 | Explain grouped `edit` permissions | **Fixed**. ``cannot write to read-only slice parameter `b` `` with ``If mutation is intended, declare `edit b`. Each parameter needs its own edit.`` |
| 32 | Invalidate private objects on export | **Fixed**. The second build gives `built visibility (-O3, compiled,`. Both warm and fresh archives give `0000000000000000 T laser_vs_value`. |
| 33 | Escape a file stem in generated C | **Fixed**. `"passed":1,"failed":0` and `laser_test_nd_const status 0 result 1`. Ordinary native and wasm builds pass. Owner and assembly paths still require identifier stems. |
| 34 | Diagnose slice equality before Clang | **Fixed**. ``[LSR0105] operator Eq cannot combine `Slice[u8]` and `Slice[u8]` ``. |
| 35 | Explain the exponent in `1e-9` | **Fixed**. `a number cannot touch a name. Write a decimal point before an exponent (for example 1.0e-9), or separate the statements`. |
| 36 | End a temporary view after comparison | **Changed**. `check 36-loan-hint.lsrk: OK` and `laser_test_ln_loan status 0 result 1`. A named slice gives ``aliasing conflict on `buf`: cannot acquire Exclusive access while Shared lock (from 50..64) is active (Law 1)``. |
| 37 | Give usable guidance for stored views | **Fixed**. `Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.` The second declaration still gets ``[LSR0101] unknown type `Span` ``. |
| 38 | Raise a panic | **Open**. `38-panic.lsrk` gives ``[LSR0102] unknown K function `panic_any` ``. |
| 39 | Read a field while passing its record as `edit` | **Open**. ``aliasing conflict on `c`: cannot acquire Shared access while Exclusive lock (from 176..209) is active (Law 1)``. The hint recommends a local. |
| 40 | Reorder labels or mix indentation | **Open**. ``[LSR0109] expected constructor field `left` `` and `mixed indentation. Use one tab or two spaces per level throughout the file`. |
| 41 | Archive with the system `ar` | **Fixed** on Ubuntu. `built 41-static-lib-ar` and `0000000000000000 T laser_sl_id` with `/usr/bin` first. macOS archiver and SDK cases untested. |
| 42 | Evaluate a function in a constant | **Open**. `[LSR0114] invalid constant CC_SIZE. expression does not match the declared constant type`. |
| 43 | Name failed tests in JSON | **Fixed**. `"failures":[{"test":"test_jf_fails","pilot":"Ok(0)","native-o3":"test_jf_fails 0 0","native-asan-ubsan":"test_jf_fails 0 0"`. The false test fails by design. |
| 44 | Check invariants under a dynamic `while` | **Fixed**. `laser_test_loop status 0 result 1`. Tightening `i<2` to `i<1` gives `while loop invariant failed` in Pilot only. The native arms report ``arm1=`test_loop 0 1` arm2=`test_loop 0 1` ``. |
| 45 | Keep simultaneous compiler row tests separate | **Fixed**. `test row_tests::initialized_rows_keep_stride_and_writes ... ok` and `test tests::natural_rows_widen_stored_and_literal_floats ... ok` in one two-thread run. |

## Still open, most wanted first

[observed] Of 45 original items, 26 are fixed, 11 open and 8 changed
with work remaining. Of 36 additional requests, 3 are fixed and 33 open.
The table ranks all 52 that still need work.

[inferred] Rank by port directories with evidence of a workaround, then
by reporting lanes, then by item number. A directory can count for more
than one request. The ranking measures how widely the work is spread.
It gives no weight to runtime cost or severity. For example,
48 has a failing reproducer and no counted workaround.

[observed] The snapshot is `0b618a2e6ede2e55b9b25c1b32ce206ef04ee04f`.
The [directory counts](#directory-counts) give the inputs to each total.
**Ports** counts a report together with the indicated source or build
pattern in that directory. **Lanes** counts distinct lanes naming the
problem or adaptation in their records, even without a matching pattern.
A report can cover a broader problem than the failing example, including
forms that now compile. These are estimates of work carried in the tree.
A source match alone cannot establish why the code has that shape.

| Rank | Request | Ports | Lanes | Workaround counted |
|---:|---|---:|---:|---|
| 1 | **10** Share more record types and signatures | 137 | 214 | Joined sources, vendored K and either a `bool` or named field type, an arena input or a named type beside `edit` or `requires`. |
| 2 | **15** Accept function parameters | 123 | 149 | Explicit dispatch, callbacks, visitors, closures, hooks, handlers, predicates, calls, sinks or tokens named in K. |
| 3 | **17** Call the host | 119 | 118 | K names for requests, replies, commands, actions, completions, resumptions or host operations. |
| 4 | **49** Certify several loops together | 108 | 98 | A reported split, helper, move, unrolling or flattening near a Lean refusal, with multiple functions and a loop in K. |
| 5 | **16** Support traits and generics | 72 | 68 | Specializations with tag, kind, type ID, operation, token, payload, handle or action fields. |
| 6 | **26** Prove recursion | 32 | 31 | K uses stacks, frames, depth, cursors or parent links. |
| 7 | **38** Propagate panics | 30 | 27 | Host code raises, catches or resumes a panic, including in the oracle. |
| 8 | **14** Generalize sum payloads | 29 | 29 | Tag, kind, variant or operation fields or tag helpers. |
| 9 | **25** Build portable owners | 28 | 36 | A K `owner` plus a separate `--owner` invocation in a script. |
| 10 | **36** End named loans at last use | 27 | 27 | Shorter scopes or views via `if true`, `as_slice`, `take` or `tail`. |
| 11 | **53** Parse shifts in comparisons | 19 | 18 | Parenthesized shifts or masks before comparisons. |
| 12 | **40** Accept reordered labels or mixed indentation | 18 | 35 | Scripts expand tabs or K supplies ordered labels after a reported ordering problem. |
| 13 | **60** Add 128-bit arithmetic | 17 | 17 | Narrower `u64` or `i64` arithmetic for wide values, including limb pairs. |
| 14 | **27** Provide atomic access | 15 | 15 | Rust atomic types, imports or `fetch_add` in the host or oracle. |
| 15 | **51** Allow rooted slice results | 13 | 13 | Return or reuse positions and lengths, or reconstruct views with `tail` or `take`. |
| 16 | **78** Admit test-only root imports | 13 | 13 | Tooling handles `from … import` lines where the report identifies unused imports. |
| 17 | **18** Support larger and nested local rows | 13 | 12 | Scalar buffers, named rectangles or slab views in ports reporting fixed-array or typed-row limits. |
| 18 | **05** Bind exported arenas | 11 | 10 | Slice interfaces in ports that identify the arena ABI restriction. |
| 19 | **23** Type masked shift counts | 9 | 14 | A local arithmetic or bitwise result used as the shift count on the next line. |
| 20 | **39** Read before taking an edit loan | 8 | 9 | Field copied to a local on the line before an `edit` call. |
| 21 | **52** Allow loop-local arenas | 8 | 8 | Ports reporting allocation moved out of a loop or into a helper retain `arena_new`. |
| 22 | **57** Rebind views | 8 | 8 | Offsets, lengths or fresh views. |
| 23 | **20** Discard non-unit calls | 7 | 10 | `let _=f(…)` with a local declaration of `f` returning a non-unit type. |
| 24 | **42** Evaluate constant calls | 7 | 8 | Separate numeric constants in place of computation at declaration. |
| 25 | **50** Print a build revision | 7 | 7 | Scripts record a pin, revision or compiler hash separately. |
| 26 | **54** Add compound multiply and divide | 7 | 7 | Explicit `x=x*y` or `x=x/y`. |
| 27 | **55** Use literal receivers | 7 | 7 | Byte literals bound with `let` or `const`. |
| 28 | **72** Store callables | 6 | 6 | Slots, tags, tokens, requests, dispatch or callback handlers. |
| 29 | **79** Diagnose `elif` | 5 | 5 | Nested, successive or `else if` branches. |
| 30 | **56** Infer cast operand widths | 4 | 10 | Typed wide or negative bindings separate from the conversion. |
| 31 | **70** Allow computed row writes | 4 | 4 | Simple index and bound value in a field assignment. |
| 32 | **58** Saturate to `u32` | 4 | 3 | Signed or wider saturation or an explicit maximum. |
| 33 | **61** Admit `u16` slices | 2 | 2 | Wider or byte elements for code units. |
| 34 | **63** Explain signed shifts | 2 | 2 | Unsigned conversions or explicit arithmetic shifts. |
| 35 | **64** Export nested sums | 2 | 2 | Numeric kind, tag or axis at the boundary. |
| 36 | **59** Lower repeated row copies | 1 | 4 | Build scripts enable `-mbulk-memory`. |
| 37 | **24** Convert `u32` to `f32` | 1 | 1 | `f64_to_f32(u32_to_f64(…))`. |
| 38 | **62** Support conditional initializers | 1 | 1 | Mutable initialization followed by `if`. |
| 39 | **65** Model weak handles | 1 | 1 | Explicit handle, upgrade or token operations. |
| 40 | **66** Format floating point | 1 | 1 | Decimal digit or formatting routines in K. |
| 41 | **67** Read a header in a contract | 1 | 1 | Element zero read in the body. |
| 42 | **68** Share an observation counter | 1 | 1 | Per-call `msg[9]` and host accumulation. |
| 43 | **69** Return an element by reference | 1 | 1 | Index the original storage at use. |
| 44 | **71** Edit a nested field | 1 | 1 | Copy, edit and commit the result. |
| 45 | **73** Preserve compound length guards | 1 | 1 | Separate length branch. |
| 46 | **74** Prove masked indices | 1 | 1 | Compute the ASCII digit arithmetically with `digit+%87`. |
| 47 | **75** Lend a fixed prefix directly | 1 | 1 | `as_mut_slice().take_mut(…)`. |
| 48 | **76** Propagate failure | 1 | 1 | A precondition or explicit push check. |
| 49 | **77** Allow multi-line constructors | 1 | 1 | Multi-field construction on one line. |
| 50 | **81** Specify guarded wide indices | 0 | 1 | The archive report names the wide loan. The failing probe is outside the production count. |
| 51 | **21** Match integers | 0 | 0 | No report attributes a chain of comparisons to this restriction. |
| 52 | **48** Track a saved index | 0 | 0 | The function with many parameters retains checks. No source workaround in the reports. |

## Reproduce the results

[observed] Ubuntu x86-64, Clang 21.1.8, LLD 22.1.6, Node 24.18.0 and the
matching Lean checker. For compiler tests use the compiler checkout at
`91ed8193`. The count above uses the separate port revision.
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
  In a copy under `$OUT` replace `LaserSliceU8` with `LaserSliceI64` and `const uint8_t`
  with `const int64_t`. Link with `clang -I "$OUT" "$OUT/05-slice-i64-driver.c" "$OUT/05-slice-i64-export.c" -o "$OUT/driver"`.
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
  in the provider. This gives `built 3 modules` and `laser_test_pair 0 1`.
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
  The C keyword parameter test exports `kw_check(signed,short: i32)`
  returning `signed<short` and calls it with 0 and 1. All three arms pass.
- **18**. `18-array-record-field.lsrk` declares the type. The
  [queue test](workarounds.md#18-arrays-numeric-rows-and-local-storage)
  constructs it with `fixed_new()`, lends the whole record for editing
  and reads back 7 on all three arms and wasm32. The ABI still gets
  `[LSR1005] a record with fixed storage requires a private value or edit parameter`.
  Copy `18-array-owner-field.lsrk` to `queue.lsrk` and build with
  `--owner AfQueue --release --lean --emit-abi "$OUT" --static-lib "$OUT/q.a"`.
  Using the generated Rust `host::Session` on one created slot,
  `add(0,7)` returns counts 1 through 16 and the next call returns an error.
  `18-record-slice.lsrk` builds with `LEAN 3/3`. Its test returns
  true without calling either helper. To exercise them, remove the test
  and mark both helpers `@export_abi` and `pub`. Pass one `RsPair` with
  fields 1 and 3 to `rs_sum` and one `RsPose` with `t.x=1.0` and `w=4.0`
  to `rs_first`. The C parameters are `SlabView_RsPair` and
  `LaserMutRows_RsPose`. On wasm32 pass the address of two consecutive
  `u32` words holding the row address and count, then the result address.
  Both targets return status zero and value 4 on each call. To check
  writeback, insert `var row=rows[0]`, `row.w=row.w+1.0` and `rows[0]=row`
  before the final return in `rs_first`. The same callers now report
  `first status 0 result 5` and `stored 5`.
  For local storage, `18-nested-local.lsrk` shows the flat-field rule.
  In `18-array-of-records.lsrk`, changing 4 to 513 gives
  `[LSR1003] local record arrays exceed 4096 bytes in this function (4104 requested, 4096 left)`.
  `18-local-edit.lsrk` gives ``[LSR0107] unknown method `as_mut_slice` for this receiver``.
  Remove both `edit` markers and the argument label, then use
  `sum_rows(v.as_slice())` to run the passing read-only test.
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

## Cases that narrow the status rows

[observed] Use `laser check` unless the command below selects another phase.

### 10. Shared records and imports

[observed] **137 workaround directories, 214 reporting lanes** for
the whole request. The counts include source joins for signatures
and fields beyond the specific example below.

A single flag from [the painter types](../gpu/painter/types.lsrk)
suffices. Run `laser check 10-contour/app.lsrk`. The
[provider](repro/10-contour/types.lsrk) is the port declaration with
`pub` added. The [consumer](repro/10-contour/app.lsrk) imports it,
constructs one contour and reads the flag.

```text
pub record gp_Contour:
	start: u32
	end: u32
	closed: bool
```

Both targets refuse the provider at `K line 4: public record fields require a fixed-width integer, f32 or f64`.
Joining the two bodies with a private declaration and no import passes
the three arms and the wasm test. The same restriction applies to
`10-flag.lsrk` and `10-nested.lsrk`.

The withdrawn proposal in `llp/0043.015.005-nested-import.rfc.md` at
`91ed8193` considered one flat numeric child from the same provider.
That covers the shape of `DashPiece.a: gp_P`. It leaves `closed: bool`,
[`DashFrame.caps` and the deeper `DashSplit.p: DashPiece`](../canvas-painter/dash/types.lsrk)
outside its scope. With every record made public in scratch copies,
the painter and dash files fail at lines 18 and 9 respectively.

[inferred] Let a consumer import the complete types file and use the
same declared types as its provider, including flags and nested records.
Keep module identity through copies and calls. The port needs this for
private K calls without a new foreign ABI. Moving only the point and
piece declarations would leave both source joins in place.

[observed] In `10-edit/app.lsrk` a record travels beside an `edit` slice.
In `10-contract/app.lsrk` the provider has a precondition. Both fail on
both targets with `shared records require a contract-free function with read-only inputs, plain numeric records and no projections`.
`10-arena/app.lsrk` gets `public symbol provider.add cannot be imported into K because argument 1 is neither a scalar nor a slice`.
These three providers check alone. Keep the provider and consumer in
one file where the signature needs one of these forms.

### Other boundaries

- **23**. `23-masked-count.lsrk` uses `full>>(63-(finish&63))`.
  A mask inside the count still requires a separate typed binding.
- **05 and 25**. `laser build n25_signed_owner.lsrk --owner Depth --release --lean --emit-abi "$OUT" --static-lib "$OUT/owner.a"`
  gives `built n25_signed_owner owner Depth`. For one created Rust session
  slot, `load(0, &[n], &mut dst)` returns `Ok(1)` and copies −5, the
  minimum signed word, 0 and 13 exactly. Adding `--paged` gives
  `native K build: unsupported function __ko5_Depth_call_load in page trial`.
  A method `fn read(words: Slice[i64]) -> Slice[i64]` returning `words`
  gets `a borrowed slice cannot escape an owner method`.
- **36**. `36-named-view.lsrk` gets `Create and use the view inside a smaller block. Access the original storage after that block ends.`
  The named slice stays live across the write even after its final read.
- **42**. `42-const-fn.lsrk` gets `K line 2: expected fn or pub fn`.
  Neither calling an ordinary function in a constant nor marking a
  function `pub const fn` works here.

## Additional requests

[observed] These cases come from the checkout's lane records and the
target and proof comparisons below. Run commands from `repro/` unless
a case specifies another directory. Set `OUT` to a writable scratch
directory. The requests
describe the K the port needs. Some require a language decision.

### 46. Keep high and guarded products in freestanding wasm32

**Fixed**. [The layout input](layout-api/multi3.lsrk),
[the high half](repro/46-product-high.lsrk) and
[the guarded product](repro/46-guarded-product.lsrk) link directly.

```sh
laser build 46-product-high.lsrk --target=wasm32 --release --lean -o "$OUT/high.wasm"
laser build 46-guarded-product.lsrk --target=wasm32 --release --lean -o "$OUT/guard.wasm"
```

Each wasm export matched integer arithmetic on all 49 pairs drawn
from 0, 1, 2, 2³²−1, 2³², 2⁶³ and 2⁶⁴−1 with Clang and LLD 18.1.3
and with Clang 21.1.8 or 22.1.2 and LLD 22.1.6. Compare the upper 64
bits or the product capped at 2⁶⁴−1, respectively. The guard works
with either `a*%b` or `a*b`. An input defining
`__multi3` with a constant high word of 73 returned 73 on every pair
with Clang 22. An `int(int,int)` shim gets `function signature mismatch: __multi3`.

For [layout/api](../layout/api/), assemble `SOURCES`, non-core
production groups in assignment order and `SESSION` from `oracle/groups.py`.
Read the 111 inputs verbatim, including `vendor/layout/unit/lib.lsrk`.
Using `oracle/wasm-cc.sh` for bulk memory with Clang 22.1.2 and LLD
22.1.6, `oracle/product.mjs` reports
`{"products":66112,"imports":0,"exports":1763}`.

### 47. Give the storage test a consistent stack export

**Fixed** for the compiler test. An ordinary storage build still has
linker-dependent exports. With Clang 21.1.8, Ubuntu LLD 18.1.3 selected as the wasm linker,
`laser` on `PATH` and `OUT` exported, run this single command. For the
linker comparison, `wasm-ld` and `wasm-ld-21` on `PATH` both point at
the selected LLD.

```sh
node -e '
const fs=require("node:fs"), cp=require("node:child_process"), p=process.env.OUT+"/store.wasm"
cp.execFileSync("laser",["build","47-storage-export.lsrk","--target=wasm32","--release","-o",p])
const e=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(p))).exports
console.log(Object.keys(e))
console.log(e.__heap_base.value,e.__stack_pointer.value)'
```

The build succeeds. The output is

```text
[ 'memory', 'laser_grow', '__heap_base' ]
TypeError: Cannot read properties of undefined (reading 'value')
```

Changing only the linker to LLD 22.1.6 gives

```text
[ 'memory', '__stack_pointer', 'laser_grow', '__heap_base' ]
65552 65536
```

From the repository root the matching command is
`cargo test -p laser-cli --test outcomes wasm_storage::two_units_reuse_spills_and_preserve_host_pages_on_success_and_checked_exit`.
It prints `test result: ok. 1 passed` with each linker. The test asks
for the global explicitly. The ordinary `laser_grow(1,p)` call gives
status zero and result one with either linker when `p` points into a
fresh page. A host cannot assume that `__stack_pointer` exists.

### 48. Preserve bounds when saving a destination index

```sh
laser verify 48-saved-index.lsrk --lean
```

Run the same function with each compiler and its own `LASER_LEAN_CHECK`.
The function saves `let dest=start+prefix+k` and uses it for three writes
and a mutable tail. Extra scalar parameters put pressure on tracked
locals. They do not change the data copied.

| Compiler | One guarded function | `sdui/server/scope.lsrk` built with `--release --lean` |
|---|---|---|
| `2f0700f0` | `13/13 sites Lean-certified`, exit 0 | `53/83 CheckIr sites approved by Lean, 30 residual` |
| `9d7587d8` | `11/13 sites Lean-certified`, exit 1 | `50/83 CheckIr sites approved by Lean, 33 residual` |
| `91ed8193` | `11/13 sites Lean-certified`, exit 1 | `53/83 CheckIr sites approved by Lean, 30 residual` |

**Changed**. In the server, native and wasm32 recover all three sites.
Comparing `laser verify FILE --lean --json` on the same source shows
that `ss_scope_append` sites 66, 72 and 73 leave the residual list.
These are `dest+2`, `dest+3` and the bound on `rows.tail_mut(dest+3)`.

The reduction still gets `failed certify bounds_eliminated` and
`failed certify no_trap (includes callees)`. Sites 7 and 10 for
`rows[dest+1]` and `rows[dest+2]` report `no proof slot for the saved store index at the 32-variable limit`.
Omitting the claim and destination guard gives 6/12 on both `9d7587d8`
and `91ed8193`. Preserve the saved index facts under this pressure.
The [split helper](workarounds.md#48-preserve-bounds-for-a-saved-row-index)
gets `14/14 sites Lean-certified`.

### 49. Verify loops that share a function

Run `laser verify FILE --lean` on each of these. All five pass `laser check`.
**Changed**. Three still get `Lean cutpoint check failed. Function not proved.`
The prefix and key-cache cases now build on native and wasm32 with
checks remaining. These are separate from the range expressions in 11.

| File | Diagnostic fragment | K to keep |
|---|---|---|
| `49-nested-search.lsrk` | `See loops on K lines 5, 7.` | Search inside the dispatch loop before `store.tail(x)` and `continue`. |
| `49-key-cache.lsrk` | `8/25 sites Lean-certified` | Compare a key in the scan and append it on a miss. |
| `49-scan.lsrk` | `See loops on K lines 4, 6.` | Scan while `i<s.len and s[i]>=48`, then traverse `pos..<end`. |
| `49-prefix-loops.lsrk` | `4/7 sites Lean-certified` | Copy a byte prefix and a name into the same buffer. |
| `49-full-queue.lsrk` | `See the loop on K line 11.` | Check 30 refusals after filling seven slots. The test gives `"passed":1,"failed":0`. |

In the key cache, inserting `[5]` with ID 7 returns 4294967303. Looking
up the same key with next ID 8 returns 7 on all arms and wasm32. The
prefix copy returns length 18 with `X` at offset 17 on all four runs.

A diagnostic naming the failed edge and fact would help decide which
loop to split. In particular, the repeated calls in the last test come
after the loop.

### 50. Identify the compiler used for an audit

The one command in `50-version.txt`, `laser --version`, gives
``error: unknown subcommand `--version` `` and exits 2. A build revision
in this output would let a gate record the executable's identity before
checking any K file. The command takes no source.

### 51 to 79. Remaining reductions in cost order

Run `laser check FILE` unless a row gives a different command.
Each row quotes the refusal and shows the requested form. Where an
existing spelling is enough, the request is for a shorter form or a hint.

| # | File | Diagnostic | K the port wants |
|---|---|---|---|
| 53 | `53-shift-comparison.lsrk` | ``[LSR0010] mixing operator precedence classes requires explicit parentheses `(...)` `` | Read `x>>2==y` as `(x>>2)==y`. |
| 60 | `60-wide-product.lsrk` | ``[LSR0101] unknown type `u128` `` | Use `a*b` over `u128` for ratios and scaled products. |
| 51 | `51-return-slice.lsrk`, `51-return-literal.lsrk`, `51-project.lsrk` | ``function `get` returns a second-class view without exactly one `project` root parameter (found 0; Law 1a)``. Following that hint gives `K line 1: expected parameter or edit parameter`. | Return `a.take(1)` tied to `project a: Slice[u8]` or return a literal with static storage. |
| 78 | `78-root/app.lsrk` | ``[LSR0202] unused import `test_one` from module `provider` (Go/Roc hygiene rule)`` | Include a test provider at a graph root without an artificial call to each entry. |
| 52 | `52-loop-arena.lsrk` | `[LSR1005] cannot consume outer moved value inside a loop body` | Create `var dst: Arena[u8]=arena_new(0)` inside the loop and drop it each iteration. |
| 57 | `57-rebind-view.lsrk` | ``[LSR1013] derived slice/view `text` must be a non-rebindable `let` binding (not `var`)`` | Select either borrowed input with `var text=a` and `if pick: text=b` where both outlive the use. |
| 54 | `54-multiply-assign.lsrk`, `54-divide-assign.lsrk` | `K line 3: invalid assignment target` | Write `cap*=2` and `cap/=2` with checked arithmetic. |
| 55 | `55-literal-tail.lsrk` | `[LSR0107] unsupported call target in K` | Call `b"spritesanother".tail(0).take(7)` directly. |
| 72 | `72-callable-field.lsrk` | `K line 2: expected one typed field per line` | Retain `encode: fn(u32) -> bool` in a record. Item 15 tests a parameter. |
| 79 | `79-elif.lsrk` | `K line 3: use an explicit return, binding or assignment` | Spell the second branch `elif x==0: return 2`, or suggest `else if`, which checks. |
| 56 | `56-wide-literal.lsrk`, `56-negative-cast.lsrk` | ``integer literal 18446744073709551615 does not fit `u32` `` and ``integer literal -2 does not fit `u32` `` | Type the literal from `as_u64(18446744073709551615)` or the inner cast of `as_u32(as_i32(-2))`. |
| 70 | `70-indexed-field.lsrk`, `70-field-value.lsrk` | `K line 6: invalid assignment target` and `K line 7: use a simple index and bind the new field value before assignment` | Write `rows[c.slot].next=2` and `rows[slot].next=c.slot+1`. Binding the index first works for a literal value. |
| 58 | `58-saturating-cast.lsrk` | ``[LSR0102] unknown K function `f64_to_u32_sat` `` | Saturate to the full unsigned range with `f64_to_u32_sat(x)`. |
| 61 | `61-short-slice.lsrk` | ``[LSR0101] unknown type `u16` `` | Read a code unit directly from `Slice[u16]`. |
| 63 | `63-signed-shift.lsrk` | ``[LSR0117] `>>` is unsigned logical right shift and is forbidden on signed integers (`i32`/`i64`)`` | Unpack `packed>>32`. The hint distinguishes `shr_arith` from a logical shift after conversion. |
| 64 | `64-nested-sum.lsrk` | `[LSR0105] nested outcome has no checked foreign mirror` | Export a position containing `axis: Axis` without replacing the sum by a number. |
| 59 | `59-row-copy.lsrk` | `undefined symbol: memmove` | Return `Twice(a: r, ok: true, b: r)` without a linker dependency. Use the wasm command below. |
| 62 | `62-if-expression.lsrk` | ``[LSR0013] `if` is a statement, not an expression`` | Initialize `let answer=if pick then 1 else 2`. |
| 65 | `65-weak-handle.lsrk` | ``[LSR0101] unknown type `Weak` `` | Check `owner.upgrade()` on a weak foreign handle under an explicit lifetime contract. |
| 66 | `66-format-float.lsrk` | ``[LSR0102] unknown K function `f64_format` `` | Write the shortest round-trip decimal with `f64_format(x:, edit buf:)`. |
| 67 | `67-header-contract.lsrk` | `[LSR0107] contract expression cannot discard a call or checked read` | Write `requires words.len>0 and words[0]>0` with the read guarded by the length. |
| 68 | `68-shared-counter.lsrk` | `K line 1: expected fn or pub fn` | Share a scoped observation counter across owners. The probe tries `var cp_entries: u64=0` outside a function. |
| 69 | `69-element-reference.lsrk` | ``[LSR0005] expected type; found `&` `` | Return `&values[i]` tied to the input lifetime. |
| 71 | `71-edit-field.lsrk` | ``[LSR1003] edit argument `n` of `clear` needs a writable variable`` | Pass `clear(edit n: c.total)` with writeback into the editable record. |
| 73 | `73-length-guard.lsrk` | ``cannot prove `name.len >= 4` from cutpoint facts: name.len >= 0`` | Certify `name.len==4 and name.eq_at(0,b"word")`. Use `laser verify FILE --lean`. A separate `if` gives `1/1 sites Lean-certified`. |
| 74 | `74-mask.lsrk` | `bitwise/shift expression is non-linear in Lean CheckIr` | Certify `keys[x&15]` for sixteen elements. Use `laser verify FILE --lean`. |
| 75 | `75-fixed-prefix.lsrk` | ``[LSR0107] unknown method `take_mut` for this receiver`` | Lend `a.take_mut(4)` on a fixed array. `a.as_mut_slice().take_mut(4)` checks. |
| 76 | `76-fail.lsrk` | `K line 2: use an explicit return, binding or assignment` | Propagate an allocation refusal with `if not a.push(1): fail 1`. |
| 77 | `77-constructor.lsrk` | `K line 5: close delimiters on the same line` | Split `Point(x: 0, y: 0)` after the comma. |

For 59 use Clang and LLD 18.1.3 together.

```sh
LASER_WASM_CC=clang-18 laser build 59-row-copy.lsrk --target=wasm32 --release -o "$OUT/copy.wasm"
```

The repeated 72-byte row triggers the missing move. Clang 18 with
`-mbulk-memory` via the layout wrapper gives `built 59-row-copy (wasm32 freestanding, -O3, 850 bytes`.
Clang 21 and 22 link this input with their default options.

### 80. Prove unsigned widening

**Fixed**. `laser verify 80-widen-add.lsrk --lean` gives
`PROVED (portable K claims and postconditions only)` and
`1/1 sites Lean-certified` for `4294967296+as_u64(n)`.
[The function](repro/80-widen-add.lsrk) builds on native and wasm32.
At `n=4294967295` all three test arms and wasm confirm the result 8589934591.
See the [three proof rules](workarounds.md#three-rules-for-lean-proofs)
for the sum of two widened words and its limits.

### 81. Specify the width of slice indices and extents

**Open**. Run `laser check ../../session/archive/repro/wide_loan.lsrk`
from `feedback/repro/`. The [archive lookup](../session/archive/repro/wide_loan.lsrk)
guards `index: u64` with `if index>=as_u64(bytes.len): return 0`
before `return bytes[index]`. Both targets give
``[LSR0105] storage index or extent: expected `u32`, found `u64` ``.
The same diagnostic applies to [`bytes.tail(n)`](repro/81-wide-extent.lsrk)
after checking `n>as_u64(bytes.len)`.

[observed] At `9d7587d8` both forms build. For the lookup, pass
a slice of bytes 51 and 97, a 64-bit index and a result pointer.
In C use `LaserSliceU8`. On wasm32 pass the address of two `u32`
words containing the data address and length, followed by the index
as a JavaScript `BigInt` and the result address. Repeat after removing
only the guard, then with the guard and `bytes[as_u32(index)]` on
`91ed8193`. Native and wasm32 give identical results.

| Index | Guarded, `9d7587d8` | Guard removed, `9d7587d8` | Guard then cast, `91ed8193` |
|---|---|---|---|
| 0, 1 | 51, 97 | 51, 97 | 51, 97 |
| 2, 2³², 2³²+1, 2⁶⁴−1 | 0 | bounds status 1, result byte unchanged | 0 |

No high index wrapped to 0 or 1. The unguarded control distinguishes
a bounds check from truncation. The slice length itself remains `u32`.
The [archive adapter](../session/archive/research.md) still cannot pass
a single 4 GiB byte loan through that interface.

[inferred] Accept a wide subscript when the guard proves it fits, or
document `u32` as mandatory for storage indices and extents even after
a guard. Until then, [check the wide value before narrowing](workarounds.md#81-guard-a-wide-index-or-extent-before-narrowing).

## Directory counts

[observed] The tree under `examples/exact3/` has 470 `research.md` and
44 `BLOCKERS.md` files in 470 directories. Combine the records by parent
directory. Attribute each tracked file to its nearest such ancestor so
a parent does not inherit a subport's work. The scan covers 7,439 K
sources plus Python, shell, JavaScript, Rust and order files. Exclude
`vendor`, `repro`, `repros`, `probes`, `limits` and `failures` directories.
For 10 record the presence of vendored K separately. Strip `//` comments
from K. Tests and build adapters count because the port maintains them.

Use the most frequent `Merge lane` label for each record in the
first-parent log, including merge diffs against the first parent.
Both records of a directory agree on the lane. There are 304 distinct
lane labels. To inspect the inputs from `examples/exact3/` run

```sh
git log 0b618a2e6 --first-parent --diff-merges=first-parent --format='::%h %s' --name-only --relative -- ':(glob)**/research.md' ':(glob)**/BLOCKERS.md'
```

[inferred] Read the matches for diagnostic codes, feature names and
workaround descriptions in context. For example, a callback URL alone
does not identify a function parameter. For 10 look for joins or source
assembly and the record or signature shapes in the ranking. For 49
look within 360 characters of the Lean failure for the change to the
loop. The patterns can miss equivalent spellings or match unrelated code
in the same directory. Directory and lane assignments below make the
judgment calls explicit.

[observed] Without the report requirement, the code patterns reach
further. In 140 directories `let _=` discards a call with a local non-unit
signature. In 60 directories `f64_to_f32(u32_to_f64(` occurs directly,
and 238 use `.as_mut_slice().take_mut(`. In 307 directories two consecutive
one-line `if x==N: return …` cases on the same name precede a default
return. None of the reports identifies integer `match` as the reason.

<details>
<summary>Directories with a match, their lane and the request numbers counted</summary>

Count rows in **Ports** and distinct values of **Lane** in **Reports**
for each number. Paths start at `examples/exact3/`. A dash means no match.

| Directory | Lane | Ports | Reports |
|---|---|---|---|
| `agent/mcp` | `agent-mcp` | 10 17 27 | 10 17 27 |
| `android/hybrid` | `android-hybrid-lead` | 10 17 61 78 | 10 17 49 61 78 |
| `android/hybrid/effects` | `android-hybrid-lead` | 49 | 49 |
| `android/hybrid/navigation` | `android-hybrid-lead` | 49 | 49 |
| `android/shell` | `android-shell` | 15 17 27 49 60 | 15 17 27 49 60 |
| `android/tool` | `android-tool` | 15 17 | 15 17 |
| `apple` | `apple-lead` | 10 15 17 25 | 10 15 17 25 40 |
| `apple/account-origin` | `apple-account-origin` | 15 | 15 |
| `apple/auth` | `apple-auth` | 15 38 | 10 15 17 38 |
| `apple/images` | `apple-images` | 10 14 15 17 25 | 10 14 15 17 25 |
| `apple/inputs` | `apple-inputs` | 15 | 15 |
| `apple/origin` | `apple-origin` | 17 25 | 15 17 25 |
| `apple/stamp` | `apple-stamp` | 15 16 17 | 15 16 17 |
| `apple/tool` | `apple-tool-lead` | 10 17 | 10 17 40 |
| `apple/tool/diagnostics` | `apple-tool-g-diagnostics` | 10 | 10 15 25 40 |
| `apple/tool/selection` | `apple-tool-lead` | 15 17 79 | 15 17 79 |
| `apple/tool/symbols` | `apple-tool-g-symbols` | 55 | 40 55 |
| `apple/transport` | `apple-delivery-and2` | 17 | 17 |
| `apple/world` | `apple-world` | 10 15 16 17 23 27 38 | 10 15 16 17 23 27 38 |
| `apps/caltrain/data` | `apps-caltrain-data-and3` | 10 | 10 |
| `apps/duo-lab/rust` | `apps-duo-lab-rust-and2` | 10 | 10 17 |
| `apps/harness` | `apps-caltrain-data-and3` | 10 17 | 10 17 |
| `apps/llp` | `apps-caltrain-data-and3` | 10 | 10 |
| `apps/panel-monitor` | `apps-duo-lab-rust-and2` | 17 | 10 17 |
| `apps/vim` | `apps-caltrain-data-and3` | 10 | 10 |
| `auth/door` | `auth-door` | 05 15 17 27 36 | 05 15 17 27 36 |
| `auth/oauth` | `auth-oauth` | 05 15 16 17 20 40 | 05 10 15 16 17 20 40 |
| `auth/test-idp` | `idp-fixture-studio` | 17 49 | 17 49 |
| `base` | `base` | 40 | 10 15 40 |
| `base/libm` | `base-libm` | 23 | 23 |
| `base/toml` | `base-toml` | 10 16 39 49 51 | 10 15 16 39 49 51 |
| `canvas` | `canvas-vector` | 10 40 49 53 54 | 10 40 49 53 54 |
| `canvas-painter` | `canvas-painter` | 10 14 15 16 | 10 14 15 16 |
| `canvas-painter/dash` | `canvas-painter-dash` | 10 25 52 | 10 25 52 |
| `cli` | `cli-lead` | 10 | 10 |
| `cli/catalog` | `cli-lead` | 15 | 15 |
| `cli/governs` | `cli-governs` | 10 17 | 10 17 |
| `cli/op` | `engine-small` | 15 26 | 15 26 |
| `cli/parse` | `cli-lead` | 17 51 | 17 51 |
| `color` | `color` | 10 40 49 | 10 40 49 |
| `contract/certify` | `contract-certify-and1` | 26 60 | 10 26 49 60 |
| `contract/certify-validator` | `api-small` | 10 26 60 | 10 26 60 |
| `contract/cli` | `contract-cli-lead` | 10 17 78 | 10 17 78 |
| `contract/cli/assertions` | `contract-cli-g-assertions` | 10 51 | 10 51 |
| `contract/cli/bake` | `contract-cli-g-bake` | 10 15 17 | 10 15 17 |
| `contract/cli/emit` | `contract-cli-g-emit` | 10 36 49 | 10 36 49 |
| `contract/cli/modules` | `contract-cli-g-modules` | 49 | 49 |
| `contract/cli/profiles` | `contract-cli-g-profiles` | 26 | 10 26 40 |
| `contract/cli/publish` | `contract-cli-g-publish` | 17 55 57 | 15 17 40 55 57 |
| `contract/lower` | `contract-lower-lead` | 17 49 50 | 10 17 49 50 53 |
| `contract/lower/assets` | `contract-lower-g-assets` | 10 15 17 49 | 10 15 17 49 |
| `contract/lower/collections` | `contract-lower-g-collections` | 38 49 | 10 38 40 49 |
| `contract/lower/locales` | `contract-lower-g-locales` | 49 | 10 49 |
| `contract/lower/params` | `contract-lower-g-params` | 15 | 10 15 |
| `contract/lower/sites` | `contract-lower-g-sites` | 49 | 10 49 |
| `contract/lower/sources` | `contract-lower-g-sources` | 17 49 50 | 10 17 49 50 |
| `contract/lower/styles` | `contract-lower-lead` | 20 26 49 53 | 20 26 49 53 |
| `contract/lower/tags` | `contract-lower-lead` | 49 | 15 49 |
| `contract/lower/term` | `contract-lower-g-term` | 15 | 15 |
| `contract/lower/transforms` | `contract-lower-g-transforms` | – | 10 |
| `contract/lower/warnings_layout` | `contract-lower-g-warnings_layout` | 10 26 49 | 10 25 26 49 |
| `contract/syntax` | `contract-syntax-lead` | 10 14 15 26 36 40 49 57 78 | 10 14 15 26 36 40 49 57 78 |
| `contract/syntax/decl` | `contract-syntax-g-decl` | 36 39 | 10 36 39 |
| `contract/syntax/expr` | `contract-syntax-g-expr` | 26 | 10 26 |
| `contract/syntax/members` | `contract-syntax-g-members` | – | 10 |
| `contract/syntax/tree` | `contract-syntax-g-tree` | – | 40 |
| `contract/syntax/view` | `contract-syntax-g-view` | 15 17 26 | 10 15 17 26 |
| `contract/syntax/walk` | `contract-syntax-g-walk` | 15 16 26 | 15 16 26 |
| `contract/types` | `contract-types-lead` | 10 49 54 57 78 | 10 20 40 49 54 57 78 |
| `contract/types/algebra` | `contract-types-lead` | 15 17 49 | 15 17 49 |
| `contract/types/collections` | `contract-types-lead` | 49 | 49 |
| `contract/types/data` | `contract-types-lead` | 14 | 14 |
| `contract/types/events` | `contract-types-lead` | – | 10 |
| `contract/types/routes` | `contract-types-lead` | 49 | 40 49 |
| `contract/validate` | `contract-certify-and1` | – | 10 |
| `data/actor-api` | `explore-actor` | 15 | 10 15 |
| `data/crypto` | `crypto` | – | 10 |
| `data/seam` | `data-seam` | 10 15 16 17 38 51 65 72 | 10 15 16 17 38 51 65 72 |
| `delivery` | `delivery-pilot` | 10 14 15 17 40 | 10 14 15 17 40 |
| `diag` | `small-a` | 10 | 10 |
| `engine/api` | `engine-api` | 10 15 16 18 | 10 15 16 18 |
| `engine/carrier` | `engine-style-and1` | – | 10 15 |
| `engine/core` | `engine-core-lead` | 10 15 25 49 51 | 10 15 25 49 51 |
| `engine/core-cost` | `engine-core-cost` | 16 17 | 15 16 17 |
| `engine/core-data` | `engine-core-data` | 10 25 42 49 | 10 25 42 49 |
| `engine/core-engine` | `engine-core-engine-lead` | 15 16 17 38 51 53 57 78 | 10 15 16 17 25 38 51 53 57 78 |
| `engine/core-engine/fields` | `engine-core-engine-g-fields` | – | 10 40 |
| `engine/core-engine/native` | `engine-core-engine-g-native` | 10 49 | 10 40 49 |
| `engine/core-engine/snapshot` | `engine-core-engine-g-snapshot` | 15 | 10 15 25 |
| `engine/core-engine/state` | `engine-core-engine-g-state` | 10 17 | 10 17 20 56 |
| `engine/core-engine/viewport` | `engine-core-engine-g-viewport` | 10 15 17 | 10 15 17 |
| `engine/core-engine/windows` | `engine-core-engine-g-windows` | 10 15 17 27 38 | 10 15 17 27 38 |
| `engine/core-eval` | `engine-core-eval` | 15 17 36 | 15 17 36 |
| `engine/core-fetch` | `engine-core-fetch` | 05 10 | 05 10 |
| `engine/core-http` | `engine-core-small` | 17 | 17 |
| `engine/core-layout` | `engine-core-layout` | 10 14 26 49 64 | 10 14 26 49 64 |
| `engine/core-link` | `engine-core-link` | 15 49 72 | 15 49 72 |
| `engine/core-plan` | `engine-core-plan-lead` | 10 15 17 25 39 49 68 70 | 10 15 17 25 39 49 68 70 |
| `engine/core-plan/bytecode` | `engine-core-plan-g-bytecode` | 10 | 10 56 |
| `engine/core-plan/catalogue` | `engine-core-plan-g-catalogue` | 15 17 49 | 10 15 17 49 |
| `engine/core-plan/clocks` | `engine-core-plan-g-clocks` | – | 10 |
| `engine/core-plan/display` | `engine-core-plan-g-display` | 49 | 10 15 49 56 |
| `engine/core-plan/links` | `engine-core-plan-g-links` | 17 36 | 10 15 17 36 56 |
| `engine/core-plan/lists` | `engine-core-plan-g-lists` | 36 | 36 |
| `engine/core-plan/native` | `engine-core-plan-g-native` | 15 17 50 72 | 10 15 17 50 72 |
| `engine/core-plan/paint` | `engine-core-plan-g-paint` | 16 36 49 73 | 16 36 49 73 |
| `engine/core-plan/session` | `engine-core-plan-lead` | 15 17 25 | 15 17 25 |
| `engine/core-plan/sites` | `engine-core-plan-g-sites` | 49 | 10 15 49 56 |
| `engine/core-regions` | `engine-core-regions` | 15 26 38 49 51 | 10 15 23 26 38 49 51 |
| `engine/core-route` | `engine-core-small` | – | 10 15 |
| `engine/cost` | `engine-cost` | 16 17 27 | 15 16 17 27 |
| `engine/origin` | `engine-origin` | – | 15 |
| `engine/origin-start` | `engine-origin-start` | 27 | 10 15 16 27 |
| `engine/origin-state` | `engine-origin-state` | 10 49 | 10 49 |
| `engine/origin/development` | `engine-origin-development` | – | 10 15 |
| `engine/partition-writer` | `engine-partition-writer` | 15 16 17 | 10 15 16 17 |
| `engine/slice` | `slice-painted-host` | 10 16 | 10 16 |
| `engine/stdlib` | `engine-small` | – | 10 |
| `engine/style/api` | `engine-small` | – | 10 |
| `engine/wire` | `engine-small` | 10 | 10 |
| `engine/worker` | `engine-worker` | 17 | 10 17 |
| `explore` | `explore-actor` | 16 | 10 16 |
| `explore-engine` | `explore-engine` | 10 14 15 16 17 | 10 14 15 16 17 |
| `filesystem` | `filesystem` | 17 | 10 17 |
| `forma` | `forma-lead` | 10 15 36 54 78 | 10 15 36 54 78 |
| `forma/edit` | `forma-g-edit` | 49 | 10 49 |
| `fs` | `fs` | 15 16 17 50 53 54 55 | 10 15 16 17 50 53 54 55 |
| `game/2d` | `game-2d` | 05 15 40 55 58 | 05 10 15 40 55 58 |
| `game/3d` | `game-3d-lead` | 10 15 78 | 10 15 78 |
| `game/3d/models` | `game-3d-lead` | – | 15 |
| `game/asset` | `game-asset` | 10 17 | 10 15 17 |
| `game/asset-bake` | `game-asset-bake` | 15 17 26 49 | 15 17 26 49 |
| `game/audio` | `game-audio` | 10 17 | 10 17 |
| `game/bench` | `game-clips-scene` | 38 | 15 38 |
| `game/camera` | `game-camera` | 10 15 16 17 | 10 15 16 17 |
| `game/clips` | `game-clips-scene` | – | 15 |
| `game/clips/indexed` | `game-mesh-and3` | 49 | 10 49 |
| `game/collide` | `game-collide-steer` | 17 38 | 17 38 |
| `game/collide/rigid` | `game-collide-rigid` | 10 36 60 | 10 36 60 |
| `game/core` | `game-core-lead` | 10 14 15 16 17 18 38 78 | 10 14 15 16 17 18 38 78 |
| `game/core/archives` | `game-core-g-archives` | 17 36 | 10 15 17 36 |
| `game/core/content` | `game-core-g-content` | 15 16 26 66 | 10 15 16 23 26 66 |
| `game/core/delivery` | `game-core-g-delivery` | 16 39 42 49 | 16 39 42 49 |
| `game/core/events` | `game-core-g-events` | 10 36 51 | 10 36 51 |
| `game/core/frames` | `game-core-g-frames` | 16 17 38 40 49 | 10 15 16 17 38 40 49 |
| `game/core/history` | `game-core-g-history` | 10 15 38 | 10 15 38 59 |
| `game/core/looks` | `game-core-g-looks` | 16 49 | 10 16 49 |
| `game/core/motion` | `game-core-g-motion` | 10 17 | 10 17 |
| `game/core/pages` | `game-core-g-pages` | 15 16 | 15 16 |
| `game/core/pose` | `game-core-g-pose` | 10 18 | 10 18 |
| `game/core/queue` | `game-core-g-queue` | 49 55 57 | 10 15 49 55 57 |
| `game/core/reads` | `game-core-g-reads` | – | 10 15 |
| `game/core/saves` | `game-core-g-saves` | 10 36 62 | 10 36 62 |
| `game/core/schema` | `game-core-g-schema` | 38 49 | 10 38 49 |
| `game/core/tree` | `game-core-g-tree` | 10 | 10 |
| `game/core/views` | `game-core-g-views` | 16 71 79 | 10 16 71 79 |
| `game/data` | `game-data` | 10 14 15 16 23 36 38 49 74 | 10 14 15 16 23 36 38 49 74 |
| `game/durable` | `store-small` | – | 10 25 |
| `game/foliage` | `game-web-pictures-and3` | – | 10 |
| `game/foresight` | `game-collide-steer` | 16 17 | 15 16 17 |
| `game/fx` | `game-fx` | 10 25 38 49 60 | 10 15 25 38 49 60 |
| `game/host` | `game-host` | 10 16 60 | 10 16 60 |
| `game/hosted` | `game-hosted` | 15 | 10 15 |
| `game/id-pass` | `game-kin-id-player` | 15 | 15 |
| `game/input` | `game-input` | 20 | 20 |
| `game/kinematic` | `game-kin-id-player` | 15 | 15 |
| `game/math` | `game-math` | 10 39 42 | 10 39 42 49 |
| `game/mesh-gen` | `game-sound-and3` | – | 15 |
| `game/mount` | `game-mount` | 15 16 17 27 | 10 15 16 17 27 |
| `game/music` | `game-spatial-music` | 10 | 10 59 |
| `game/native` | `game-native` | 15 16 17 60 | 10 15 16 17 60 |
| `game/physics/2d` | `game-physics-2d` | 16 | 15 16 |
| `game/physics/3d` | `game-physics-3d-lead` | 10 64 | 10 64 |
| `game/physics/3d/mesh` | `game-physics-3d-lead` | 49 | 49 |
| `game/physics/core` | `game-physics-core` | 10 15 16 60 | 10 15 16 60 |
| `game/physics/hulls` | `game-sound-and3` | – | 49 |
| `game/physics/sources` | `game-physics-sources` | 10 15 16 49 72 | 10 15 16 49 72 |
| `game/player` | `game-kin-id-player` | 15 17 27 | 15 17 27 |
| `game/playtest` | `game-playtest` | 10 15 16 17 26 49 | 10 15 16 17 26 49 |
| `game/render-core` | `game-render-core-lead` | 10 14 15 16 18 38 40 42 | 10 14 15 16 18 25 38 40 42 58 |
| `game/render-core/producer` | `game-render-core-lead` | 58 | 58 |
| `game/render-core/records` | `game-render-core-lead` | 58 | 58 |
| `game/render-core/storage` | `game-render-core-lead` | 15 16 36 | 15 16 36 |
| `game/replay` | `game-replay` | 10 15 56 | 10 15 25 40 56 |
| `game/save-check` | `game-mesh-and3` | – | 15 17 |
| `game/scenario` | `game-scenario` | 14 36 49 | 10 14 15 36 40 49 |
| `game/scene` | `game-clips-scene` | 49 | 15 49 |
| `game/scene-text` | `game-scene-text` | 10 60 | 10 60 |
| `game/session` | `game-session` | 10 14 15 17 40 79 | 10 14 15 17 40 79 |
| `game/spatial` | `game-spatial-music` | 05 10 | 05 10 25 |
| `game/starter/2d` | `game-web-pictures-and3` | 17 56 | 10 17 56 |
| `game/steer` | `game-collide-steer` | 10 38 | 10 38 |
| `game/store` | `game-store-lead` | 10 15 16 17 23 25 36 38 51 67 69 78 | 10 15 16 17 23 25 36 38 51 67 69 78 |
| `game/tiles` | `game-tiles` | 10 15 16 49 | 10 15 16 49 |
| `game/web` | `game-web` | 15 23 27 | 10 15 23 27 |
| `game/web/pictures` | `game-web-pictures-and3` | – | 15 |
| `gpu/device` | `gpu-device` | 10 27 | 10 27 |
| `gpu/metal` | `gpu-metal-lead` | 10 15 17 78 | 10 15 17 78 |
| `gpu/metal/native` | `gpu-metal-lead` | 15 | 15 |
| `gpu/painter` | `gpu-painter` | 10 15 49 | 10 15 49 |
| `gpu/vulkan` | `gpu-vulkan-lead` | 10 17 25 | 10 17 25 |
| `gpu/vulkan/clock` | `gpu-vulkan-lead` | 60 | 60 |
| `gpu/vulkan/readings` | `gpu-vulkan-lead` | – | 25 |
| `gpu/vulkan/workers` | `gpu-vulkan-lead` | 15 17 | 15 17 |
| `gpu/wgpu` | `gpu-wgpu` | 10 17 | 10 15 17 |
| `grants` | `grants` | 18 53 | 10 18 53 |
| `host/linux` | `host-linux` | 05 17 58 | 05 15 17 58 |
| `host/macos` | `host-macos` | 16 17 | 16 17 |
| `host/svg-file` | `host-svg-file-and1` | 10 49 | 10 49 |
| `host/terminal` | `host-terminal` | 15 17 | 15 17 |
| `host/tui-stub` | `host-tui-stub-lead` | 17 49 | 10 15 17 49 |
| `host/tui-stub/kernel` | `host-tui-stub-lead` | 53 | 53 |
| `host/tui-stub/serve` | `host-tui-stub-lead` | 49 | 49 |
| `host/tui-stub/surface` | `host-tui-stub-lead` | 49 | 15 49 |
| `host/windows` | `host-svg-file-and1` | 15 | 10 15 17 |
| `js/admit` | `js-admit` | 10 26 39 | 10 26 39 |
| `js/api` | `js-intl-pack-and2` | 14 16 17 25 49 | 14 16 17 25 49 |
| `js/ibex` | `js-ibex` | 10 15 17 26 36 | 10 15 17 26 36 |
| `js/intl` | `js-intl` | 10 36 | 10 36 |
| `js/value` | `js-value` | 10 14 26 38 49 | 10 14 26 38 49 |
| `kernel/schema` | `kernel-schema` | 10 26 36 49 | 10 26 36 49 |
| `kernel/style` | `kernel-style-lead` | 10 14 15 38 | 10 14 15 38 |
| `kernel/style/calc` | `kernel-style-lead` | 49 53 54 | 23 49 53 54 |
| `kernel/style/effects` | `kernel-style-lead` | 53 | 53 |
| `kernel/style/gradients` | `kernel-style-lead` | 38 49 | 38 49 |
| `kernel/style/properties_text` | `kernel-style-lead` | – | 38 |
| `kernel/style/roles` | `kernel-style-lead` | 49 53 | 49 53 |
| `kernel/style/shapes` | `kernel-style-lead` | 49 51 | 49 51 |
| `kernel/style/timelines` | `kernel-style-lead` | 40 | 40 |
| `layout/api` | `layout-api-lead` | 10 14 15 16 17 18 20 40 49 53 59 60 | 10 14 15 16 17 18 20 40 49 53 59 60 |
| `layout/api/graph` | `layout-api-g-graph` | – | 10 25 |
| `layout/api/jobs` | `layout-api-g-jobs` | 15 49 | 10 15 49 |
| `layout/api/leaf` | `layout-api-g-leaf` | 16 | 10 16 |
| `layout/api/lengths` | `layout-api-g-lengths` | 15 17 | 15 17 |
| `layout/api/lists` | `layout-api-g-lists` | 15 | 10 15 |
| `layout/api/observe` | `layout-api-g-observe` | 17 | 10 17 |
| `layout/api/scene` | `layout-api-g-scene` | 38 49 | 10 38 49 |
| `layout/api/text` | `layout-api-g-text` | 10 | 10 |
| `layout/api/tree` | `layout-api-g-tree` | 10 15 16 17 38 50 | 10 15 16 17 38 50 59 |
| `layout/api/txn` | `layout-api-g-txn` | 16 53 | 10 16 53 |
| `layout/api/views` | `layout-api-g-views` | 15 | 10 15 |
| `layout/block` | `layout-block-lead` | 10 17 26 | 10 17 26 |
| `layout/columns` | `layout-columns` | 10 17 20 25 49 56 77 | 10 17 20 25 49 56 77 |
| `layout/corpus` | `layout-corpus-lead` | 10 25 49 | 10 25 49 |
| `layout/corpus/columns` | `layout-corpus-lead` | – | 17 |
| `layout/corpus/computed` | `layout-corpus-lead` | – | 10 |
| `layout/corpus/engine` | `layout-corpus-lead` | 38 49 | 38 49 |
| `layout/corpus/flex` | `layout-corpus-lead` | 38 | 38 |
| `layout/flex` | `layout-flex-lead` | 10 16 18 40 49 60 | 10 16 18 25 40 49 60 |
| `layout/flex/frame` | `layout-flex-lead` | 16 17 | 16 17 25 |
| `layout/flex/item` | `layout-flex-lead` | 26 63 | 26 63 |
| `layout/flex/support` | `layout-flex-lead` | 18 49 | 18 49 |
| `layout/grid` | `layout-grid-lead` | 10 14 15 16 25 27 36 49 60 75 | 10 14 15 16 25 27 36 49 60 75 |
| `layout/grid/geometry` | `layout-grid-g-geometry` | 20 | 20 |
| `layout/grid/place` | `layout-grid-lead` | 25 | 25 |
| `layout/grid/sizing` | `layout-grid-g-sizing` | 25 | 25 |
| `layout/grid/support` | `layout-grid-lead` | 17 25 | 10 17 25 |
| `layout/grid/tracks` | `layout-grid-g-tracks` | 10 14 52 60 | 10 14 52 60 |
| `layout/shapes` | `layout-shapes` | 10 | 10 20 |
| `layout/unit` | `layout-unit` | 10 14 | 10 14 |
| `loader` | `loader` | 10 36 40 49 | 10 36 40 49 |
| `location` | `location` | 15 16 42 | 10 15 16 42 |
| `logic/abi` | `logic-abi` | 05 10 15 25 | 05 10 15 25 |
| `loop` | `loop-lead` | 15 18 78 | 10 15 18 78 |
| `loop/process` | `loop-g-process` | 17 49 | 17 49 |
| `loop/units` | `loop-lead` | 49 54 | 49 54 |
| `markdown` | `markdown` | 18 38 39 | 18 38 39 |
| `model` | `model` | 16 26 53 | 10 16 26 49 53 |
| `modules/builtins-parity` | `modules-small` | 16 | 10 15 16 17 |
| `modules/documents-parity` | `modules-small` | – | 10 17 |
| `modules/door` | `modules-door` | 10 15 16 17 25 70 76 | 10 15 16 17 25 42 70 76 |
| `modules/doubles` | `modules-doubles-and3` | 15 16 17 | 10 15 16 17 |
| `modules/packages/auth-session` | `modules-packages-local-auth-and2` | 15 16 | 15 16 |
| `modules/packages/background` | `modules-packages-background` | 17 | 10 17 |
| `modules/packages/clipboard` | `modules-packages-clipboard` | 05 16 17 53 | 05 16 17 53 |
| `modules/packages/device` | `modules-packages-media-and3` | 05 15 | 05 10 15 |
| `modules/packages/keyboard` | `modules-packages-local-auth-and2` | 15 16 | 15 16 |
| `modules/packages/local-auth` | `modules-packages-local-auth-and2` | 15 16 17 49 | 10 15 16 17 49 |
| `modules/packages/local-server` | `modules-packages-local-server` | 15 16 17 | 10 15 16 17 23 |
| `modules/packages/media` | `modules-packages-media-and3` | 05 15 | 05 10 15 |
| `modules/packages/notifications` | `modules-doubles-and3` | – | 10 53 |
| `modules/packages/oauth` | `modules-doubles-and3` | 16 17 | 10 16 17 |
| `modules/packages/photos` | `modules-packages-media-and3` | 15 | 10 15 |
| `modules/packages/sign-in` | `modules-packages-media-and3` | 15 | 10 15 |
| `modules/packages/webview` | `modules-packages-webview` | 23 50 53 | 10 23 50 53 |
| `modules/receipts` | `modules-doubles-and3` | – | 10 |
| `modules/schema` | `modules-schema` | 14 16 17 | 10 14 16 17 |
| `modules/subtle-crypto` | `modules-small` | – | 10 17 |
| `motion` | `motion-lead` | 10 14 15 17 20 27 78 | 10 14 15 17 20 27 78 |
| `num` | `num` | 14 16 | 14 16 |
| `painted` | `slice-painted-host` | 10 | 10 |
| `piece-table` | `small-a` | 10 | 10 |
| `plan` | `plan-lead` | 10 16 25 26 38 49 52 | 10 16 25 26 38 49 52 |
| `plan/analysis` | `plan-analysis` | 10 15 23 49 | 10 15 23 49 56 |
| `plan/code` | `plan-code` | 10 25 | 10 25 |
| `plan/kernel-helpers` | `plan-kernel-helpers` | 10 15 17 36 49 | 10 15 17 36 49 |
| `plan/observe` | `engine-core-small` | – | 10 |
| `plan/schema` | `plan-schema` | 10 | 10 40 |
| `plan/semantics` | `plan-g-semantics` | 14 15 17 49 52 70 | 10 14 15 17 25 49 52 70 |
| `plan/texts` | `plan-texts` | 10 15 16 17 42 49 52 | 10 15 16 17 42 49 52 |
| `plan/values` | `plan-values` | 10 25 38 49 51 52 | 10 25 38 49 51 52 |
| `route` | `route` | 14 18 26 27 49 | 10 14 18 26 27 39 49 |
| `scene` | `scene` | 10 17 38 49 | 10 17 38 49 |
| `sdui/host` | `sdui-host` | 53 | 53 |
| `sdui/server` | `sdui-server` | 10 14 49 53 | 10 14 49 53 |
| `sdui/wire` | `sdui-wire` | 10 26 49 | 10 26 49 |
| `secrets` | `secrets` | 10 15 16 17 25 27 49 | 10 15 16 17 25 27 49 |
| `semantics/difftest` | `semantics-difftest-lead` | 10 60 | 10 60 |
| `semantics/difftest/compare` | `semantics-difftest-lead` | 26 | 26 |
| `session` | `session-lead` | 15 17 55 | 10 15 17 55 |
| `session/api` | `session-api-and1` | 10 15 16 17 | 10 15 16 17 |
| `session/archive` | `session-g-archive` | 10 17 49 | 10 17 49 81 |
| `session/carriers` | `session-g-carriers` | – | 15 |
| `session/host` | `slice-painted-host` | 10 14 15 16 17 | 10 14 15 16 17 |
| `session/host/engine` | `session-api-and1` | 17 | 10 17 25 |
| `session/ios` | `session-ios` | 15 17 49 | 10 15 17 49 |
| `session/verify/api` | `api-small` | 26 | 16 26 |
| `session/waits` | `session-g-waits` | 17 49 57 | 17 49 57 |
| `session/web` | `session-web` | 17 | 17 |
| `store/api` | `store-small` | 25 | 10 25 |
| `store/collection` | `store-collection` | 10 14 18 25 36 49 51 56 57 | 10 14 18 25 36 40 49 51 56 57 |
| `store/collection-api` | `store-collection-api` | 10 16 17 23 49 | 10 15 16 17 23 49 |
| `store/collection-host` | `store-collection-host` | 10 16 17 25 36 70 | 10 16 17 25 36 70 |
| `store/conformance` | `store-conf-sqlite` | 10 15 | 10 15 |
| `store/faults` | `store-reader` | 10 15 49 | 10 15 49 |
| `store/file-host` | `store-file-host-lead` | 10 15 17 40 42 53 60 79 | 10 15 17 40 42 53 60 79 |
| `store/files` | `store-small` | 17 23 | 10 17 23 |
| `store/memory` | `store-small` | – | 10 25 |
| `store/operation` | `store-operation` | 10 15 16 36 49 50 72 | 10 15 16 23 36 49 50 72 |
| `store/reader` | `store-reader` | 10 | 10 |
| `store/sqlite` | `store-conf-sqlite` | 17 | 10 17 |
| `store/web` | `store-web-lead` | 10 15 39 49 51 53 55 | 10 15 39 49 51 53 55 |
| `studio` | `studio` | 10 14 15 16 17 | 10 14 15 16 17 |
| `svg-parse` | `svg-parse` | 10 | 10 |
| `text/balance` | `text-small` | – | 15 |
| `text/coretext` | `text-coretext` | 05 15 16 17 61 | 05 10 15 16 17 61 |
| `text/engine` | `text-engine-lead` | 10 15 16 17 18 25 49 52 53 54 63 72 78 79 | 10 15 16 17 18 25 49 52 53 54 63 72 78 79 |
| `text/tables` | `text-tables` | – | 10 |
| `text/typeset` | `text-small` | 49 | 49 |
| `toolchain` | `toolchain-lead` | 15 17 49 | 10 15 17 49 |
| `toolchain/api` | `api-small` | – | 10 |
| `toolchain/web-bake` | `toolchain-web-bake` | 10 15 16 17 | 10 15 16 17 |
| `trust` | `crypto` | 15 40 49 | 10 15 40 49 |
| `vector` | `canvas-vector` | 24 36 49 | 10 24 36 49 |
| `web` | `web-lead` | – | 10 40 |
| `web/bindings` | `web-g-bindings` | 15 26 49 | 15 26 49 |
| `web/census` | `web-g-census` | – | 10 |
| `web/chunks` | `web-g-chunks` | 10 15 60 | 10 15 60 |
| `web/controls` | `web-g-controls` | 49 | 49 |
| `web/data` | `web-g-data` | 40 | 40 |
| `web/draw` | `web-g-draw` | 15 17 26 52 | 15 17 26 52 |
| `web/edits` | `web-g-edits` | 10 49 | 10 49 |
| `web/events` | `web-g-events` | 14 | 14 |
| `web/expressions` | `web-g-expressions` | 10 | 10 |
| `web/history` | `web-g-history` | 49 57 | 49 57 |
| `web/images` | `web-g-images` | 15 49 | 15 49 |
| `web/lower` | `web-g-lower` | 26 40 | 26 40 |
| `web/modes` | `web-g-modes` | 15 | 15 |
| `web/motion` | `web-motion` | 17 49 | 10 17 49 |
| `web/records` | `web-g-records` | 17 | 17 |
| `web/regions` | `web-g-regions` | 49 | 49 |
| `web/routespec` | `web-g-routespec` | – | 40 |
| `web/shapes` | `web-g-shapes` | 15 49 | 15 49 |
| `web/styles` | `web-g-styles` | 17 38 | 17 38 |
| `web/viewport` | `web-g-viewport` | 26 | 26 |
| `web/windows` | `web-g-windows` | 10 26 | 10 26 |

</details>
