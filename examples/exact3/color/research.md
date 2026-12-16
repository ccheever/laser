# Porting exact-color

The [interface](README.md) covers 1,718 Rust source lines. K owns all
three modules. The [coverage ledger](coverage.csv) separately records
949 lines of Rust tests. The only state that survives a call belongs to
the caller. There is no host protocol or cancellation path.

## From a hue arc to the conversion pipeline

The first K slice matched 32,768 Rust hue results bit for bit. Lean
approved four of four sites including its test. Removing equality from
the longer arc's nonpositive branch failed test_color_hue_arcs on each
arm. The hash dispatch copied from examples/color checks the entire
spelling after a hit. The lower-case, upper-case and suffixed forms
of all 148 names matched Rust. Changing red's low byte failed its test.

The earlier trial also supplied scanning, matrix, transfer and blend
kernels. K here joins those steps, parses components, publishes complete
values, diagnoses bad inputs and serializes output. Repairs reparse the
whole candidate. For mixed RGB percentages a finite scaled number may
be replaced by zero because only reparsing success is observable.
Variable-length text uses the caller's storage. Local fixed arrays
hold decimal digits and trigonometric reduction terms.

Initially I copied and prefixed the binary64 reader from examples/decimal
and implemented exact-num::js locally with integer margins. The merge
brought the number lane's K port. I deleted both local implementations
and vendored the seven required files unchanged at
[cb780bfc](vendor/num/SNAPSHOT), including UTF-8 validation. No numbered
base helper was required. The early text comparison reported 10,000
insertions. Ten made invalid UTF-8 and could never reach the Rust &str
entry point. The direct check now reports 9,990 compared strings. The K
storage test independently exercises malformed bytes and retries.

Conversion uses the libm 0.2.16 reductions and coefficients needed by
color, with [upstream notices](LIBM-LICENSE.txt). The cube root uses
integer comparisons at rounding boundaries. K's square root, remainder
and rounding primitives complete the arithmetic. No host transcendental
callbacks are needed. The power helper is specialized for the curve
exponents. Intermediate rounding, signed zero and the order of matrix
products matter. The native C build disables contraction.

## Evidence and limits

See [evidence.json](evidence.json) for the compiler pin, source hashes,
commands, counts for each test group and the mutation witnesses. The
native and Wasm32 library builds each report 1,097 of 1,369 sites approved
by Lean, 272 residual. The native object including test probes reports
1,115 of 1,387. The Wasm replay reports 1,529 of 1,900, 371 residual.
The separate verify JSON reports ok and certify_ok, with 156 of 215
functions verified and 287 entries labeled errors in its static analysis.
These diagnostics include potential arithmetic overflow. The build's
site counts above are the Lean approval and residual counts.
Approval is conditional on entry assumptions. Dynamic guards remain
and Lean does not prove termination, output equality or generated code.

The rule change came after initial hand ports of only 12 of 22 groups.
The test file therefore counts as replayed. [harvest.py](oracle/harvest.py)
instruments a scratch copy's calls and executes all its assertions.
[harvest.rs](oracle/harvest.rs) links the original crate for public
operations. It reads the four private matrices and private number and
PQ functions from the pin. A named end marker separates each test's
calls. Each vector has a little-endian length, operation, inputs and
answer. The stream retains duplicates, order, tags, lengths, missing
masks, bytes and binary64 bits. All comparisons check NaNs by
class, including the 29 triples read through the ABI. The matrix
replay additionally checks the private primary coordinates.

Of 4,701 vectors, 831 come from the 22 Rust tests. The remainder use
boundary cases, a literal corpus, profiles, pixel sweeps and seeded
draws. All 159 vector blocks plus 12 K-only tests passed under
native -O3, ASan/UBSan with checks, Pilot and Node's WebAssembly engine.
The standalone native [comparison](oracle/compare.rs) additionally
matched 30,000 libm probes, 2,048 triples across 18 spaces and 15 mixing
spaces, 15,360 combinations of two missing masks, space and hue method,
32,768 seeded mixes and 1,872 method parses. This larger sweep runs on
native only. It cannot establish equivalence for all inputs or targets.

In the first mutation run 39 of 40 changes failed as expected. The
survivor printed `Unconfirmed P3 to sRGB` and `112/112 passed`, followed
by `AssertionError`. The earlier byte cases masked a bypassed matrix
after quantization and clipping. I kept that change in the seed set
and added 128 pixels in each direction. I also separated one missing
component from two missing components. A replay mutation counts only when all
three arms execute and return false for the same test.

Integration removes the Rust color functions and direct dependencies.
The [adapter](oracle/adapter/lib.rs) retains type layouts and allocates
the requested Rust return values. Only Rust constants use generated K
results. The constructor and metadata calls run through K. The adapter
loses const construction and its buffers must fit the u32 ABI.
The original test file is byte-compared and the motion tree checked
recursively. Motion exercises actual CSS parsing and conversion calls
through the public API. Its other tests also run, so the total includes
cases which do not exercise color.

## Compiler Update 7

The merge at 03cc742837 left all three source rows complete and
the test row replayed. The unedited check first stopped with
`ValueError: unexpected compiler pin 3214567e49a7c269f30b969994aa3e2fde1541a2`.
I refreshed the manifest from K_PIN and the two actual binaries in a
scratch archive. The existing full run then passed, including the 53
regression mutations and both integration suites. The check still
requires the declared pin, the binary identities and 89 Rust digests.

Compared with 378c10b8, Lean approved two fewer sites in the unchanged
library. Comparing spans and kinds isolates the products `n*32` and `m*32`
in num_exact at vendor/num/decimal.lsrk lines 109 and 110. The replay
lost three approvals overall. It also retains a check for `count*8` in
color_replay_profile at oracle/replay.lsrk line 48. The previous replay
log has totals only. The lane's BLOCKERS.md gives the diagnostics and
reproducer. Guards remain active at all residual sites.

The expanded [native comparison](oracle/generated.rs) runs one million
cases for each of six text paths. The CSS generator combines function
names, profiles, channels, separators, alpha forms, nesting, broken
delimiters and control characters. Other generators vary word counts,
ASCII case, units, exponents, bytes and unknown names. Invalid UTF-8
is tested separately in K. The byte sweep covers all 256 values and
132 malformed sequences. The size probes include one million bytes of
profile name suffix, whitespace or decimal digits, and one million
nested opening and closing parentheses. The largest theoretical u32
slices were not allocated. The float probes rotate both zeros, the
two infinities, NaN and the smallest positive subnormal through
arguments including alpha and t. They add 360 mixes.

The adapter check records the ordered K symbols after a successful
ABI status. The [instrumentation](oracle/observe.py) seeds an early
return at each adapter entry in a separate scratch copy. A replay of
the first answer would pass a value-only comparison. The missing call
trace detects the bypass. The check exercises 24 public functions
and two numeric test probes. It checks one witness per entry. In a
separate negative control, I replaced the XyzD50 path in Space::name
with the original Rust answer. The observer stopped with
`missing or unexpected K calls for ["color_name"]`. Other inputs are
covered separately by the differential and original suites.

A clean archive passed `./check.sh k` with the lane and Rust tree
variables unset. I also altered copies of the successful JSON report.
The reader rejected all nine changes, including an invalidated entry,
a missing test, a second path and a missing execution mode.

## Shared color sampling

Kernel style needs the authored stop and interpolation records for
gradient.rs, gradient/placed.rs, style/wide.rs and style/border.rs.
The [distribution](shared/color_sample.lsrk) selects whole K
declarations from the existing join, removes the foreign export
annotations and publishes the four records and seven functions in
[EXPORTS.md](EXPORTS.md). This keeps the parser and vendored number
snapshot out of the consumer. The original library and coverage
ledger stay unchanged. The generated copy earns no additional lines.

With compiler 3214567e on macOS arm64, `./check.sh shared` built an
importing client for both the arm64 and x86-64 data profiles. Each
passed 21 tests on optimized native, ASan/UBSan, Pilot and Wasm32.
Four client tests exercise the public fields, adjacent segments,
premultiplication and tags. The other 17 blocks replay 258 committed
Rust rows through the import, covering 3 constructors, 26 conversions,
214 mixes and 15 mappings. The Wasm builds each recorded 366 of 475
sites approved by Lean. This tests both profiles on one computer.

In a separate copy I changed color_fill to retain the missing value
when only one side lacked the channel. test_adjacent_segments returned
false on all three native test arms. The middle stop needed different
red and alpha values on the two sides, with the original mask intact.

## Failures and authoring friction

* Cargo in the full workspace reported `failed to get ibex-bc as a dependency of package exact-js-ibex`
  and `can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
  [reference.py](oracle/reference.py) projects the relevant lock entries
  and workspace release settings into scratch. The isolated original
  passed 22 tests. This leaves the rest of the workspace untested.
* `ar: illegal option -- D` and `ar rcsD failed (exit status: 1)` led
  to compiling the generated C directly. The standalone link reported
  `Unknown attribute kind (105)` for Rust LLVM 22 bitcode read by Apple
  LLVM 21. Rust thin LTO as in the release profile fixed it. The binding
  error `E0308`, expected ColorPixel and found &ColorPixel, was fixed by
  passing that small record by value.
* Writing a tolerance as 1e-9 produced `invalid lowered Beam [LSR0001]` at the exponent's `e`.
  The plain decimal 0.000000001 worked. Named fields required declaration
  order even with labels. `[LSR0109] expected constructor field` for
  alpha was followed by `[LSR0105]` mismatches. I put alpha first.
* `Lean certify gate failed on color (283 residual site(s)): function 136 failed Lean cutpoint check`
  propagated to callers. Splitting the reducer still gave 279 residual
  sites with a failed cutpoint at function 139. Passing size directly
  to the reverse sum and deriving count inside let Lean check the loop.
* The initial vector replay returned `76/111 passed`. A representative
  failure was `FAIL test_color_vectors_8: pilot=Ok(1)` with
  `test_color_vectors_8 1 0` on both native arms. Empty diagnostic text
  exposed a bounds trap in the harness. Checking lengths and comparing
  bytes by index fixed it. The initial Wasm link gave three instances of
  `undefined symbol: __multi3`. The reducer takes its 24-bit digits as
  u32 and widens for multiplication.
* The compiler changed during a check. I stopped that run after 13
  mutations and restarted on the then-current build. The new integer-only record
  imports cannot carry the floating components or record parameters.
  A module probe gave `--target requires a standalone K or Beam source file`
  and then `public record fields require a fixed-width integer` without
  the target option. There was no duplicate declaration or join this
  capability could eliminate. Minimal examples are in the lane's
  BLOCKERS.md.

## Audit reruns

The first audit prompted a strict NaN comparison. Before the first
repair 28 raw triples differed. A scalar transfer lost the payload of
7ff8000000000001 and cbrt left 7ff0000000000002 signaling. The first
Linux comparison, under Rosetta, disagreed on the saturation sign for
HSL [f64::MAX, inf, -inf]. Matching that build's instruction choices
did not generalize. On x86-64 hardware, the second auditor saw
`compare.rs:389` fail for DisplayP3 [inf, -inf, NaN]. Both outputs
contained three NaNs. We now compare NaNs by class everywhere and
have removed the packed-lane overrides. The original guest log is
historical in cb3660c5. The second audit confirmed the 12 signed-zero
differences separately. Those remain exact.

Before that comparison the second audit hit
`ValueError: unexpected compiler pin 378c10b8` and then
`error[E0463]: can't find crate for exact_color`. The previous
check assumed the old Cargo layout. The new runner consumes rlib and
metadata paths from Cargo JSON and checks both tool versions against
the hashed reference toolchain file. See [pins.json](oracle/pins.json).

An added libm probe failed block 128 for log of the smallest positive
subnormal. HLG only supplies positive normal arguments. The private
helper now scales subnormals by 2^54 and subtracts 54 from the exponent.
The first private angle-tail check failed test_color_moderate_reduction.
The original test input took the direct path. The corrected high word
0x3ff921fb takes the intended second reduction and detects an unnecessary
third refinement.

Adding a hue guard inside the certified blend path gave
`color_blend_endpoints failed certify no_trap`. The public entry now
checks the method and the blend calls the private arithmetic after
checking its own inputs. [guards.py](oracle/guards.py) exposes the
actual preconditions as test-only predicates so Pilot can inspect
negative cases without aborting. Native and Wasm calls separately check
the ABI statuses.

## Mutation sampling

The recorded kmutate run used compiler
`378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe` once per joined file
and once on the alternative data constant. Update 7 changed no
implementation file, vector block or K test, so the sample is retained. The checked native build used the copied K and committed
vectors. Of 786 changes, 494 were refused initially. This includes
build refusals under kmutate's definition. Additional observations
rejected 137 of the remaining 292. The [ledger](mutation-survivors.tsv)
lists the other 155 by file, line and one-based character position on
the line. 127 affect vendored files. The equivalence scope is observable
color behavior. Other exports in the number snapshot can have different
behavior if called independently. The separate 53-seed regression run
requires actual false results on all three arms.

One comparison in color_pow changes only at an exact tie between the
low correction plus 8.008566259537294e-17 and z-high, with z equal to
1024. I instrumented that equality in a scratch K build. Of the twelve
curve exponents, six are above one and can reach overflow. For each I
tested 65,536 adjacent binary64 values on each side of the nearest
double to 2^(1024/p), plus the center. The outer values bracketed
overflow in all six cases. Of 786,438 inputs, 1,795 gave z equal to
1024 and none tied on the correction. This is bounded evidence for the
curve exponents, with no claim for arbitrary powers.

## Consolidated results

The [audit response](AUDIT-RESPONSE.md) identifies the new witnesses.
All 53 regression seeds failed three-arm replay. Block 38 caught all seven of the
reviewer's survivors, including ProPhoto exactly at 2^-9. Block 97
caught the original P3 bypass. Blocks 34 and 18 caught the two different
missing-channel errors. Each witness is recorded by name in the evidence.

The unchanged color suite passed 22 of 22 on the original and again
through K. The dependent exact-motion passed 47 unit tests, one bounded
motion test and 225 integration tests, 273 in total.

## Baseline protocol

Run `./check.sh bench` once. The css-oklab-pixel workload parses two
of four rotating CSS strings, mixes in Oklab at 257 repeating fractions,
converts the linear result to an sRGB pixel and consumes all four channels.
The [same caller](oracle/bench.rs) runs 10,000 iterations per process.
Use three raw pairs, alternating which implementation starts. Compare
elapsed nanoseconds inside the loop including input and checksum costs.
Check every checksum. Report the median paired ratio and range only as
a description of these samples. The order reversal and within-arm spread
give a limited noise check on this shared host. The process peak RSS from
macOS time -l includes runtime, libraries and stack. It cannot isolate
per-call allocation. The K time includes the Rust boundary and the
shipping Rust build may inline across crates. Keep the shipping Rust
implementation in place regardless of this single baseline.

## Pre-audit baseline on macOS arm64

These are the original three pairs, before the audit changes to the
matrix calculations and adapter. They do not measure the current build.

```text
css-oklab-pixel 10000 iterations
pair arm elapsed_ns max_rss_bytes checksum
1 rust 5415375 2146304 2e6da8b4714f59f3
1 k 42568834 2097152 2e6da8b4714f59f3
2 k 30481834 2097152 2e6da8b4714f59f3
2 rust 6026666 2162688 2e6da8b4714f59f3
3 rust 5411917 2162688 2e6da8b4714f59f3
3 k 30586208 2097152 2e6da8b4714f59f3
```

The median paired K/Rust time ratio was 5.65×,
with a range of 5.06× to 7.86×. The first K sample
was markedly slower than the next two. Every pair favored Rust on
elapsed time. All six checksums agreed. Process peak RSS was 2,097,152
bytes for K and 2,146,304–2,162,688 for Rust. This small RSS difference
does not establish an allocation advantage. The cost of the K integer
cube root, generated checks and ABI calls remains unseparated.
