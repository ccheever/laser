# Porting exact-color

The [interface](README.md) covers 1,721 Rust source lines. K owns all
three modules. The [coverage ledger](coverage.csv) separately records
950 lines of Rust tests. The only state that survives a call belongs to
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
native and Wasm32 library builds each report 1,076 of 1,336 sites approved
by Lean, 260 residual. The native object including test probes reports
1,089 of 1,349. The Wasm replay reports 1,349 of 1,685, 336 residual.
The separate verify JSON reports ok and certify_ok, with 151 of 203
functions verified and 279 entries labeled errors in its static analysis.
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
masks, bytes and binary64 bits. NaNs compare canonically. The matrix
replay additionally checks the private primary coordinates.

Of 3,400 vectors, 831 come from the 22 Rust tests. The remainder use
boundary cases, a literal corpus, profiles, pixel sweeps and seeded
draws. All 119 vector blocks plus the K-only storage test passed under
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
component from two missing components. A mutation counts only when all
three arms execute and return false for the same test.

Integration removes the Rust color functions and direct dependencies.
The [adapter](oracle/adapter/lib.rs) retains type layouts and allocates
the requested Rust return values. Its static metadata comes from K.
The original test file is byte-compared and the motion tree checked
recursively. Motion exercises actual CSS parsing and conversion calls
through the public API. Its other tests also run, so the total includes
cases which do not exercise color.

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
  mutations and restarted at dc92ac9b. The new integer-only record
  imports cannot carry the floating components or record parameters.
  A module probe gave `--target requires a standalone K or Beam source file`
  and then `public record fields require a fixed-width integer` without
  the target option. There was no duplicate declaration or join this
  capability could eliminate. Minimal examples are in the lane's
  BLOCKERS.md.

## Consolidated results

The expanded suite rejected 41 of 41 seeded changes. Vector block 94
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

## One baseline run on macOS arm64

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
