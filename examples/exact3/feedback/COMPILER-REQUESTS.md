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
| 23 | Shift `u64` by `8*i` with `i: u32` | **Changed**. `"passed":1,"failed":0` and `laser_test_sh_byte status 0 result 1`. The masked count gives ``[LSR0105] binary operands have different integer types: `u64` and `u32` ``.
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
| 36 | End a temporary view after comparison | **Changed**. `check 36-loan-hint.lsrk: OK` and `laser_test_ln_loan status 0 result 1`. A named slice gives ``aliasing conflict on `buf`: cannot acquire Exclusive access while Shared lock (from 50..64) is active (Law 1)``.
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

## Cases that narrow the status rows

[observed] Use `laser check` unless the command below selects another phase.

- **10**. `10-flag.lsrk` and `10-nested.lsrk` both get
  `public record fields require a fixed-width integer, f32 or f64`.
  In `10-edit/app.lsrk` a record travels beside an `edit` slice. In
  `10-contract/app.lsrk` the provider has a precondition. Both fail on
  both targets with `shared records require a contract-free function with read-only inputs, plain numeric records and no projections`.
  `10-arena/app.lsrk` gets `public symbol provider.add cannot be imported into K because argument 1 is neither a scalar nor a slice`.
  The provider files check alone. Keep the source of the provider and
  consumer together where the signature needs one of these forms.
- **23**. `23-masked-count.lsrk` uses `full>>(63-(finish&63))`.
  A mask inside the count still requires a separate typed binding.
- **25**. `laser build n25_signed_owner.lsrk --owner Depth --release --emit-abi "$OUT"`
  gives `native K build: unsupported owner slice or mode` for `Slice[i64]`.
  An ordinary standalone build omits the owner interface.
- **36**. `36-named-view.lsrk` gets `Create and use the view inside a smaller block. Access the original storage after that block ends.`
  The named slice stays live across the write even after its final read.
- **42**. `42-const-fn.lsrk` gets `K line 2: expected fn or pub fn`.
  Neither calling an ordinary function in a constant nor marking a
  function `pub const fn` works here.

## Additional requests

[observed] These cases come from the checkout's lane records and the
target and proof comparisons below. Each input is in `repro/`. Run the
command with `OUT` set to a writable scratch directory. The requests
describe the K the port needs. Some require a language decision.

### 46. Keep high and guarded products in freestanding wasm32

With Clang 22.1.2 and LLD 22.1.6 run

```sh
LASER_WASM_CC=clang-22 laser build 46-product-high.lsrk --target=wasm32 --release -o "$OUT/high.wasm"
```

Both this reduction and [the layout input](layout-api/multi3.lsrk) give
`undefined symbol: __multi3`. The operation is the upper half of an
unsigned product. Four wrapping 32-by-32 products and their carries
compute `(hi*%y)+%(t>>32)+%(u>>32)`. Compiling the emitted C with
`-O3 --target=wasm32 -ffreestanding -DLASER_FREESTANDING -S -emit-llvm`
gives these two instructions with Clang 22.1.2.

```llvm
%6 = mul nuw i128 %4, %5
%7 = lshr i128 %6, 64
```

Clang 21.1.8 emits four `mul nuw i64` operations. The high half links
there and on Clang 18.1.3. Plain checked `a*b` in 19 links on all three.
Keep the wrapping expression usable without a host import.

For the layout/API join, use the source order in `oracle/groups.py`
including `SESSION`. With bulk memory enabled and the published
`vendor/layout/unit/lib.lsrk` unchanged, Clang 22 gives twelve references
to `__multi3`. The checked-in `oracle/run.py` substitutes
`core/product.lsrk` in the join. It splits one carry at 16 bits.
That build links and `oracle/product.mjs` gives
`{"products":66112,"imports":0,"exports":1753}`. Clang 21 links both joins.

```sh
laser build 46-guarded-product.lsrk --target=wasm32 --release -o "$OUT/guard.wasm"
```

The store needs a saturation guard `b>18446744073709551615/a` after
excluding zero. With that guard both `a*%b` and `a*b` give
`undefined symbol: __multi3` on Clang 18, 21 and 22.

### 47. Give the storage test a consistent stack export

With Clang 21.1.8, Ubuntu LLD 18.1.3 selected as the wasm linker,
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
It fails on the read of `e.__stack_pointer.value` with LLD 18.1.3 and
passes with LLD 22.1.6. Keep `var bytes: Arena[u8]=arena_new(0)` and
`bytes.fill(n, 1)` portable. If the test needs the global, request it
explicitly for the test. A host cannot assume that export exists.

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

The reduction gets `failed certify bounds_eliminated` and
`failed certify no_trap (includes callees)`. Sites 7 and 10 for
`rows[dest+1]` and `rows[dest+2]` report `expression is not directly linearizable in Lean CheckIr (opaque/untracked variable or cast)`.
Keep the stores as written and carry the index facts into each access.

To isolate the three sites in the port, omit the `certify` line and
the destination guard in a copy. With `laser verify FILE --lean --json`
the count falls from 9/12 to 6/12. The extra residuals are the additions
`dest+2`, `dest+3` and the bound on `rows.tail_mut(dest+3)`. The full
function's emitted C has those same three additional checks. The port
build succeeds with runtime checks. Only the explicit claim fails.

### 49. Verify loops that share a function

Run `laser verify FILE --lean` on each of these. All five pass `laser check`.
Each gets `Lean cutpoint check failed. Function not proved.` even with
simple local bounds. These are separate from the range expressions in 11.

| File | Diagnostic fragment | K to keep |
|---|---|---|
| `49-nested-search.lsrk` | `See loops on K lines 5, 7.` | Search inside the dispatch loop before `store.tail(x)` and `continue`. |
| `49-key-cache.lsrk` | `See loops on K lines 8, 14, 21.` | Compare a key in the scan and append it on a miss. |
| `49-scan.lsrk` | `See loops on K lines 4, 6.` | Scan while `i<s.len and s[i]>=48`, then traverse `pos..<end`. |
| `49-prefix-loops.lsrk` | `See loops on K lines 4, 5.` | Copy a byte prefix and a name into the same buffer. |
| `49-full-queue.lsrk` | `See the loop on K line 11.` | Check 30 refusals after filling seven slots. The test gives `"passed":1,"failed":0`. |

A diagnostic naming the failed edge and fact would help decide which
loop to split. In particular, the repeated calls in the last test come
after the loop.

### 50. Identify the compiler used for an audit

The one command in `50-version.txt`, `laser --version`, gives
``error: unknown subcommand `--version``` and exits 2. A build revision
in this output would let a gate record the executable's identity before
checking any K file. The command takes no source.

### 51 to 80. Remaining reductions

Run `laser check FILE` unless a row gives a different command.
Each row quotes the refusal and shows the requested form. Where an
existing spelling is enough, the request is for a shorter form or a hint.

| # | File | Diagnostic | K the port wants |
|---|---|---|---|
| 51 | `51-return-slice.lsrk`, `51-return-literal.lsrk`, `51-project.lsrk` | ``function `get` returns a second-class view without exactly one `project` root parameter (found 0; Law 1a)``. Following that hint gives `K line 1: expected parameter or edit parameter`. | Return `a.take(1)` tied to `project a: Slice[u8]` or return a literal with static storage. |
| 52 | `52-loop-arena.lsrk` | `[LSR1005] cannot consume outer moved value inside a loop body` | Create `var dst: Arena[u8]=arena_new(0)` inside the loop and drop it each iteration. |
| 53 | `53-shift-comparison.lsrk` | ``[LSR0010] mixing operator precedence classes requires explicit parentheses `(...)` `` | Read `x>>2==y` as `(x>>2)==y`. |
| 54 | `54-multiply-assign.lsrk`, `54-divide-assign.lsrk` | `K line 3: invalid assignment target` | Write `cap*=2` and `cap/=2` with checked arithmetic. |
| 55 | `55-literal-tail.lsrk` | `[LSR0107] unsupported call target in K` | Call `b"spritesanother".tail(0).take(7)` directly. |
| 56 | `56-wide-literal.lsrk`, `56-negative-cast.lsrk` | ``integer literal 18446744073709551615 does not fit `u32` `` and ``integer literal -2 does not fit `u32` `` | Type the literal from `as_u64(18446744073709551615)` or the inner cast of `as_u32(as_i32(-2))`. |
| 57 | `57-rebind-view.lsrk` | ``[LSR1013] derived slice/view `text` must be a non-rebindable `let` binding (not `var`)`` | Select either borrowed input with `var text=a` and `if pick: text=b` where both outlive the use. |
| 58 | `58-saturating-cast.lsrk` | ``[LSR0102] unknown K function `f64_to_u32_sat` `` | Saturate to the full unsigned range with `f64_to_u32_sat(x)`. |
| 59 | `59-row-copy.lsrk` | `undefined symbol: memmove` | Return `Twice(a: r, ok: true, b: r)` without a linker dependency. Use the wasm command below. |
| 60 | `60-wide-product.lsrk` | ``[LSR0101] unknown type `u128` `` | Use `a*b` over `u128` for ratios and scaled products. |
| 61 | `61-short-slice.lsrk` | ``[LSR0101] unknown type `u16` `` | Read a code unit directly from `Slice[u16]`. |
| 62 | `62-if-expression.lsrk` | ``[LSR0013] `if` is a statement, not an expression`` | Initialize `let answer=if pick then 1 else 2`. |
| 63 | `63-signed-shift.lsrk` | ``[LSR0117] `>>` is unsigned logical right shift and is forbidden on signed integers (`i32`/`i64`)`` | Unpack `packed>>32`. The hint distinguishes `shr_arith` from a logical shift after conversion. |
| 64 | `64-nested-sum.lsrk` | `[LSR0105] nested outcome has no checked foreign mirror` | Export a position containing `axis: Axis` without replacing the sum by a number. |
| 65 | `65-weak-handle.lsrk` | ``[LSR0101] unknown type `Weak` `` | Check `owner.upgrade()` on a weak foreign handle under an explicit lifetime contract. |
| 66 | `66-format-float.lsrk` | ``[LSR0102] unknown K function `f64_format` `` | Write the shortest round-trip decimal with `f64_format(x:, edit buf:)`. |
| 67 | `67-header-contract.lsrk` | `[LSR0107] contract expression cannot discard a call or checked read` | Write `requires words.len>0 and words[0]>0` with the read guarded by the length. |
| 68 | `68-shared-counter.lsrk` | `K line 1: expected fn or pub fn` | Share a scoped observation counter across owners. The probe tries `var cp_entries: u64=0` outside a function. |
| 69 | `69-element-reference.lsrk` | ``[LSR0005] expected type; found `&` `` | Return `&values[i]` tied to the input lifetime. |
| 70 | `70-indexed-field.lsrk`, `70-field-value.lsrk` | `K line 6: invalid assignment target` and `K line 7: use a simple index and bind the new field value before assignment` | Write `rows[c.slot].next=2` and `rows[slot].next=c.slot+1`. Binding the index first works for a literal value. |
| 71 | `71-edit-field.lsrk` | ``[LSR1003] edit argument `n` of `clear` needs a writable variable`` | Pass `clear(edit n: c.total)` with writeback into the editable record. |
| 72 | `72-callable-field.lsrk` | `K line 2: expected one typed field per line` | Retain `encode: fn(u32) -> bool` in a record. Item 15 tests a parameter. |
| 73 | `73-length-guard.lsrk` | ``cannot prove `name.len >= 4` from cutpoint facts: name.len >= 0`` | Certify `name.len==4 and name.eq_at(0,b"word")`. Use `laser verify FILE --lean`. A separate `if` gives `1/1 sites Lean-certified`. |
| 74 | `74-mask.lsrk` | `bitwise/shift expression is non-linear in Lean CheckIr` | Certify `keys[x&15]` for sixteen elements. Use `laser verify FILE --lean`. |
| 75 | `75-fixed-prefix.lsrk` | ``[LSR0107] unknown method `take_mut` for this receiver`` | Lend `a.take_mut(4)` on a fixed array. `a.as_mut_slice().take_mut(4)` checks. |
| 76 | `76-fail.lsrk` | `K line 2: use an explicit return, binding or assignment` | Propagate an allocation refusal with `if not a.push(1): fail 1`. |
| 77 | `77-constructor.lsrk` | `K line 5: close delimiters on the same line` | Split `Point(x: 0, y: 0)` after the comma. |
| 78 | `78-root/app.lsrk` | ``[LSR0202] unused import `test_one` from module `provider` (Go/Roc hygiene rule)`` | Include a test provider at a graph root without an artificial call to each entry. |
| 79 | `79-elif.lsrk` | `K line 3: use an explicit return, binding or assignment` | Spell the second branch `elif x==0: return 2`, or suggest `else if`, which checks. |
| 80 | `80-widen-add.lsrk` | `integer cast is not directly linearized in Lean CheckIr` | Certify `4294967296+as_u64(n)` for `n: u32` with `laser verify FILE --lean`. These bits are disjoint. Using bitwise OR gives `PROVED (portable K claims and postconditions only)`. |

For 59 use Clang and LLD 18.1.3 together.

```sh
LASER_WASM_CC=clang-18 laser build 59-row-copy.lsrk --target=wasm32 --release -o "$OUT/copy.wasm"
```

The repeated 72-byte row triggers the missing move. Clang 18 with
`-mbulk-memory` via the layout wrapper gives `built 59-row-copy (wasm32 freestanding, -O3, 850 bytes`.
Clang 21 and 22 link this input with their default options.
