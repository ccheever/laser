# Laser K compiler requests from the Exact3 port

[Second trial](#trial-on-compiler-5c29b7f1) · [First trial](#trial-on-compiler-ea114b5a) · [Seam census](#rust-seams-and-waiting-source-lines) · [Open requests by cost](#still-open-most-wanted-first) · [Commands](#reproduce-the-results) · [Additional cases](#additional-requests) · [Workarounds](workarounds.md)

## Trial on compiler 5c29b7f1

[observed] The [second trial](UPDATE9-TRIAL.md) runs
`5c29b7f1bc7648521f20e47ea259720b8582a46b` against the same pin.

**87. The four ports still stop before lowering.** `lower-k` on a K
join that calls `validate_utf8_range`, `sha256_digest` or
`sha256_compress` gives, for example,
``crypto.lsrk: [LSR0102] unknown K function `validate_utf8_range` ``.
The new `--join-beam=std.lsr` builds all five port joins on native64
and wasm32. `laser test` refuses the flag with
`--join-beam: expected lower-k or build FILE.lsrk --join-beam=FILE.lsr`.
`lower-k --join-beam` on the port joins gives
`formatted Beam differs from checked K. Use laser build with --join-beam directly`.
The ports' three-arm replays have no route. The genuinely missing
callee is still refused. See [the lowering break](UPDATE9-TRIAL.md#1-the-lowering-break-request-87).

**17. Lent byte and word inputs reach a native host, and nothing
else does.** The [color seam](repro/trial2-host/color_lent.lsrk)
lends its text and runs from a Rust host on native64. Wasm32 gives
`host operation: borrowed host inputs require a native target`.
`laser test` gives `host operations need standalone check or build --host`.
A [K caller](repro/trial2-host/caller.lsrk) importing the host unit gives
`K line 2: expected fn or pub fn`. A borrowed [record reply](repro/trial2-host/row_reply.lsrk)
gives `use extern fn operation(inputs) -> scalar without a body`.
The three largest host seams free no line. See [host calls](UPDATE9-TRIAL.md#3-host-calls-with-borrowed-data-request-17).

**14. Private sums carry several fixed-width integer and bool fields.**
[The wide payload](repro/14-wide-payload.lsrk) checks. A `SlotId` split
into two `u32` fields and an `f64` carried as `u64` bits pass three arms
and wasm32. A [record](repro/trial2-sums/edit_record.lsrk),
[`f64`](repro/trial2-sums/value_number.lsrk) and
[byte view](repro/trial2-sums/value_text.lsrk) each give
`expected a fixed-width integer or bool payload`. Public sums stay
refused. See [sum payloads](UPDATE9-TRIAL.md#4-sum-payloads-request-14).

## Trial on compiler ea114b5a

[observed] The fleet remains on `3214567e`. The [trial](UPDATE8-TRIAL.md)
compares that pin with `ea114b5aa98ba1f8df6bd15910f314c2e783712d`.
The [command pairs](update8/requests.tsv) give both diagnostics.
The status counts below refer to the fleet pin.

**25. Both explicit targets and plain record results work.**
[OwSnapshot](repro/25-owner-target.lsrk) and
[OrHolder](repro/n25_owner_record_result.lsrk) build with `--owner`
on native64 and wasm32 with `--lean`. Rust and Node callers read the
record. A [record input](repro/25-owner-input.lsrk) still gives
`expected a scalar or one of this owner's private messages (plain records are result-only)`.
Split the input into scalars and reconstruct it inside the method.
A [private message](repro/25-owner-message.lsrk) works on native64.
Wasm gives `Wasm owner build: private owner messages require a native issuing session`.
See the [file results and source joins](UPDATE8-TRIAL.md#owner-inputs).

**17. Standalone scalar host calls work with runtime checks.**
The [files example](repro/17-seam-files.lsrk) builds with `--host` on both targets.
Wasm results must fit 32 bits. The [compressor](repro/17-seam-brotli.lsrk)
gets `host operation: K line 2: host inputs must be integer or bool copies`.
Record inputs and results, sibling imports and owners also fail.
`laser test` and `verify` give `host operations need standalone check or build --host`.
The [host controls](UPDATE8-TRIAL.md#host-calls) have no Pilot or Lean
path. The port still needs tested calls on borrowed data in joined K.

**15. Private functions can forward a named operation and accept a
record argument.** [Forwarding](repro/15-forward.lsrk) and
[record input](repro/15-input.lsrk) each pass all three test arms
and a wasm32 call. A [public visitor](repro/15-seam-query.lsrk) still
gives `[LSR0105] function parameters require a private function. Export a wrapper with a concrete target`.
Caller-selected state, saved callbacks and returned functions remain
outside the tested route. See the [individual cases](#15-operations-selected-at-runtime).

[observed] **Compatibility risk in 87.** `lower-k` rejects unresolved
calls on the trial. That catches the missing initializer and also
[stops five joins](UPDATE8-TRIAL.md#what-builds) which supply standard
functions after lowering.

## Status on compiler 3214567e

[observed] Compiler `3214567e49a7c269f30b969994aa3e2fde1541a2` with its
matching Lean checker. **32 fixed, 57 still open**, including partly
fixed cases. [87](#87-an-unresolved-initializer-after-lowering) returns
success with the wrong byte on native and wasm32. The [seam census](#rust-seams-and-waiting-source-lines)
uses this compiler for all six shapes.

The run covers direct checks of the K entries, all guide examples,
the private unsigned case in 14, local rows in 18, the Lean reductions,
the lowered call in 87, [signed zero in 88](#88-match-rust-float-min-and-max-on-each-target)
and [the cost of the test arms in 89](#89-run-one-test-arm-alone).
Other results retain their measured pins.
The 26 original fixed rows use `9d7587d8`. The joined layout measurement
and compiler test in 46 and 47 use `91ed8193`. The remaining baseline
is `335a4d45`, including the Clang and linker comparisons.

[observed] The item numbers identify the inputs in [repro/](repro/) or the linked port directory.
**Fixed** means the request is answered, including rejection of an
invalid program or documentation of the requested rule. **Changed** means part of the request remains.
**Open** includes language rules that still require a different spelling in K.
Diagnostics pair the code with the message, omitting location and severity
where space is tight. A passing three-arm test compares
native -O3, ASan/UBSan and Pilot. Wasm results come from separate builds and calls.

| # | Request | Status and evidence |
|---|---|---|
| 01 | Compare a variable needle with `eq_at` | **Fixed**. `01-needle-nonliteral.lsrk` gives `"passed":1,"failed":0`. The mixed file gives `[LSR0105] eq_at needle must be a byte slice` and `[LSR0106] expected eq_at(offset, needle) with two positional inputs`. Guard short windows. |
| 02 | Diagnose missing callees | **Fixed** for direct K checks. See 87 for lowered Beam. ``[LSR0102] unknown K function `close` `` and ``[LSR0107] unknown method `starts_with` for this receiver``. |
| 03 | Round constant and literal arithmetic at `f32` precision | **Fixed**. `"passed":4,"failed":0`. Wasm gives `laser_test_fc_const status 0 result 1` and `laser_test_fc_literal status 0 result 1`. |
| 04 | Protect the wasm stack | **Fixed**. `stack frame size (65552) exceeds limit (65536) in 'laser_sf_probe'`. The layout override gives `wasm32 requires --stack-first to protect static data`. |
| 05 | Preserve signed slice elements and type arena bindings | **Changed**. `uint32_t laser_sk_first(LaserSliceI64 s, int64_t *out_ret);` and `status=0 first=-5 expected=-5`. The native [owner](repro/n25_signed_owner.lsrk) also reads and writes signed slices, including `i64::MIN`. The arena header takes `LaserArena * rows`. Rust has `// C only. No Rust ABI for ab_refresh.` Wasm says `Wasm Arena, Pool and Handle values must stay inside a call.` |
| 06 | Enforce the same arena byte budget | **Fixed**. ``pilot=Ok(1500) arm1=`test_ab_1500 0 1500` arm2=`test_ab_1500 0 1500` ``. All five counts agree. Boolean assertions give `5/5 passed`. |
| 07 | Reject duplicate names | **Fixed**. ``[LSR0102] duplicate constant `DC_UNIT` `` and ``[LSR0102] duplicate function `dp_pick` ``. Both checks identify line 2 as the first declaration. |
| 08 | Terminate on a keyword field | **Fixed**. ``[LSR0002] expected field name; found `out` ``. Exit 2 under a six-second, 1 GiB bound. |
| 09 | Use internal arenas and pools on wasm32 | **Fixed**. Native builds both. Calling both operations in one three-arm test gives `"passed":1,"failed":0`. Wasm gives `laser_ar_grow status 0 result 1` and `laser_po_keep status 0 result 1`. |
| 10 | Share records and import library code | **Changed**. `10-contour/app.lsrk` gives `laser_test_closed 0 1`, `10-edit/app.lsrk` gives `laser_test_put 0 1`. Nested fields, flags, floats and simple contracts work on both targets. `10-borrow.lsrk` gives `K line 2: public record fields require a fixed-width integer, float, bool or shared record`. K `use std.sha256` gets `K line 2: unexpected token in K`. |
| 11 | Build loops with computed bounds | **Fixed**. Both bound files give `7/7 CheckIr sites approved by Lean`, the index file `LEAN 3/3`. The `count+1` build succeeds with `1/4 CheckIr sites approved by Lean, 3 residual`. |
| 12 | Lend initialized bytes of a local arena | **Fixed**. Both read and edit tests give `"passed":1,"failed":0`. Wasm gives `laser_test_al_view status 0 result 1` and `laser_test_mut status 0 result 1`. A borrowed parameter is outside this case and gets `[LSR1003] as_slice requires a local owner of type Arena[u8]`. |
| 13 | Raise Pilot fuel and avoid repeated slice copies | **Fixed**. Default `"fuel_exhausted":1`. With `--pilot-fuel 200000000`, `"passed":1,"failed":0,"pilot_fuel":200000000,"fuel_exhausted":0`. Slice test `"elapsed_ms":269.675`. Both native builds pass. Wasm gives `laser_test_pf_large status 0 result 1` and, with a larger stack, `laser_test_pc_probe status 0 result 1`. |
| 14 | Carry data in a sum | **Changed**. Private `i32` and `u32` fields work. [The unsigned case](examples/width/app.lsrk) preserves 2³¹ and 2³²−1 on all three arms and wasm32. `14-wide-payload.lsrk` gives `K line 2: expected a variant name, Variant(field: i32) or Variant(field: u32)` for `u64`. |
| 15 | Pass a function as a parameter | **Changed**. [A named predicate](examples/pred/app.lsrk) passes all three arms and wasm32. `15-wake.lsrk` gives `[LSR0105] function parameters require a private function. Export a wrapper with a concrete target`. [Trial](#trial-on-compiler-ea114b5a) |
| 16 | Declare a trait or generic record | **Open**. Both give `K line 2: expected fn or pub fn`. |
| 17 | Call a host function | **Open**. `extern` gives `K line 2: expected fn or pub fn`. The assembly probe gives `native K build: K line 3: expected a named register or shift below 64, got #0x80`. [Trial](#trial-on-compiler-ea114b5a) |
| 18 | Store arrays in records and owners, use typed rows | **Changed**. Both targets build the [private record](repro/18-array-record-field.lsrk), [owner declaration](repro/18-array-owner-field.lsrk) and [nested imported row edit](examples/local/app.lsrk). `18-flag-local.lsrk` gives `[LSR1003] RsPose.t.x needs a fixed-width numeric type or ordinary numeric record`. `[LSR0102] FixedArray[T, N] requires positive integer length N <= 1048576`. |
| 19 | Link checked `u64` multiplication | **Fixed**. `built 19-u64-multiply-wasm32 (wasm32 freestanding, -O3, 945 bytes`. `laser_mu_product status 0 result 63n` for 7 × 9. Maximum times two returns a nonzero status. |
| 20 | Call for effects | **Changed**. `20-unit-call.lsrk` gives `"passed":1,"failed":0`. Discarding the original `bool` gives `[LSR0105] a call statement must return unit`. |
| 21 | Match an integer | **Open**. `K line 4: handle each variant explicitly with Type.Variant: or Type.Variant(name):` |
| 22 | Assign `o.inner.x` | **Fixed**. `"passed":1,"failed":0` and `laser_test_ns_assign status 0 result 1`. |
| 23 | Shift `u64` by `8*i` with `i: u32` | **Changed**. `"passed":1,"failed":0` and `laser_test_sh_byte status 0 result 1`. The masked count gives ``[LSR0105] binary operands have different integer types: `u64` and `u32` ``. |
| 24 | Supply scalar operations on both targets | **Changed**. `laser_test_fm_mod status 0 result 1`. Floor, truncation and both population counts pass on all arms and wasm. ``[LSR0102] unknown K function `u32_to_f32` ``. |
| 25 | Select an owner target and return a record | **Open**. Both targets with `--owner` give `--target requires check, verify, build or native test on a source file`. `native K build: only scalars and private messages may cross a persistent owner boundary`. [Trial](#trial-on-compiler-ea114b5a) |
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

[observed] Of 45 original items, 26 are fixed, 10 open and 9 changed
with work remaining. Of 44 additional requests, 6 are fixed and 38
still need work. The ranking includes all 57 unresolved requests.

[inferred] Put [89](#89-run-one-test-arm-alone) first because every
seeded fault can incur two native builds. Sweeps took 52% of port CPU
in the 96-thread sample. The dashes mark a ranking based on CPU cost.
Rank the other 56 requests by port directories with evidence of a
workaround, then by reporting lanes, then by item number. A directory
can count for more than one request. For example, 48 has a failing
reproducer and no counted workaround.

[observed] The `origin/port/exact3` snapshot is `b6a8643bd7602b7960bbbec98e671ae44aff42da`.
The [directory counts](#directory-counts) retain the workaround counts
at that snapshot, including local arrays and payloads that now compile.
Two requests use `03cc742837`. Item 87 counts the delivery scan for
undefined calls after lowering. For 88 the signed-zero review supplies
the reports for the five affected lanes. The separate census ranks
the waiting source files at that revision.
**Ports** counts a report together with the indicated source or build
pattern in that directory. **Lanes** counts distinct lanes naming the
problem or adaptation in their records, even without a matching pattern.
A report can cover a broader problem than the failing example, including
forms that now compile. These are estimates of work carried in the tree.
A source match alone cannot establish why the code has that shape.

| Rank | Request | Ports | Lanes | Workaround counted |
|---:|---|---:|---:|---|
| 1 | **89** Run one test arm alone | – | – | Sweeps replay fixed vectors first. Two Clang builds used 94.9% of CPU in the local three-test sample. |
| 2 | **17** Call the host | 132 | 126 | K names for requests, replies, commands, actions, completions, resumptions or host operations. |
| 3 | **16** Support traits and generics | 74 | 68 | Specializations with tag, kind, type ID, operation, token, payload, handle or action fields. |
| 4 | **15** Pass runtime or captured operations | 45 | 46 | Reported open, stateful, retained or typed callbacks with K dispatch, request, callback, token, handle, slot or visitor names. |
| 5 | **26** Prove recursion | 33 | 32 | K uses stacks, frames, depth, cursors or parent links. |
| 6 | **38** Propagate panics | 30 | 27 | Host code raises, catches or resumes a panic, including in the oracle. |
| 7 | **14** Generalize sum payloads | 29 | 29 | Tag, kind, variant or operation fields or tag helpers. |
| 8 | **36** End named loans at last use | 29 | 29 | Shorter scopes or views via `if true`, `as_slice`, `take` or `tail`. |
| 9 | **25** Build portable owners | 28 | 37 | A K `owner` plus a separate `--owner` invocation in a script. |
| 10 | **40** Accept reordered labels or mixed indentation | 21 | 38 | Scripts expand tabs or K supplies ordered labels after a reported ordering problem. |
| 11 | **10** Share records with borrowed data | 20 | 18 | Separate slices and spans, offsets, positions, indices or lengths where a record cannot keep the loan. |
| 12 | **53** Parse shifts in comparisons | 19 | 17 | Parenthesized shifts or masks before comparisons. |
| 13 | **60** Add 128-bit arithmetic | 17 | 17 | Narrower `u64` or `i64` arithmetic for wide values, including limb pairs. |
| 14 | **51** Allow rooted slice results | 15 | 14 | Return or reuse positions and lengths, or reconstruct views with `tail` or `take`. |
| 15 | **27** Provide atomic access | 14 | 14 | Rust atomic types, imports or `fetch_add` in the host or oracle. |
| 16 | **78** Admit test-only root imports | 14 | 13 | Tooling handles `from … import` lines where the report identifies unused imports. |
| 17 | **18** Use local record arrays | 13 | 12 | Local record types, scalar storage or slab views in ports reporting array or row restrictions. |
| 18 | **23** Type compound shift counts | 12 | 15 | A local arithmetic or bitwise result used as the next shift count, or a cast at the shift. |
| 19 | **05** Bind exported arenas | 12 | 11 | Slice interfaces in ports that identify the arena ABI restriction. |
| 20 | **82** Lend more storage between modules | 11 | 11 | Joined arena users with calls between files and a custom wasm stack or shim. Includes the painter contour case. |
| 21 | **52** Allow loop-local arenas | 9 | 9 | Ports reporting allocation moved out of a loop or into a helper retain `arena_new`. |
| 22 | **57** Rebind views | 9 | 9 | Offsets, lengths or fresh views. |
| 23 | **39** Read before taking an edit loan | 8 | 9 | Field copied to a local on the line before an `edit` call. |
| 24 | **54** Add compound multiply and divide | 8 | 8 | Explicit `x=x*y` or `x=x/y`. |
| 25 | **20** Discard non-unit calls | 7 | 10 | `let _=f(…)` with a local declaration of `f` returning a non-unit type. |
| 26 | **42** Evaluate constant calls | 7 | 8 | Separate numeric constants in place of computation at declaration. |
| 27 | **55** Use literal receivers | 7 | 7 | Byte literals bound with `let` or `const`. |
| 28 | **72** Store callables | 6 | 6 | Slots, tags, tokens, requests, dispatch or callback handlers. |
| 29 | **79** Diagnose `elif` | 6 | 6 | Nested, successive or `else if` branches. |
| 30 | **83** Lend an initialized word arena | 6 | 6 | Separate numeric slices, fixed storage or direct arena access in place of a typed view. |
| 31 | **84** Compare a prefix without trapping | 5 | 5 | Length test on the same or previous line as `eq_at(0,…)` after a reported short input. |
| 32 | **88** Match Rust float min and max | 5 | 5 | Comparisons or explicit sign-bit selection on ties between opposite zeros. |
| 33 | **56** Infer cast operand widths | 4 | 10 | Typed wide or negative bindings separate from the conversion. |
| 34 | **70** Allow computed row writes | 4 | 4 | Simple index and bound value in a field assignment. |
| 35 | **58** Saturate to `u32` | 4 | 3 | Signed or wider saturation or an explicit maximum. |
| 36 | **24** Convert `u32` to `f32` | 2 | 2 | `f64_to_f32(u32_to_f64(…))`. |
| 37 | **61** Admit `u16` slices | 2 | 2 | Wider or byte elements for code units. |
| 38 | **63** Explain signed shifts | 2 | 2 | Unsigned conversions or explicit arithmetic shifts. |
| 39 | **64** Export nested sums | 2 | 2 | Numeric kind, tag or axis at the boundary. |
| 40 | **75** Lend a fixed prefix directly | 2 | 2 | `as_mut_slice().take_mut(…)`. |
| 41 | **77** Allow multi-line constructors | 2 | 2 | Multi-field construction on one line. |
| 42 | **59** Lower repeated row copies | 1 | 4 | Build scripts enable `-mbulk-memory`. |
| 43 | **86** Point to a reserved parameter | 1 | 2 | `is_when` in place of `when` after an error at the use. |
| 44 | **62** Support conditional initializers | 1 | 1 | Mutable initialization followed by `if`. |
| 45 | **65** Model weak handles | 1 | 1 | Explicit handle, upgrade or token operations. |
| 46 | **66** Format floating point | 1 | 1 | Decimal digit or formatting routines in K. |
| 47 | **67** Read a header in a contract | 1 | 1 | Element zero read in the body. |
| 48 | **68** Share an observation counter | 1 | 1 | Per-call `msg[9]` and host accumulation. |
| 49 | **69** Return an element by reference | 1 | 1 | Index the original storage at use. |
| 50 | **71** Edit a nested field | 1 | 1 | Copy, edit and commit the result. |
| 51 | **73** Preserve compound length guards | 1 | 1 | Separate length branch. |
| 52 | **74** Prove masked indices | 1 | 1 | Compute the ASCII digit arithmetically with `digit+%87`. |
| 53 | **76** Propagate failure | 1 | 1 | A precondition or explicit push check. |
| 54 | **85** Disambiguate sibling imports | 1 | 1 | Prefix the press target selector with the group name. |
| 55 | **87** Check unresolved calls after lowering | 1 | 1 | The delivery join scans the materialized source for undefined calls. |
| 56 | **21** Match integers | 0 | 0 | No report attributes a chain of comparisons to this restriction. |
| 57 | **48** Track a saved index | 0 | 0 | The high-parameter reduction retains checks. No source workaround in the reports. |

## Rust seams and waiting source lines

[observed] The [census script](seam_census.py) reads `SEAMS.tsv` and
`coverage.csv` at the `origin/port/exact3` revision below. Run `python3 seam_census.py --check` here to
compare the tables with that revision. Run with `--rows` for the
individual joins. A different revision needs matching shape keys.

Count all three states in the census. Only **open** seams contribute
waiting rows. A row is its full `rust_path` across all ledgers. Count
its `rust_lines` once within each kind, request, intersection or union.
**Source** includes rows with `kind=src`. **Partial lines** counts
only the source rows marked `partial` in coverage. The waiting lists
also name 11 complete and 7 untouched source rows. **All** includes
all three statuses plus test, build and example rows. The same row can occur under several requests,
so adding request totals would count some lines twice.

The [plan provider](../plan/SEAMS.tsv) names only `contract/lower` for
its open `CollectionPlan` operation. The [consumer](../contract/lower/SEAMS.tsv)
names `contract/lower/src/origin.rs` for the same payload. Both give
781 lines. Count that path once. The [provider notes](../plan/LEAD-NOTES.md#collection)
identify the missing editable word view in 83.

[inferred] The [classification](seam-shapes.tsv) records one primary
shape per open seam, keyed by crate, kind and name. The groupings use
the seam descriptions, waiting rows and Rust declarations. The line
ranking measures the reach of related requests. A file can also need
other providers, host work or tests. These counts cannot establish how
many lines a compiler change alone would move.

- For callbacks, distinguish an operation passed by a caller (`argument`),
  a call into a particular Rust implementation (`call`), a method supplied by
  an implementation of a trait (`trait`) and a callable kept for later (`slot`).
  A named private K target already works in 15.
- For objects and storage, `owner` covers state kept across operations,
  `host` an external object or resource, and `view` data borrowed from
  another value. A `table` is a retained map or set. Count the boundary
  with its owner in 25. A local table with linear probing already works.
- `generic` groups types parameterized by their elements or keys.
  `variant` covers alternatives carrying data. `arena` groups buffers
  supplied across the host boundary, separately from `word-view` in 83.
- A plain value, a local index, a macro or a re-export alone gives no
  specific request. A dash marks these seams. Requests with no matching
  seam are omitted.

<!-- seam tables -->
**1,714 seams in 38 crates** at `03cc74283750b2001a8b4a514b5df1dc0ce1eae3`.

| Kind | Open | Published | Adopted | Total | Source rows | Source lines | Partial lines | All rows | All lines |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| payload | 222 | 172 | 28 | 422 | 254 | 139,269 | 136,986 | 261 | 141,607 |
| callback | 275 | 124 | 22 | 421 | 292 | 154,733 | 152,749 | 308 | 162,375 |
| storage | 210 | 116 | 32 | 358 | 250 | 127,227 | 125,619 | 267 | 133,926 |
| object | 130 | 116 | 28 | 274 | 261 | 153,089 | 151,829 | 281 | 162,376 |
| map | 103 | 106 | 26 | 235 | 146 | 88,228 | 87,577 | 150 | 90,262 |
| operation | 1 | 3 | 0 | 4 | 1 | 781 | 781 | 1 | 781 |
| All | 941 | 637 | 136 | 1,714 | 506 | 260,943 | 255,667 | 541 | 274,578 |

For 85 open seams the reported line total differs from the sum of the
coverage rows. The tables use coverage throughout.

### Requests by waiting source lines

| Rank | Request | Open | Source rows | Source lines | Partial lines | All rows | All lines |
|---:|---|---:|---:|---:|---:|---:|---:|
| 1 | **25** Persistent owner boundary | 240 | 277 | 157,430 | 155,886 | 297 | 166,903 |
| 2 | **17** Host call | 112 | 184 | 101,537 | 101,294 | 189 | 103,149 |
| 3 | **14** Sum payload | 57 | 120 | 70,105 | 69,659 | 123 | 71,127 |
| 4 | **10** Borrowed field | 40 | 101 | 61,621 | 60,053 | 105 | 63,953 |
| 5 | **16** Trait or generic type | 84 | 117 | 61,291 | 61,291 | 130 | 67,425 |
| 6 | **15** Caller-supplied operation | 89 | 100 | 57,619 | 55,825 | 101 | 58,116 |
| 7 | **05** Arena at the host boundary | 52 | 78 | 45,753 | 44,841 | 81 | 46,232 |
| 8 | **72** Stored callable | 48 | 67 | 36,608 | 36,608 | 73 | 39,362 |
| 9 | **65** Weak handle | 1 | 2 | 906 | 906 | 2 | 906 |
| 10 | **83** Word arena view | 1 | 1 | 781 | 781 | 1 | 781 |
| 11 | **38** Panic | 1 | 2 | 461 | 461 | 2 | 461 |
| – | No specific request | 216 | 253 | 142,003 | 141,014 | 261 | 145,852 |
| – | Union across requests | 725 | 471 | 246,493 | 241,780 | 503 | 259,449 |

### Where each kind appears

| Kind | Request | Shape | Open | Source rows | Source lines | Partial lines | All rows | All lines |
|---|---|---|---:|---:|---:|---:|---:|---:|
| payload | 10 | view | 19 | 43 | 24,439 | 22,871 | 43 | 24,439 |
| payload | 14 | variant | 54 | 111 | 62,524 | 62,078 | 112 | 62,867 |
| payload | 16 | generic | 4 | 13 | 9,987 | 9,987 | 14 | 10,164 |
| payload | – | value | 145 | 190 | 107,528 | 107,259 | 195 | 109,346 |
| callback | 15 | argument | 89 | 100 | 57,619 | 55,825 | 101 | 58,116 |
| callback | 16 | trait | 56 | 83 | 41,367 | 41,367 | 91 | 45,428 |
| callback | 17 | call | 78 | 125 | 70,817 | 70,627 | 129 | 72,307 |
| callback | 38 | panic | 1 | 2 | 461 | 461 | 2 | 461 |
| callback | 65 | weak | 1 | 2 | 906 | 906 | 2 | 906 |
| callback | 72 | slot | 48 | 67 | 36,608 | 36,608 | 73 | 39,362 |
| callback | – | macro | 2 | 7 | 4,241 | 4,241 | 7 | 4,241 |
| storage | 05 | arena | 52 | 78 | 45,753 | 44,841 | 81 | 46,232 |
| storage | 10 | view | 3 | 15 | 9,297 | 9,297 | 16 | 9,755 |
| storage | 16 | generic | 11 | 32 | 15,335 | 15,335 | 37 | 17,081 |
| storage | 17 | host | 4 | 7 | 3,853 | 3,853 | 7 | 3,853 |
| storage | 25 | owner | 108 | 154 | 82,712 | 82,016 | 167 | 88,605 |
| storage | – | value | 32 | 41 | 19,784 | 19,784 | 41 | 19,784 |
| object | 10 | view | 18 | 51 | 33,091 | 33,091 | 54 | 34,965 |
| object | 14 | variant | 3 | 10 | 8,491 | 8,491 | 12 | 9,170 |
| object | 16 | generic, trait | 9 | 20 | 12,529 | 12,529 | 25 | 14,950 |
| object | 17 | host | 30 | 69 | 38,245 | 38,192 | 70 | 38,367 |
| object | 25 | owner | 54 | 149 | 93,930 | 93,017 | 160 | 98,665 |
| object | – | reexport, value | 16 | 31 | 17,548 | 17,254 | 34 | 19,579 |
| map | 16 | generic | 4 | 9 | 4,857 | 4,857 | 12 | 6,394 |
| map | 25 | table | 78 | 111 | 67,670 | 67,445 | 113 | 68,564 |
| map | – | index | 21 | 34 | 21,375 | 20,949 | 34 | 21,375 |
| operation | 83 | word-view | 1 | 1 | 781 | 781 | 1 | 781 |

### Three most frequent shapes in each of two kinds

| Kind | Shape | Request | Open | Crates |
|---|---|---|---:|---|
| callback | argument | 15 | 89 | `android/hybrid`, `apple/tool`, `cli`, `contract/lower`, `contract/syntax`, `engine/core`, `engine/core-plan`, `game/core`, `game/physics/3d`, `game/render-core`, `game/store`, `kernel/style`, `layout/flex`, `loop`, `store/file-host`, `store/web`, `toolchain` |
| callback | call | 17 | 78 | `android/hybrid`, `contract/cli`, `contract/lower`, `contract/syntax`, `engine/core`, `engine/core-engine`, `engine/core-plan`, `forma`, `game/physics/3d`, `game/render-core`, `kernel/style`, `loop`, `store/web`, `web` |
| callback | trait | 16 | 56 | `android/hybrid`, `contract/syntax`, `engine/core`, `engine/core-engine`, `engine/core-plan`, `game/core`, `game/physics/3d`, `game/render-core`, `game/store`, `kernel/style`, `layout/api`, `store/web`, `toolchain` |
| object | owner | 25 | 54 | `apple/tool`, `cli`, `contract/cli`, `contract/lower`, `engine/core`, `engine/core-engine`, `engine/core-plan`, `forma`, `game/core`, `game/physics/3d`, `game/render-core`, `game/store`, `kernel/style`, `layout/api`, `plan`, `store/file-host`, `store/web`, `toolchain`, `web` |
| object | host | 17 | 30 | `android/hybrid`, `apple/tool`, `cli`, `engine/core`, `game/render-core`, `kernel/style`, `loop`, `store/file-host`, `toolchain`, `web` |
| object | view | 10 | 18 | `apple/tool`, `contract/lower`, `engine/core-engine`, `game/core`, `game/render-core`, `game/store`, `kernel/style`, `layout/api`, `toolchain` |

<!-- end seam tables -->

### Reproduce the six shapes

[observed] Compiler `3214567e49a7c269f30b969994aa3e2fde1541a2`.
Run `laser check FILE` from `repro/` except for the owner build below.
The lane links give the sources of the reductions.

| Kind and shape | Blocked operation | Reproducer and diagnostic |
|---|---|---|
| Callback argument | A public query accepts a hit visitor selected by the caller. | [15-seam-query.lsrk](repro/15-seam-query.lsrk) from [physics](../game/physics/2d/repro/visitor.lsrk) gives `[LSR0105] function parameters require a private function. Export a wrapper with a concrete target`. |
| Callback call | K calls the Rust routine that lists files. | [17-seam-files.lsrk](repro/17-seam-files.lsrk) from [the collection host](../store/collection-host/repro/import.lsrk) gives `K line 1: expected fn or pub fn` at `extern fn files`. |
| Callback trait | An engine implementation supplies its own `run` method. | [16-seam-receiver.lsrk](repro/16-seam-receiver.lsrk) from [the engine API](../engine/api/repro/receiver.lsrk) gives `K line 1: expected fn or pub fn` at `pub trait EaEngine`. |
| Object owner | A persistent owner returns a record from a read. | [n25_owner_record_result.lsrk](repro/n25_owner_record_result.lsrk) checks, then the build gives `native K build: only scalars and private messages may cross a persistent owner boundary`. |
| Object host | K calls the external compressor through its byte interface. | [17-seam-brotli.lsrk](repro/17-seam-brotli.lsrk) from [web output](../web/output/repro/measurement.lsrk) gives `K line 2: expected fn or pub fn` at `extern fn brotli_11_22`. |
| Object view | A solver context holds a slice of records. | [10-seam-cold.lsrk](repro/10-seam-cold.lsrk) from [layout jobs](../layout/api/jobs/oracle/repro/cold.lsrk) gives ``[LSR1001] record `ColdPass` field `records` stores a second-class view type (violates Law 1/2)``. |

```sh
laser build n25_owner_record_result.lsrk --release --lean --owner OrHolder --emit-abi "$OUT"
```

Storing a callback is distinct from accepting one at the call site.
[72-seam-looks.lsrk](repro/72-seam-looks.lsrk) from
[game/core](../game/core/looks/repro/looks-value.lsrk) gets
`K line 3: expected one typed field per line` for `same: fn(u64, u64) -> bool`.

## Reproduce the results

[observed] Ubuntu x86-64, Clang 21.1.8, LLD 23.1.5 from the Rust
toolchain and Node 24.18.0 for the `3214567e` run. Earlier measurements
use LLD 22.1.6 unless a comparison specifies another linker.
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
Under test report version 2, `laser test 14-unsigned-payload.lsrk --json`
exits 1 with `"entry_errors":1`, `"status":"rejected"` and `"failed":0`.
`laser test 18-nested-local.lsrk 18-local-edit.lsrk --json` exits 0
with two complete entries and `"passed":2`.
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
  `18-nested-local.lsrk`, `18-imported-array/app.lsrk` and
  `18-local-edit.lsrk` each pass one three-arm test and the wasm call.
  [The combined test](examples/local/app.lsrk) passes the array as
  `edit rows: rows.as_mut_slice()`. It checks the written ID and both
  nested fields. A saved `let w=v.as_mut_slice()` gets
  ``[LSR0107] unknown method `as_mut_slice` for this receiver``.
  In `18-array-of-records.lsrk`, changing 4 to 513 gives
  `[LSR1003] local record arrays exceed 4096 bytes in this function (4104 requested, 4096 left)`.
- **17, 25 and 33**. Add `--check-asm` for `n17_host_call_asm.lsrk`.
  Use `--owner OrHolder` for `n25_owner_record_result.lsrk` and
  `--owner OwSnapshot` for `25-owner-target.lsrk`. With no target, the latter
  and `33-hyphen-file-name.lsrk` with `--check-asm` give
  `native K build: expected a named .lsrk module and valid identifiers`.
  Copying the owner to `holder.lsrk` gives `built holder owner OwSnapshot`
  by default. Both explicit targets fail at the pin and pass on the
  [trial](#trial-on-compiler-ea114b5a). The
  [owner with a declaration sibling](examples/owner/app.lsrk) builds
  using `--owner Store --release --lean --emit-abi "$OUT"`. Adding
  `--paged` gets `experimental native options require a standalone native K module with --emit-abi`.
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

[observed] **20 workaround directories, 18 reporting lanes** for borrowed
fields. [The two-dimensional renderer](../game/2d/BLOCKERS.md) needs
a byte view in a value. Run `laser check 10-borrow.lsrk`.

```text
pub record G2Held:
	bytes: Slice[u8]
```

[The complete input](repro/10-borrow.lsrk) stops at `K line 2: public record fields require a fixed-width integer, float, bool or shared record`.
Pass the bytes separately. Store an offset and length and validate the
range at each use. [The archive](../session/archive/research.md) has
the same need. Item 51 covers a borrowed result.

[observed] A [painter contour](repro/10-contour/app.lsrk) with
`closed: bool` now works by value. `10-flag.lsrk`, `10-nested.lsrk`,
`10-edit/app.lsrk` and `10-contract/app.lsrk` build on native and wasm32.
Append a test for `gs_start(7)==7` to the last entry. It passes all
three arms and wasm32.
The [nested example](examples/nested/app.lsrk) imports a point and a
frame from different providers. The [edit example](examples/edits/app.lsrk)
updates a span and a slice with `requires span.first<dst.len`. These
cases no longer require source joins.

The [same edit with a mask](repro/10-mask/app.lsrk) checks in the
provider alone. `laser check 10-mask/app.lsrk` gives
`[LSR0203] public symbol ops.put cannot be imported into K because shared records and arenas support in or edit arguments, a scalar or shared Copy result and simple u32 or bool preconditions only`.
Move `requires (span.count&1)==0` into a body guard when an ordinary
refusal is acceptable. See [82](#82-lend-more-storage-between-modules)
for the distinct limits on borrowed storage.

[inferred] Allow an imported record to borrow a caller's slice for
the duration of a call and reject any longer escape. Preserve the
provider's precondition on import, including masked counts.

### 15. Operations selected at runtime

[observed] **45 workaround directories, 46 reporting lanes**. Run
`laser check 15-wake.lsrk` on [the game callback](../game/native/BLOCKERS.md).

```text
pub fn wake(handler: fn(u32) -> bool, message: u32) -> bool:
	return handler(message)
```

`[LSR0105] function parameters require a private function. Export a wrapper with a concrete target`.
Adding a caller alone gives the same error. Remove `pub`, add
`fn yes(x: u32) -> bool:` with body `return x==1` and test
`wake(yes, 1)`. That passes the three arms and wasm32.

[The binding printer](../web/bindings/BLOCKERS.md) lends a mutable
Rust callback over typed values. Its [scalar reduction](repro/15-binding.lsrk)
gives ``[LSR0105] `print_stop` needs a concrete call with a named K function``.
A caller selecting a local `fn stop(value: f64) -> u32` works.
`15-function-parameter.lsrk` likewise needs a caller for `cb_apply`.
Use [a named visitor](examples/visitor/app.lsrk) for a choice made
at the call or [a tag](examples/choice/app.lsrk) for a stored finite set.

| Input to `laser check` | 3214567e | ea114b5a |
|---|---|---|
| [15-input.lsrk](repro/15-input.lsrk) | `K line 3: use a scalar, Slice[T] or edit name: Slice[T] in fn inputs` | Accepted |
| [15-forward.lsrk](repro/15-forward.lsrk) | `[LSR0105] a call binding an operation requires an ordinary unshadowed caller` | Accepted |
| [15-save.lsrk](repro/15-save.lsrk) | ``[LSR0102] unknown identifier `accept` `` | Same diagnostic |
| [15-returned.lsrk](repro/15-returned.lsrk) | ``[LSR0005] expected type; found `fn` `` | Same diagnostic |
| [15-recur.lsrk](repro/15-recur.lsrk) | ``[LSR0105] recursive call through `__kfn_5_apply_even` `` | Same diagnostic |

[inferred] Let a caller lend a typed callback with its context to a
public function and let that function forward the loan. A callback that
outlives the call needs ownership and release rules. Item 72 isolates
the stored field. Item 17 covers executing host code.

### Other boundaries

- **23**. `23-masked-count.lsrk` uses `full>>(63-(finish&63))`.
  A mask inside the count still requires a separate typed binding.
  [The web encoder](../web/data/BLOCKERS.md) also hits the width
  mismatch in [`as_u64(n)>>(56-8*j)`](repro/23-shift-count-expr.lsrk).
  Bind `let shift: u32=56-8*j` first. The smaller `significand>>(1074-e)`
  with `e: u32` builds on both targets.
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
| `335a4d45` | `11/13 sites Lean-certified`, exit 1 | `53/83 CheckIr sites approved by Lean, 30 residual` |
| `3214567e` | `11/13 sites Lean-certified`, exit 1 | `53/83 CheckIr sites approved by Lean, 30 residual` |

**Changed**. In the server, native and wasm32 recover all three sites.
Comparing `laser verify FILE --lean --json` on the same source shows
that `ss_scope_append` sites 66, 72 and 73 leave the residual list.
These are `dest+2`, `dest+3` and the bound on `rows.tail_mut(dest+3)`.

The reduction still gets `failed certify bounds_eliminated` and
`failed certify no_trap (includes callees)`. Sites 7 and 10 for
`rows[dest+1]` and `rows[dest+2]` report `no proof slot for the saved store index at the 32-variable limit`.
Omitting the claim and destination guard gives 6/12 on both `9d7587d8`
and `335a4d45`. Preserve the saved index facts under this pressure.
The [split helper](workarounds.md#48-preserve-bounds-for-a-saved-row-index)
gets `14/14 sites Lean-certified`.

### 49. Verify loops that share a function

**Fixed**. `laser verify FILE --lean` reports `LEAN CHECKED` on
all five inputs. Each also builds with `--release --lean` on native and
wasm32. The totals below count certified sites. The compiler keeps the
remaining checks at runtime.

| File | Lean result | K exercised |
|---|---|---|
| [49-nested-search.lsrk](repro/49-nested-search.lsrk) | `1/3 sites Lean-certified` | Search inside dispatch before `store.tail(x)` and `continue`. |
| [49-key-cache.lsrk](repro/49-key-cache.lsrk) | `8/25 sites Lean-certified` | Compare keys in a scan and append on a miss. |
| [49-scan.lsrk](repro/49-scan.lsrk) | `2/3 sites Lean-certified` | Scan while `i<s.len and s[i]>=48`, then traverse `pos..<end`. |
| [49-prefix-loops.lsrk](repro/49-prefix-loops.lsrk) | `7/7 sites Lean-certified` | Copy a prefix and a name into the same buffer. |
| [49-full-queue.lsrk](repro/49-full-queue.lsrk) | `33/34 sites Lean-certified` | Check 30 refusals after seven pushes. `"passed":1,"failed":0`. |

On all three arms and wasm32, `scan(b"12!",0)` returns 6 and
`scan(b"",0)` returns 0. With four words in both slices, two passes,
kind 3 and one word, the search returns 1 at offset 4 and 0 at offset 0.
Inserting `[5]` with ID 7 returns 4294967303. Looking up the same key
with next ID 8 returns 7. The prefix copy returns length 18 with
`X` at offset 17. The two loops now have seven approved sites. The [remainder loop](../game/native/repro/rem.lsrk)
and the [region loop](../web/regions/repro/compiler/cutpoint.lsrk)
also verify with `1/2 sites Lean-certified` each.

### 50. Identify the compiler used for an audit

**Fixed**. The command in [50-version.txt](repro/50-version.txt),
`laser --version`, exits 0 and prints

```text
laser 0.1.0 git=3214567e49a7c269f30b969994aa3e2fde1541a2 source=d0b691ae2ebf924be1a74f5bcc5bb5fd1ba437c63c4567e3c6c717d66f3be666
```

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
| 75 | `75-fixed-prefix.lsrk` | ``[LSR0107] unknown method `take_mut` for this receiver`` | Lend `a.take_mut(4)` on a fixed array. `a.as_mut_slice().take_mut(4)` checks. |
| 77 | `77-constructor.lsrk` | `K line 5: close delimiters on the same line` | Split `Point(x: 0, y: 0)` after the comma. |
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
| 76 | `76-fail.lsrk` | `K line 2: use an explicit return, binding or assignment` | Propagate an allocation refusal with `if not a.push(1): fail 1`. |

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

**Fixed by documentation**. [Writing K](../../../README.md#writing-k)
specifies a `u32` slice length and requires explicit narrowing after a
wide guard. The [archive lookup](../session/archive/repro/wide_loan.lsrk)
builds on both targets. Keep the width check in front of the cast.

```text
if index>=as_u64(bytes.len): return 0
return bytes[as_u32(index)]
```

On bytes 51 and 97, all three arms and wasm32 return 51 and 97 for
indices 0 and 1 and zero for 2, 2³², 2³²+1 and 2⁶⁴−1. For an empty
tail allow equality. A guard alone leaves the type unchanged.
`laser check 81-wide-index.lsrk` and `laser check 81-wide-extent.lsrk`
both give ``[LSR0105] storage index or extent: expected `u32`, found `u64` ``.
See [81 in the guide](workarounds.md#81-guard-a-wide-index-or-extent-before-narrowing).

### 82. Lend more storage between modules

[observed] **11 workaround directories, 11 reporting lanes** for the
combination of arena calls across source files and custom wasm options.
For example, [the origin bridge](../engine/origin-state/bridge.lsrk)
calls [`os_fits`](../engine/origin-state/answers.lsrk) with an editable
arena. Its [wasm build](../engine/origin-state/oracle/km.py) sets a
1 MiB stack. The [painter](../gpu/painter/types.lsrk) also supplies a row
that works by value and fails as a slice. Run
`laser check 82-flag-row/app.lsrk`.

```text
from "types.lsrk" import gp_Contour
pub fn copy(src: Slice[gp_Contour], edit dst: Slice[gp_Contour]) -> bool:
	if src.len==0 or dst.len==0: return false
	dst[0]=src[0]
	return true
```

[The sibling](repro/82-flag-row/ops.lsrk) gets
`[LSR1003] Slice[gp_Contour]: gp_Contour.closed needs a fixed-width numeric type or ordinary numeric record`.
With the [numeric span](examples/rows/types.lsrk) from
[game/store](../game/store/types.lsrk), [the copy](examples/rows/ops.lsrk)
writes 2 and 7 and returns false for an empty source on both targets.
The [local `FixedArray[GsSpan, 2]`](repro/18-imported-array/app.lsrk)
also passes on both targets. See 18 for nonnumeric fields.

[The arena example](repro/10-arena/app.lsrk) passes the three arms
and gives `laser_test_add 0 1` on wasm32. [The dash helper](examples/arena/ops.lsrk)
also pushes into a caller's `Arena[u32]`. Adding a stack size to the
first build isolates a second limit.

```sh
laser build 10-arena/app.lsrk --release --target=wasm32 --wasm-ld-arg=-zstack-size=1048576 -o "$OUT/loan.wasm"
```

`Wasm arena loans between modules exclude custom shims and linker arguments`.
A `--wasm-shim` also gets this message. Keep the helper in the same
compilation unit if the build needs these options.

[inferred] Allow a shared row with a flag to keep its field types
when lent. Permit an explicit stack size and compatible shims when
the arena stays inside a wasm call. The count measures the latter
combination. It gives no separate frequency estimate for flag fields.

### 83. Read and edit initialized words of an arena

[observed] [The word tape](../contract/cli/emit/repro/word_tape.lsrk)
passes a mutable view to another function. `laser check 83-edit.lsrk`
gives ``[LSR0107] unknown Arena method `as_mut_slice` ``.
[History](../web/history/BLOCKERS.md) and [shapes](../web/shapes/BLOCKERS.md)
need only a read. `laser check 83-read.lsrk` gives
``[LSR0107] unknown Arena method `as_slice` ``. The read also fails
for `Arena[u64]` and [signed depths](../layout/grid/lanes/oracle/loan-depths.lsrk).

[inferred] Lend `a.as_slice()` and `a.as_mut_slice()` over initialized
words of a local `Arena[u32]` with the same loan rules as bytes in 12.
Today the caller supplies a slice or a private helper reads the arena.

### 84. Return false on a short prefix

[observed] [Local authentication](../modules/packages/local-auth/BLOCKERS.md)
checks the length first. `laser check 84-short-prefix.lsrk` gives
``[LSR0107] unknown method `starts_with` for this receiver``.

[inferred] Let `bytes.starts_with(b"auth")` mean
`bytes.len>=4 and bytes.eq_at(0,b"auth")`. That spelling gives false
for `b"a"` and `b"auto"`, true for `b"auth"` and `b"author"` on all
three arms and wasm32. Item 01 covers a checked window at an offset.

### 85. Disambiguate sibling imports

[observed] [Web regions](../web/regions/BLOCKERS.md) prefixes a
draft selector to distinguish it from the literal action helper.
`laser check 85-alias/app.lsrk` gives
``K line 2: invalid or duplicate imported name `press_targets` ``.
Remove the first import and its call to isolate the alias syntax.
The remaining import gives `K line 1: expected a comma between imported functions`.

[inferred] Accept `from "draft.lsrk" import press_targets as draft_press_targets`
beside the literal import. Rename the draft provider and its use to
`web_regions_press_targets` and import it under that name. Their sum is 3 on the
three arms and wasm32.

### 86. Point to a reserved parameter

[observed] `laser check 86-when.lsrk` gives
``K line 2: [LSR0013] expected expression; found `}` `` on a function
that returns its `when` parameter. [Web regions](../web/regions/name_guards.lsrk)
uses `is_when`. The renamed test returns 42 for 42 on all four runs.

[inferred] Identify the reserved name at its declaration on line 1.
The source ends at `return when` and has no closing brace.

### 87. An unresolved initializer after lowering

**Open**. The [delivery input](repro/delivery-undefined-call.lsrk)
calls `missing_initializer` on a zeroed array. Direct `laser check`
and `laser build` of the K file give ``[LSR0102] unknown K function `missing_initializer` ``.
The [lowering sequence and Rust caller](repro/delivery-undefined-call.md)
give `check probe.lsr: OK` on the resulting Beam and `Ok(1) [0]`
on native. The destination starts at 255. The wasm32 call returns
status 0, result 1 and byte 0. Both builds accept the unresolved call.

Append this provider to the K file before lowering and repeat.

```text
fn missing_initializer(edit h: FixedArray[u32,8]) -> bool:
  h[0]=7
  return true
```

Both runs now return byte 7 with the same status and result.
[Delivery](../delivery/research.md#additional-audit-checks) caught
two missing streaming digest routines and checks for undefined calls
in [the join](../delivery/oracle/check.py). Its one directory and lane
count only the lowered path. Direct K diagnostics are covered in 02.

On `5c29b7f1` `lower-k` refuses the unresolved call, with its line on
the joined route. It also refuses the standard functions the four
ports join after lowering. Run a joined test with the K file and a
Beam fragment, for example
`laser test app.lsrk --join-beam=std.lsr --json`, on all three arms.

### 88. Match Rust float min and max on each target

**Open**. For `f32` and `f64`, lower `min` and `max` to the same native
code as Rust on the same target. Pilot should give the host target's
answer. Failing that, expose a compile-time target constant K can
branch on.

[observed] On x86-64 the [Rust probe](repro/88-zero-ties.rs) built with
`rustc 1.100.1 -O` returned the second zero for both operations at both
widths. Its LLVM 23.1.5 IR uses `nsz` on `llvm.minimumnum` and
`llvm.maximumnum`. The [output](repro/88-zero-ties.txt) gives six sign
bits per row, in order of first input, second input, `f32` min and max,
then `f64` min and max. A 1 means negative. Comparing the values with
`==` would hide every difference.

[observed] The [K comparisons](repro/88-zero-ties.lsrk) always keep the
second zero. All four tests pass against the saved output on both native
arms, Pilot and wasm32. The arm64 review reports `-0` for min and `+0`
for max in **both** orders of unlike zeros. Substituting those expectations
on x86-64 gives `"passed":2,"failed":2` on the three arms. Only `test_01`
and `test_10` fail. This is a replay of the reported rule.

Regenerate the expectations on each host before testing K. The diff
shows which answers differ from the saved x86-64 run.

```sh
rustc -O --crate-name zero_ties 88-zero-ties.rs -o "$OUT/probe"
"$OUT/probe" > "$OUT/host.txt"
diff -u 88-zero-ties.txt "$OUT/host.txt" || test "$?" = 1
sed '/^pub fn test_/,$d' 88-zero-ties.lsrk > "$OUT/host.lsrk"
awk '{
  printf "pub fn test_%s%s() -> bool:\n", $1,$2
  printf "\treturn signs(a: %s,b: %s,min32: %s,max32: %s,min64: %s,max64: %s)\n", $1,$2,$3,$4,$5,$6
}' "$OUT/host.txt" >> "$OUT/host.lsrk"
laser test "$OUT/host.lsrk" --json
```

[observed] The interim method in `WORKAROUNDS.md` (R4, item 5) passes
`cfg!(target_arch = "aarch64")` from the Rust adapter into K. K holds both
tie rules. Each host's `check.sh` runs the optimized probe on all four
pairs and checks K against fresh local vectors (R2). The
[libm helpers](../base/libm/selection.lsrk) `base_fmin` and `base_fmax`
each fix one tie choice.

[observed] The review identifies five directories in five lanes at
`03cc742837`. Count the comparisons or explicit tie handling for
[solver/row.rs](../game/physics/2d/solver/row.lsrk),
[painted lib.rs](../painted/scene.lsrk),
[gp_less](../gpu/painter/raster.lsrk) and two separate engine ports,
[data.rs clocks](../engine/core-engine/data/clock.lsrk) and
[carried.rs](../engine/core-engine/fields/controls.lsrk).
The count measures sites needing the rule. It does not assume all
five adapters already pass the target flag.

### 89. Run one test arm alone

**Open**. Let `laser test` run just one named arm, `pilot`, `native-o3`
or `native-asan-ubsan`. Pilot alone should need no Clang. Keep the
three-arm default and name the arm actually run in the `--json` result.

[observed] On compiler `3214567e`, `laser test 89-test-arm.lsrk --arm pilot --json`
exits 2 with `unexpected test option: --arm`. The [option parser](../../../crates/laser-cli/src/test_cmd/mod.rs)
has no arm selector. The [three tests](repro/89-test-arm.lsrk) pass by
default. Replace `return limit` with `return x` in a scratch copy.
Only `test_above` fails. Pilot reports `Ok(0)` and both native arms
report `test_above 0 0`. Any one detects this fault.

[observed] On the local 24-thread x86-64 host with Clang 21.1.8, run
from `repro/` with the compiler on `PATH`.

```sh
/usr/bin/time -f 'wall=%e user=%U system=%S' laser test 89-test-arm.lsrk --json
```

After one warm-up, alternate five ordinary runs with five runs timing
the [native builds](../../../crates/laser-cli/src/test_cmd/native.rs).
All ten reports give `"passed":3,"failed":0` and a complete entry.
The ordinary runs had median wall time **4,024 ms** (3,350–10,007)
and median CPU **350 ms** (316–404). The host was busy. The table
gives arithmetic means for the five instrumented runs only.

| Work per invocation | Wall ms | CPU ms |
|---|---:|---:|
| `native-o3` compile and link | 805.4 | 137.5 |
| `native-asan-ubsan` compile and link | 2,790.8 | 203.3 |
| Everything else, including Pilot and both native executions | 26.4 | 18.2 |
| Full `laser test` | 3,622.7 | 359.0 |

Time the whole command with a monotonic clock and Linux `wait4` user
plus system CPU, including descendants. For the split, a `clang` wrapper
on `PATH` timed `/usr/bin/clang` the same way, grouping by the `-o`
basename. Subtract the two sequential builds from each total. They used
**94.9%** of CPU in this sample. Pilot runs inside `laser`. Its time
cannot be isolated by child accounting.

[observed] The separate 96-thread host sample at 18:50 Pacific on
2026-12-15 attributed 52% of port CPU to mutation and seeded-fault
sweeps. Inside sweeps, Clang accounted for 24% of the machine's CPU
and `laser` for 12%. Those figures cover more work than this input.

[observed] The mutation sweep instructions in `WORKAROUNDS.md` use
`kmutate --fast 'CMD' --run 'FULL'`. First replay just this file's fixed
vectors through K against recorded Rust answers. Skip rebuilding Rust,
generating a large corpus and running unrelated tests. Both commands
must pass on the unchanged tree. Stop each fault at the first failure
and run the full check only on survivors. Each remaining survivor
needs a vector or a recorded equivalence.

### 90. Name the trap in native test failures

**Open**. When a native arm traps, name the trap in the failure row as
Pilot does, and do not report that arm's run as a success.

[observed] On `5c29b7f1` and `3214567e`,
`laser test 90-native-trap-row.lsrk --json` fails `test_take_past_end`
on all three arms. Pilot gives
`Err("Trap(Bounds { detail: \"slice.take(4294967295) out of bounds (len=4)\" })")`.
Both native arms give `test_take_past_end 1 1` beside
`"o3_success":true,"checked_success":true`. Status 1 is
`LASER_TRAP_BOUNDS`. Built with `@export_abi` on `count`, the
[driver](repro/90-native-trap-driver.c) prints `status 1 out 77` for
the call past the end and `status 0 out 4` for an accepted one.

[observed] Three reviews read such rows as Pilot trapping while the
native arms returned. They are the
[work-slice mutant](repro/90-short-work.lsrk) of `engine/core-regions`
(`test_short_work 1 0`), a wrapping guard in `engine/core-plan/links`
and [eq_at](../web/design/repro/eq_at.lsrk) in `web/design`
(`test_overrun 1 0`). In each case every arm traps. Through the C ABI
the work-slice call returns status 1 and leaves the word after its
window unchanged.

Until then, read the native row as `NAME STATUS VALUE` and look up a
nonzero status in `laser_rt.h`.

### 91. Identify the body in build provenance

**Open**. Add a hash of the checked program, not only its interface, to
the provenance line of the generated `.c`, `.h` and `.rs`.

[observed] Build [the input](repro/91-body-hash.lsrk) with
`laser build 91-body-hash.lsrk --release --lean --emit-abi "$OUT/a"`.
Change `40` to `41` on line 3 and build again into a new directory.
All six generated files say
`provenance: Lean CheckIr (no sites), lsri_hash=ff3f076eadd26ef312bd11be266655c3079a35ecb5c4a2040c4e83b3d7f78c1d`,
also with a fresh cache. The `obj:` path printed by the build changes,
and the second `.c` holds `41`. A mutation sweep cannot tell a mutant
build from the original by the provenance line. Hash the staged source
instead, as `web/split` does.

## Directory counts

[observed] The tree under `examples/exact3/` has 480 `research.md` and
49 `BLOCKERS.md` files in 480 directories. Combine the records by parent
directory. Attribute each tracked file to its nearest such ancestor so
a parent does not inherit a subport's work. The scan covers 7,847 K
sources plus Python, shell, JavaScript, Rust and order files. Exclude
`vendor`, `repro`, `repros`, `probes`, `limits` and `failures` directories.
Strip `//` comments from K. Tests and build adapters count because
the port maintains them.

Use the most frequent `Merge lane` label for each record in the
first-parent log, including merge diffs against the first parent.
Both records of a directory agree on the lane. There are 307 distinct
lane labels. To inspect the inputs from `examples/exact3/` run

```sh
git log b6a8643bd7 --first-parent --diff-merges=first-parent --format='::%h %s' --name-only --relative -- ':(glob)**/research.md' ':(glob)**/BLOCKERS.md'
```

[observed] The 25 `BLOCKERS.md` files changed since `0b618a2e6`
include the held slice in `game/2d` (10), callback inputs in `game/native`
and `web/bindings` (15), the shift and `elif` in `web/data` (23, 79),
a loan retained across a write and a multiline constructor in
`contract/lower/expressions` (36, 77), and a fixed prefix in
`contract/types` (75). Items 83 to 86 give the extra reductions.
A missing provider in a partial join does not establish a compiler fault.

[inferred] Read diagnostic codes, feature names and workaround descriptions
in context. For the three cross-file and callback requests use these
narrower tests.

- **10**. Require a report of a slice or view that cannot be kept in a
  record, plus separate slice and span or position fields or parameters.
  A source join, nested record or boolean field alone adds nothing.
- **15**. Look for runtime selection, caller state, captured, retained,
  public or typed callbacks. Check K for the dispatch or adapter names
  in the ranking. Exclude a closed predicate, comparator or visitor
  alone. The same port can also need a stored field (72) or host call (17).
- **82**. Require a report describing assembly of sources and arena
  use, an `edit` arena parameter with a call from another file, and a
  build using `--wasm-ld-arg` or `--wasm-shim`. Count a lane once.
  These reports describe code that still needs review before splitting.
  They do not all report the new compiler diagnostic.

Source and build matches can belong to different paths in a directory.
The estimates can miss differently named adaptations and include
unrelated uses. The assignments below expose each judgment.

[observed] Without the report requirement, the code patterns reach
further. In 146 directories `let _=` discards a call with a local non-unit
signature. In 62 directories `f64_to_f32(u32_to_f64(` occurs directly,
and 260 use `.as_mut_slice().take_mut(`. In 326 directories two consecutive
one-line `if x==N: return …` cases on the same name precede a default
return. None of the reports identifies integer `match` as the reason.

<details>
<summary>Directories with a match, their lane and the request numbers counted</summary>

Count rows in **Ports** and distinct values of **Lane** in **Reports**
for each number. Paths start at `examples/exact3/`. A dash means no match.

| Directory | Lane | Ports | Reports |
|---|---|---|---|
| `agent/mcp` | `agent-mcp` | 17 27 | 17 27 |
| `android/hybrid` | `android-hybrid-lead` | 17 61 78 | 17 61 78 |
| `android/shell` | `android-shell` | 17 27 60 | 17 27 60 |
| `android/tool` | `android-tool` | 15 17 84 | 15 17 84 |
| `apple` | `apple-lead` | 17 25 | 17 25 40 |
| `apple/auth` | `apple-auth` | 38 | 17 38 |
| `apple/images` | `apple-images` | 14 15 17 25 | 14 15 17 25 |
| `apple/inputs` | `apple-inputs` | 17 | 17 86 |
| `apple/origin` | `apple-origin` | 15 17 25 | 15 17 25 |
| `apple/stamp` | `apple-stamp` | 16 17 84 | 16 17 84 |
| `apple/tool` | `apple-tool-lead` | 17 | 17 40 |
| `apple/tool/diagnostics` | `apple-tool-g-diagnostics` | 17 | 17 25 40 |
| `apple/tool/selection` | `apple-tool-lead` | 17 79 | 17 79 |
| `apple/tool/symbols` | `apple-tool-g-symbols` | 55 | 40 55 |
| `apple/transport` | `apple-delivery-and2` | 17 | 17 |
| `apple/world` | `apple-world` | 10 15 16 17 23 27 38 | 10 15 16 17 23 27 38 |
| `apps/caltrain` | `apps-duo-lab-rust-and2` | 16 | 16 |
| `apps/harness` | `apps-caltrain-data-and3` | 17 | 17 |
| `auth/door` | `auth-door` | 05 15 17 27 36 | 05 15 17 27 36 |
| `auth/oauth` | `auth-oauth` | 05 10 16 17 20 40 | 05 10 16 17 20 40 |
| `auth/test-idp` | `idp-fixture-studio` | 17 82 | 17 82 |
| `base` | `base` | 40 | 40 |
| `base/libm` | `base-libm` | 23 | 23 |
| `base/toml` | `base-toml` | 16 39 51 | 16 39 51 |
| `canvas` | `canvas-vector` | 40 53 54 | 40 53 54 |
| `canvas-painter` | `canvas-painter` | 14 16 | 14 16 |
| `canvas-painter/dash` | `canvas-painter-dash` | 25 52 | 25 52 |
| `cli` | `cli-lead` | 17 | 17 |
| `cli/catalog` | `cli-lead` | 17 | 17 |
| `cli/fix` | `cli-lead` | 17 | 17 |
| `cli/governs` | `cli-governs` | 17 | 17 |
| `cli/op` | `engine-small` | 26 | 26 |
| `cli/parse` | `cli-lead` | 17 51 | 17 51 |
| `color` | `color` | 40 | 40 |
| `contract/certify` | `contract-certify-and1` | 26 60 | 26 60 |
| `contract/certify-validator` | `api-small` | 26 60 | 26 60 |
| `contract/cli` | `contract-cli-lead` | 17 78 | 17 78 |
| `contract/cli/assertions` | `contract-cli-g-assertions` | 51 | 51 |
| `contract/cli/bake` | `contract-cli-g-bake` | 17 | 17 |
| `contract/cli/emit` | `contract-cli-g-emit` | 36 83 | 36 83 |
| `contract/cli/forma_edit` | `contract-cli-g-forma_edit` | 57 | 57 |
| `contract/cli/modules` | `contract-cli-g-modules` | 10 | 10 |
| `contract/cli/profiles` | `contract-cli-g-profiles` | 26 | 26 40 |
| `contract/cli/projection` | `contract-cli-g-projection` | 26 82 | 26 82 |
| `contract/cli/publish` | `contract-cli-g-publish` | 17 54 55 57 | 17 54 55 57 |
| `contract/lower` | `contract-lower-lead` | 17 | 17 53 |
| `contract/lower/assets` | `contract-lower-g-assets` | 17 | 17 |
| `contract/lower/collections` | `contract-lower-g-collections` | 38 | 38 40 |
| `contract/lower/expressions` | `contract-lower-g-expressions` | 15 26 36 40 77 | 15 26 36 40 77 |
| `contract/lower/sources` | `contract-lower-g-sources` | 17 | 17 |
| `contract/lower/styles` | `contract-lower-lead` | 20 26 53 | 20 26 53 |
| `contract/lower/warnings_layout` | `contract-lower-g-warnings_layout` | 26 | 25 26 |
| `contract/syntax` | `contract-syntax-lead` | 14 15 26 36 40 57 78 | 14 15 26 36 40 57 78 |
| `contract/syntax/decl` | `contract-syntax-g-decl` | 36 39 | 36 39 |
| `contract/syntax/expr` | `contract-syntax-g-expr` | 26 | 26 |
| `contract/syntax/tree` | `contract-syntax-g-tree` | – | 40 |
| `contract/syntax/view` | `contract-syntax-g-view` | 15 17 26 | 15 17 26 |
| `contract/syntax/walk` | `contract-syntax-g-walk` | 16 26 | 16 26 |
| `contract/types` | `contract-types-lead` | 51 54 57 75 78 | 20 40 51 54 57 75 78 |
| `contract/types/algebra` | `contract-types-lead` | 17 | 17 |
| `contract/types/data` | `contract-types-lead` | 14 | 14 |
| `contract/types/patterns` | `contract-types-lead` | 51 | 51 |
| `contract/types/routes` | `contract-types-lead` | – | 40 |
| `data/seam` | `data-seam` | 15 16 17 38 51 65 72 | 15 16 17 38 51 65 72 |
| `delivery` | `delivery-pilot` | 14 17 40 87 | 14 17 40 87 |
| `engine/api` | `engine-api` | 16 18 | 16 18 |
| `engine/core` | `engine-core-lead` | 25 51 | 25 51 |
| `engine/core-cost` | `engine-core-cost` | 16 17 | 16 17 |
| `engine/core-data` | `engine-core-data` | 25 42 84 | 25 42 84 |
| `engine/core-engine` | `engine-core-engine-lead` | 16 17 38 51 53 57 78 | 16 17 25 38 51 53 57 78 |
| `engine/core-engine/data` | `engine-core-engine-g-data` | 88 | 88 |
| `engine/core-engine/fields` | `engine-core-engine-g-fields` | 88 | 40 88 |
| `engine/core-engine/native` | `engine-core-engine-g-native` | – | 40 |
| `engine/core-engine/snapshot` | `engine-core-engine-g-snapshot` | 15 | 15 25 |
| `engine/core-engine/state` | `engine-core-engine-g-state` | 17 | 17 20 56 |
| `engine/core-engine/viewport` | `engine-core-engine-g-viewport` | 17 | 17 |
| `engine/core-engine/windows` | `engine-core-engine-g-windows` | 15 17 27 38 | 15 17 27 38 |
| `engine/core-eval` | `engine-core-eval` | 15 17 36 | 15 17 36 |
| `engine/core-fetch` | `engine-core-fetch` | 05 | 05 |
| `engine/core-http` | `engine-core-small` | 17 | 17 |
| `engine/core-layout` | `engine-core-layout` | 14 26 64 | 14 26 64 |
| `engine/core-link` | `engine-core-link` | 72 | 72 |
| `engine/core-plan` | `engine-core-plan-lead` | 17 25 39 68 70 | 17 25 39 68 70 |
| `engine/core-plan/bytecode` | `engine-core-plan-g-bytecode` | – | 56 |
| `engine/core-plan/catalogue` | `engine-core-plan-g-catalogue` | 10 17 | 10 17 |
| `engine/core-plan/display` | `engine-core-plan-g-display` | – | 56 |
| `engine/core-plan/links` | `engine-core-plan-g-links` | 17 36 | 17 36 56 |
| `engine/core-plan/lists` | `engine-core-plan-g-lists` | 36 | 36 |
| `engine/core-plan/native` | `engine-core-plan-g-native` | 15 17 72 | 15 17 72 |
| `engine/core-plan/paint` | `engine-core-plan-g-paint` | 16 36 73 | 16 36 73 |
| `engine/core-plan/session` | `engine-core-plan-lead` | 15 17 25 | 15 17 25 |
| `engine/core-plan/sites` | `engine-core-plan-g-sites` | – | 56 |
| `engine/core-regions` | `engine-core-regions` | 10 15 26 38 51 | 10 15 23 26 38 51 |
| `engine/cost` | `engine-cost` | 16 17 27 | 16 17 27 |
| `engine/origin-start` | `engine-origin-start` | 27 | 16 27 |
| `engine/origin-state` | `engine-origin-state` | 82 | 82 |
| `engine/partition-writer` | `engine-partition-writer` | 16 17 | 16 17 |
| `engine/slice` | `slice-painted-host` | 16 | 16 |
| `engine/worker` | `engine-worker` | 17 | 17 |
| `explore` | `explore-actor` | 16 | 16 |
| `explore-engine` | `explore-engine` | 14 16 17 | 14 16 17 |
| `filesystem` | `filesystem` | 15 17 36 82 | 15 17 36 82 |
| `forma` | `forma-lead` | 17 36 54 78 | 17 36 54 78 |
| `forma/edit` | `forma-g-edit` | 17 82 | 17 82 |
| `fs` | `fs` | 16 17 53 54 55 | 16 17 53 54 55 |
| `game/2d` | `game-2d` | 05 10 15 40 55 58 | 05 10 15 40 55 58 |
| `game/3d` | `game-3d-lead` | 78 | 25 78 |
| `game/asset` | `game-asset` | 17 | 17 |
| `game/asset-bake` | `game-asset-bake` | 17 26 | 17 26 |
| `game/audio` | `game-audio` | 17 | 17 |
| `game/bench` | `game-clips-scene` | 38 | 38 |
| `game/camera` | `game-camera` | 15 16 17 | 15 16 17 |
| `game/collide` | `game-collide-steer` | 17 38 | 17 38 |
| `game/collide/rigid` | `game-collide-rigid` | 36 60 | 36 60 |
| `game/core` | `game-core-lead` | 14 16 17 18 38 78 | 14 16 17 18 38 78 |
| `game/core/archives` | `game-core-g-archives` | 17 36 | 17 36 |
| `game/core/content` | `game-core-g-content` | 15 16 26 66 | 15 16 23 26 66 |
| `game/core/delivery` | `game-core-g-delivery` | 16 39 42 | 16 39 42 |
| `game/core/events` | `game-core-g-events` | 36 51 | 36 51 |
| `game/core/frames` | `game-core-g-frames` | 10 16 17 38 40 83 | 10 16 17 38 40 83 |
| `game/core/history` | `game-core-g-history` | 38 | 38 59 |
| `game/core/looks` | `game-core-g-looks` | 16 | 16 |
| `game/core/motion` | `game-core-g-motion` | 17 | 17 |
| `game/core/pages` | `game-core-g-pages` | 16 | 16 |
| `game/core/pose` | `game-core-g-pose` | 18 | 18 |
| `game/core/queue` | `game-core-g-queue` | 55 57 | 55 57 |
| `game/core/saves` | `game-core-g-saves` | 36 62 | 36 62 |
| `game/core/schema` | `game-core-g-schema` | 38 | 38 |
| `game/core/views` | `game-core-g-views` | 16 71 79 | 16 71 79 |
| `game/data` | `game-data` | 14 15 16 23 36 38 74 | 14 15 16 23 36 38 74 |
| `game/durable` | `store-small` | – | 25 |
| `game/foresight` | `game-collide-steer` | 16 17 | 16 17 |
| `game/fx` | `game-fx` | 25 38 60 | 25 38 60 |
| `game/host` | `game-host` | 16 60 | 16 60 |
| `game/hosted` | `game-hosted` | 15 | 15 |
| `game/input` | `game-input` | 20 | 20 |
| `game/math` | `game-math` | 39 42 | 39 42 |
| `game/mesh-gen` | `game-sound-and3` | – | 15 |
| `game/mount` | `game-mount` | 15 16 17 27 | 15 16 17 27 |
| `game/music` | `game-spatial-music` | – | 59 |
| `game/native` | `game-native` | 15 16 17 24 60 | 15 16 17 24 60 |
| `game/physics/2d` | `game-physics-2d` | 16 88 | 16 88 |
| `game/physics/3d` | `game-physics-3d-lead` | 15 64 | 15 64 |
| `game/physics/core` | `game-physics-core` | 16 60 | 16 60 |
| `game/physics/sources` | `game-physics-sources` | 15 16 72 | 15 16 72 |
| `game/player` | `game-kin-id-player` | 17 27 | 17 27 |
| `game/playtest` | `game-playtest` | 15 16 17 26 | 15 16 17 26 |
| `game/render-core` | `game-render-core-lead` | 10 14 16 18 38 40 42 | 10 14 16 18 25 38 40 42 58 |
| `game/render-core/producer` | `game-render-core-lead` | 58 | 58 |
| `game/render-core/records` | `game-render-core-lead` | 58 | 58 |
| `game/render-core/storage` | `game-render-core-lead` | 16 36 | 16 36 |
| `game/replay` | `game-replay` | 56 | 25 40 56 |
| `game/save-check` | `game-mesh-and3` | – | 15 17 |
| `game/scenario` | `game-scenario` | 14 36 | 14 36 40 |
| `game/scene-text` | `game-scene-text` | 60 | 60 |
| `game/session` | `game-session` | 14 15 17 40 79 | 14 15 17 40 79 |
| `game/spatial` | `game-spatial-music` | 05 82 | 05 25 82 |
| `game/starter/2d` | `game-web-pictures-and3` | 17 56 | 17 56 |
| `game/steer` | `game-collide-steer` | 38 | 38 |
| `game/store` | `game-store-lead` | 10 16 17 23 25 36 38 51 67 69 78 83 | 10 16 17 23 25 36 38 51 67 69 78 83 |
| `game/tiles` | `game-tiles` | 16 | 16 |
| `game/web` | `game-web` | 23 27 | 23 27 |
| `gpu/device` | `gpu-device` | 27 | 27 |
| `gpu/metal` | `gpu-metal-lead` | 17 78 | 17 78 |
| `gpu/painter` | `gpu-painter` | 82 88 | 82 88 |
| `gpu/vulkan` | `gpu-vulkan-lead` | 17 25 | 17 25 |
| `gpu/vulkan/clock` | `gpu-vulkan-lead` | 60 | 60 |
| `gpu/vulkan/readings` | `gpu-vulkan-lead` | – | 25 |
| `gpu/vulkan/workers` | `gpu-vulkan-lead` | 15 17 | 15 17 |
| `gpu/wgpu` | `gpu-wgpu` | 15 17 | 15 17 |
| `grants` | `grants` | 18 53 | 18 53 |
| `host/linux` | `host-linux` | 05 17 58 | 05 17 58 |
| `host/macos` | `host-macos` | 16 17 | 16 17 |
| `host/terminal` | `host-terminal` | 17 | 17 |
| `host/tui-stub` | `host-tui-stub-lead` | 10 17 | 10 17 |
| `host/tui-stub/kernel` | `host-tui-stub-lead` | 53 | 53 |
| `host/windows` | `host-svg-file-and1` | – | 17 |
| `js/admit` | `js-admit` | 26 39 | 26 39 |
| `js/api` | `js-intl-pack-and2` | 14 16 17 25 | 14 16 17 25 |
| `js/ibex` | `js-ibex` | 15 17 26 36 | 15 17 26 36 40 |
| `js/intl` | `js-intl` | 36 | 36 |
| `js/value` | `js-value` | 14 26 38 | 14 26 38 |
| `kernel/schema` | `kernel-schema` | 26 36 | 26 36 |
| `kernel/style` | `kernel-style-lead` | 14 38 | 14 38 |
| `kernel/style/calc` | `kernel-style-lead` | 53 54 | 23 53 54 |
| `kernel/style/effects` | `kernel-style-lead` | 53 | 53 |
| `kernel/style/gradients` | `kernel-style-lead` | 38 | 38 |
| `kernel/style/properties_text` | `kernel-style-lead` | – | 38 |
| `kernel/style/roles` | `kernel-style-lead` | 53 | 53 |
| `kernel/style/shapes` | `kernel-style-lead` | 51 | 51 |
| `kernel/style/timelines` | `kernel-style-lead` | 40 | 40 |
| `layout/api` | `layout-api-lead` | 14 16 17 18 20 40 53 59 60 | 14 16 17 18 20 40 53 59 60 |
| `layout/api/graph` | `layout-api-g-graph` | – | 25 |
| `layout/api/leaf` | `layout-api-g-leaf` | 16 | 16 |
| `layout/api/lengths` | `layout-api-g-lengths` | 17 | 17 |
| `layout/api/lists` | `layout-api-g-lists` | 10 | 10 |
| `layout/api/observe` | `layout-api-g-observe` | 17 | 17 |
| `layout/api/scene` | `layout-api-g-scene` | 38 | 38 |
| `layout/api/tree` | `layout-api-g-tree` | 10 15 16 17 38 | 10 15 16 17 38 59 |
| `layout/api/txn` | `layout-api-g-txn` | 15 16 53 | 15 16 40 53 |
| `layout/block` | `layout-block-lead` | 17 26 | 17 26 |
| `layout/columns` | `layout-columns` | 17 20 25 56 77 | 17 20 25 56 77 |
| `layout/corpus` | `layout-corpus-lead` | 25 | 25 |
| `layout/corpus/columns` | `layout-corpus-lead` | – | 17 |
| `layout/corpus/engine` | `layout-corpus-lead` | 38 | 38 |
| `layout/corpus/flex` | `layout-corpus-lead` | 38 | 38 |
| `layout/flex` | `layout-flex-lead` | 16 18 40 60 | 16 18 25 40 60 |
| `layout/flex/frame` | `layout-flex-lead` | 16 17 | 16 17 25 |
| `layout/flex/item` | `layout-flex-lead` | 26 63 | 26 63 |
| `layout/flex/support` | `layout-flex-lead` | 18 | 18 |
| `layout/grid` | `layout-grid-lead` | 14 16 25 27 36 60 75 82 83 | 14 16 25 27 36 60 75 82 83 |
| `layout/grid/geometry` | `layout-grid-g-geometry` | 20 | 20 |
| `layout/grid/place` | `layout-grid-lead` | 25 | 25 |
| `layout/grid/sizing` | `layout-grid-g-sizing` | 25 82 | 25 82 |
| `layout/grid/support` | `layout-grid-lead` | 17 25 | 17 25 |
| `layout/grid/tracks` | `layout-grid-g-tracks` | 14 52 60 82 | 14 52 60 82 |
| `layout/shapes` | `layout-shapes` | – | 20 |
| `layout/unit` | `layout-unit` | 14 | 14 |
| `loader` | `loader` | 36 40 | 36 40 |
| `location` | `location` | 16 42 | 16 42 |
| `logic/abi` | `logic-abi` | 05 25 | 05 25 |
| `loop` | `loop-lead` | 10 78 | 10 78 |
| `loop/process` | `loop-g-process` | 17 | 17 |
| `loop/units` | `loop-lead` | 40 54 78 | 40 54 78 |
| `markdown` | `markdown` | 18 38 39 | 18 38 39 |
| `model` | `model` | 16 26 53 | 16 26 53 |
| `modules/builtins-parity` | `modules-small` | 16 | 16 17 |
| `modules/documents-parity` | `modules-small` | – | 17 |
| `modules/door` | `modules-door` | 16 17 25 70 76 | 16 17 25 42 70 76 |
| `modules/doubles` | `modules-doubles-and3` | 17 | 17 |
| `modules/packages/auth-session` | `modules-packages-local-auth-and2` | 10 16 84 | 10 16 84 |
| `modules/packages/background` | `modules-packages-background` | 17 | 17 |
| `modules/packages/clipboard` | `modules-packages-clipboard` | 05 16 17 53 | 05 16 17 53 |
| `modules/packages/device` | `modules-packages-media-and3` | 05 16 17 | 05 16 17 |
| `modules/packages/keyboard` | `modules-packages-local-auth-and2` | 10 16 | 10 16 |
| `modules/packages/local-auth` | `modules-packages-local-auth-and2` | 10 15 16 17 84 | 10 15 16 17 84 |
| `modules/packages/local-server` | `modules-packages-local-server` | 16 17 23 | 16 17 23 |
| `modules/packages/media` | `modules-packages-media-and3` | 05 16 17 | 05 16 17 |
| `modules/packages/notifications` | `modules-doubles-and3` | 17 | 17 |
| `modules/packages/oauth` | `modules-doubles-and3` | 15 17 | 15 17 |
| `modules/packages/photos` | `modules-packages-media-and3` | 16 | 16 |
| `modules/packages/sign-in` | `modules-packages-media-and3` | 16 | 16 |
| `modules/packages/webview` | `modules-packages-webview` | 23 53 | 23 53 |
| `modules/schema` | `modules-schema` | 14 16 17 | 14 16 17 |
| `modules/subtle-crypto` | `modules-small` | – | 17 |
| `motion` | `motion-lead` | 14 15 17 20 27 78 | 14 15 17 20 27 78 |
| `num` | `num` | 14 16 | 14 16 |
| `painted` | `slice-painted-host` | 88 | 88 |
| `plan` | `plan-lead` | 16 25 26 38 52 | 16 25 26 38 52 |
| `plan/analysis` | `plan-analysis` | 23 | 23 56 |
| `plan/code` | `plan-code` | 25 | 25 |
| `plan/kernel-helpers` | `plan-kernel-helpers` | 17 36 | 17 36 |
| `plan/observe` | `engine-core-small` | – | 84 |
| `plan/schema` | `plan-schema` | – | 40 |
| `plan/semantics` | `plan-g-semantics` | 14 17 52 70 | 14 17 25 52 70 |
| `plan/texts` | `plan-texts` | 16 17 42 52 | 16 17 42 52 |
| `plan/values` | `plan-values` | 25 38 51 52 | 25 38 51 52 |
| `route` | `route` | 14 18 26 27 | 14 18 26 27 39 |
| `scene` | `scene` | 17 38 | 17 38 |
| `sdui/host` | `sdui-host` | 53 | 53 |
| `sdui/server` | `sdui-server` | 14 53 | 14 53 |
| `sdui/wire` | `sdui-wire` | 26 | 26 |
| `secrets` | `secrets` | 25 | 25 |
| `semantics/difftest` | `semantics-difftest-lead` | 60 | 60 |
| `semantics/difftest/compare` | `semantics-difftest-lead` | 26 | 26 |
| `session` | `session-lead` | 17 55 | 17 55 |
| `session/api` | `session-api-and1` | 15 16 17 | 15 16 17 |
| `session/archive` | `session-g-archive` | 10 17 | 10 17 |
| `session/carriers` | `session-g-carriers` | 15 | 15 |
| `session/host` | `slice-painted-host` | 14 16 17 | 14 16 17 |
| `session/host/engine` | `session-api-and1` | 15 17 | 15 17 25 |
| `session/ios` | `session-ios` | 17 | 17 |
| `session/verify/api` | `api-small` | 26 | 16 26 |
| `session/waits` | `session-g-waits` | 17 57 82 | 17 57 82 |
| `session/web` | `session-web` | 10 15 17 | 10 15 17 |
| `store/api` | `store-small` | 25 | 25 |
| `store/collection` | `store-collection` | 14 18 25 36 51 56 57 | 14 18 25 36 40 51 56 57 |
| `store/collection-api` | `store-collection-api` | 16 17 23 | 16 17 23 |
| `store/collection-host` | `store-collection-host` | 16 17 25 36 70 | 16 17 25 36 70 |
| `store/conformance` | `store-conf-sqlite` | 15 | 15 |
| `store/file-host` | `store-file-host-lead` | 17 40 42 53 60 79 | 17 40 42 53 60 79 |
| `store/files` | `store-small` | 17 23 | 17 23 |
| `store/memory` | `store-small` | – | 25 |
| `store/operation` | `store-operation` | 15 16 23 36 72 | 15 16 23 36 72 |
| `store/sqlite` | `store-conf-sqlite` | 17 | 17 |
| `store/web` | `store-web-lead` | 39 51 53 55 | 39 51 53 55 |
| `studio` | `studio` | 14 16 17 | 14 16 17 |
| `text/coretext` | `text-coretext` | 05 16 17 61 | 05 16 17 61 |
| `text/engine` | `text-engine-lead` | 15 16 17 18 25 52 53 54 63 72 78 79 | 15 16 17 18 25 52 53 54 63 72 78 79 |
| `toolchain` | `toolchain-lead` | 15 17 | 15 17 |
| `toolchain/web-bake` | `toolchain-web-bake` | 16 17 | 16 17 |
| `trust` | `crypto` | 40 | 40 |
| `vector` | `canvas-vector` | 24 36 | 24 36 |
| `web` | `web-lead` | – | 40 |
| `web/bindings` | `web-g-bindings` | 15 | 15 |
| `web/chunks` | `web-g-chunks` | 60 | 60 |
| `web/css` | `web-g-css` | 18 | 18 |
| `web/data` | `web-g-data` | 17 23 40 79 | 17 23 40 79 |
| `web/draw` | `web-g-draw` | 17 26 52 | 17 26 52 |
| `web/events` | `web-g-events` | 14 17 | 14 17 |
| `web/expressions` | `web-g-expressions` | 10 | 10 |
| `web/facts` | `web-lead` | 10 | 10 |
| `web/history` | `web-g-history` | 05 17 57 83 | 05 17 57 83 |
| `web/lower` | `web-g-lower` | 26 40 | 26 40 |
| `web/modules` | `web-g-modules` | 17 | 17 |
| `web/motion` | `web-motion` | 17 | 17 |
| `web/pages` | `web-g-pages` | 40 | 40 |
| `web/records` | `web-g-records` | 17 | 17 |
| `web/regions` | `web-g-regions` | 85 86 | 85 86 |
| `web/routespec` | `web-g-routespec` | 15 | 15 |
| `web/routing` | `web-g-routing` | 17 | 17 |
| `web/shapes` | `web-g-shapes` | 83 | 83 |
| `web/styles` | `web-g-styles` | 17 38 | 17 38 |
| `web/viewport` | `web-g-viewport` | 26 52 | 26 52 |
| `web/windows` | `web-g-windows` | 26 | 26 |

</details>
