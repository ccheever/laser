# Ibex3 bytecode in Laser K

This experiment ports the shared IBC v2 decoder for 64-bit hosts. It
leaves the engine checkout untouched. See [LLP 0045](../../../llp/0045-ibex3-port.research.md)
for the two tested revisions, limitations, panel review and results.

Build Laser in release mode with its Lean checker available. In a
separate Ibex3 checkout build the matching compiler with
`cargo build --release --locked -p ibex-compiler-cli`. From Laser's root
run the following with Python 3, rustup toolchain 1.99.1 and the engine's
dependencies cached. Set `LASER_LEAN_CHECK` if needed.

```sh
python3 examples/ibex3/bytecode/compare.py ../ibex3
python3 examples/ibex3/bytecode/compare.py ../ibex3 --forced
python3 examples/ibex3/bytecode/compare.py ../ibex3 --bench
```

The driver creates a temporary Cargo package, uses the engine's real
typed decoder as the reference and wires its unchanged disassembler
to the generated K bindings. Rows and typed values are compared separately.
The optional benchmark prints one line per pair (app, case, process,
sample, Rust ns, K ns), then allocator events and peak live bytes.
The `table` control shares K's format data. It is a speed comparison only.

[Raw paired measurements](timings.csv) use the pinned 59ad00ab engine.
Original means the source at 60c1b2018. Revised uses the grouped tests
and byte rows from [the language trial](../../../llp/0045.000-reading-port-code.research.md).
Left is Rust and right is K except in the control, where both columns
repeat a Rust walk. Every time is in nanoseconds for the entire app.
Use `RUSTFLAGS="-C overflow-checks=on"` for the checked Rust sensitivity run.
Both implementations are experimental in the matched table comparison.

## Extracting the opcode offset

`python3 examples/ibex3/bytecode/compare.py ../ibex3 --split-width --bench`
uses a temporary two-file K project. The count and PC walks both call
a reader with `certify bounds_eliminated`. It uses the postcondition
of [the imported offset](address.lsrk) to check a two-byte load.
The shipping Rust decoder remains the oracle. The `count`, `pcs` and
`sized` timing rows compare the matched table walk. See the
[contract trial](../../../llp/0049.010.000-contract-replay.rfc.md#ibex3-width-extraction)
for the linked code comparison, limitations and build cost.

## Returning an opcode window

Run `compare.py ../ibex3 --window borrowed` for a private K helper
that returns two bytes of the opcode table. The instruction reader
uses the whole word and the boundary readers use the low nibble.
Use `--window local` for the same readers with a window at each site.
Add `--import-offset` to either form to move the offset calculation
into [a sibling module](address.lsrk). Both readers demand verified
bounds in all four combinations. See the [extent trial](../../../llp/0049.015.001-reusing-extents.rfc.md#inline-trial).
All forms accept `--forced` and `--bench`. The default decoder stays
unchanged. See the [borrowed view trial](../../../llp/0043.043.000-rooted-results.rfc.md#ibex3-trial)
for the ownership tests, residual guards and linked comparison.

## Direct control experiments

On Darwin Arm64 with LLVM objdump, run the checked control and named
builds, then repeat both without `--forced` to use Lean's approved mask.

```sh
python3 examples/ibex3/bytecode/compare.py ../ibex3 --bench --inline control --forced
python3 examples/ibex3/bytecode/compare.py ../ibex3 --bench --inline named --forced
```

The control uses the standalone experimental path with no selected
record hint. The named build requests `--inline-record decode_inst`.
Compare normalized generated C digests and the linked call edge.
`table` uses the matching Rust table with an inline reader. `separate`
uses a deliberately non-inlined reader as a diagnostic.

`count`, `pcs` and `sized` compare instruction counts, writing PCs
to reusable buffers, and re-counting before each fill respectively.
`Boundary.written` reports the modified prefix even on failure.
`Boundary.count` is zero on failure. Use the complete decoder to
recover operands. [LLP 0046](../../../llp/0046-direct-control.research.md)
records controls, trust boundaries and measurements.

## Physical registers in the PC walk

On Darwin Arm64 use LLVM 22 and the same Rust setup as above.

```sh
cd examples/ibex3/bytecode
python3 -B compare.py /path/to/ibex3 --placement --bench > run.log
python3 -B placement_summary.py "$(git -C /path/to/ibex3 rev-parse --short HEAD)"=run.log
```

The [placement experiment](placement.py) keeps the decoder source intact.
It generates temporary alternatives without certification annotations,
forces runtime checks and requires a specific linked loop on this target.
Compiler changes may require reviewing that witness. The Rust decoder
checks semantics independently. The timed Rust walk uses the same 512-byte
descriptor table as K. It has the same outputs and quota. Rust can
optimize its own checks. Shipping Ibex has no matching PC-column API.

In [the measurements](placement.csv), `count` scans without writing and
`pcs` writes each PC. The left side defaults to inlined Rust. `k` uses
the original K expression, `helper` uses a widened portable function,
`called` uses a separate physical block, `placed` requests the block
inline and `replay` compares each inline result with portable K.
For `A-vs-B` the left is A, the right is B and `separate` is a
non-inlined Rust walk. Each call processes one function. The complete
return value and written prefix are consumed on both sides.

The nanosecond columns are medians per application across 108 pairs.
p0 through p8 give each process's median paired right/left ratio over
12 order-balanced pairs of 120 traversals. The reported ratio is the
median of those nine estimates. Low and high give the percentile 95%
interval from 10,000 resamples of processes. The digest identifies
the timed executable. See [the decision](../../../llp/0046.016-inline-blocks.rfc.md#assessment)
for the limits of these comparisons.

## ASCII scanners

The [scan driver](scan.py) uses the pinned Ibex toolchain and apps.
Run it from this directory with a release Laser build, Lean and LLVM 22
on Darwin Arm64. It builds the Ibex CLI in the supplied checkout using
its locked offline dependencies. Names below refer to the two revisions
in [LLP 0045](../../../llp/0045-ibex3-port.research.md#instruction-contract).

```sh
python3 -B scan.py /path/to/59ad00ab --bench > old.log
python3 -B scan.py /path/to/3b2d0647 --bench > new.log
python3 -B placement_summary.py --scan 59ad00ab=old.log 3b2d0647=new.log
```

[Results](scan.csv) use the pairing and interval definitions above.
For each app a traversal checks each stored one-byte string exactly once.
These literals give real inputs but no weighting by dynamic call frequency.
`medium` is a batch of ASCII slices with lengths 16 through 127.
`ascii` and `late` each scan 16 KiB, with the last byte high in `late`.
`early256` repeats a first-byte rejection 256 times to keep the reported
nanoseconds per batch above the timer's rounding threshold.

The default left side is Ibex's shipped `simd::is_ascii_simd`. This is
Rust NEON with a scalar short path at 59ad00ab and the Rust and Laser
v2 hybrid at 3b2d0647. Both use the real engine crate built by Cargo.

| Case | Right side |
| --- | --- |
| portable | Portable K v128 with Lean |
| checked | Same portable K with runtime checks forced |
| scalar | Scalar reference for the physical blocks with checks forced |
| narrow | Inline block on 16 bytes |
| direct | Inline blocks on 64 and 16 bytes |
| replay | Direct with a portable comparison on each block |

The remaining cases time `direct` on the right. The left side is the
standard Rust slice method in `std`, a safe OR fold in `chunks`, explicit
Rust Arm64 intrinsics in `neon`, and the newer engine's generated kernel
alone in `kernel`. `portable-vs-direct` and `narrow-vs-direct` are paired
K comparisons. All K calls cross their exported boundary. Rust is free
to inline. Timing excludes builds, loading modules and preparing inputs.
The separate memory run tracks Rust allocation during each traversal.
The linked comparison reads instruction words at named symbols outside
the timed region. See [the findings](../../../llp/0046-direct-control.research.md#ascii-results)
for scope and the adoption decision.

Run `python3 -B scan.py /path/to/59ad00ab --prove` to check the
selected computations and linked words before the differential tests.
The same option works on `3b2d0647`. It checks `high16` and `high64` in
both the trusted and replay builds, then proves a distinguishing input
for an intentionally incorrect reduction in the replay test. The
[model proof](../../direct/README.md#proving-a-selected-result)
covers the selected blocks on valid input. The loop, tails, argument
passing and return status still need the Rust comparison.

## Register results in the full decoder

Run from this directory on Darwin Arm64 with the same tools as the
scanner. [The experiment](results.py) generates temporary copies of
`decode.lsrk` using the [register helpers](../../direct/results.lsrk).
The compiler checks the selected instructions against current K in a
separate offline proof and the harness locates them in the linked
single-instruction decoder. The Rust comparison exercises the entire
decoder, including the disassembler that consumes it.

```sh
python3 -B compare.py /path/to/3b2d0647 --forced --inline control --bench
for mode in portable early late-portable late replay late-replay
do
  python3 -B compare.py /path/to/3b2d0647 --parts "$mode" --bench
done
```

`early` extracts all three fields before testing width. `late` uses
the original width test and extracts shape and opcode on success.
`portable` and `late-portable` use the matching K helper. `replay` and
`late-replay` also compare the results of both implementations on each
call. All six alternatives retain runtime checks and omit the ordinary
module's certification requests.

[Process measurements](results.csv) cover the original and five
alternatives on 3b2d0647. Late replay was a correctness run only.
Times are per complete traversal in nanoseconds. `errors` exercises
one-byte inputs rejected by the shipping decoder and runs just once
per sample alongside the mini runtime. For each case, divide K time by
Rust time for each pair and take the median per process (`p0` through
`p8`). The table gives their median and the second and eighth ordered
ratios. See [the assessment](../../../llp/0046-direct-control.research.md#register-result-measurements)
for the comparison boundaries.

## Cache indices from bytes

[The new consumer](cache_use.lsrk) imports the checked decoder. Its
question is whether property cache indices are distinct in one
function. It reads borrowed bytes and uses 256 bytes of private
scratch. A later decode error takes priority over a duplicate.
The interface requires a slice length representable as `u32`.
A successful result has `status=0`, the final PC and a boolean.
Status 5 means the decoder reported success with an invalid width.
Treat that as an internal failure.

From this directory on Darwin Arm64, use the same release build,
Lean, LLVM 22 and Rust setup as the decoder. The Rust helper first
appears in the second snapshot. The full run also does the checks.

```sh
../../../target/release/laser test cache_use.lsrk
python3 -B cache_trial.py /path/to/3b2d0647 --check
python3 -B cache_trial.py /path/to/3b2d0647 > /tmp/cache-run.log
python3 -B -c 'from placement_summary import report; report("cache", 56)' \
  3b2d0647=/tmp/cache-run.log > /tmp/cache.csv
```

[Measurements](cache.csv) use the ratio of right time to left time
for each named pair. Timing is in ns per traversal. Take the median
over 12 shuffled pairs in each process, then over nine processes.
The limits are the percentiles from resampling those process ratios
10,000 times, with a fixed seed. They describe one executable layout.

| Label | Work |
|---|---|
| `shipping` | Rust decodes a fresh vector and calls the shipping predicate |
| `ready` | Rust already has decoded rows and calls just that predicate |
| `typed` | Rust decodes one typed instruction at a time |
| `matched` | Rust uses the inlined full table reader |
| `specialized` | Rust reads only the needed descriptor fields |
| `ffi` | Rust calls the placed K decoder once per instruction |
| `graph` | Portable K with the original two modules |
| `lean` | Portable K with a named inlining request and the Lean mask |
| `direct` | Portable K using just the needed descriptor fields |
| `named` | Inlined portable helper, all checks forced |
| `called` | Selected Arm64 helper, separate decoder call |
| `placed` | Same helper, named decoder inlined |
| `replay` | Like placed with a per-call comparison to K |

Only `graph` uses separate modules. Other K cases combine temporary
definitions. The final four omit certificate requests and retain
every runtime check. For `wrong`, a check-only case, a changed
instruction corrupts a field the consumer ignores. The experiment
requires a failed comparison and preserved caller output.
The [assessment](../../../llp/0045.001-cache-use.research.md#measurements)
explains why this does not establish a production win.

## Inlining an imported decoder

Keep `decode.lsrk` and `cache_use.lsrk` in separate modules. From
this directory, choose a new output directory. The compiler publishes
both sets of bindings, the C, the runtime header and the archive
together. It needs the ordinary Clang toolchain and Lean.

```sh
../../../target/release/laser build cache_use.lsrk --release --lean \
  --inline-record decode_inst --emit-abi out --static-lib out/libuse.a --json
```

For a supported record import the compiler emits a private copy in
each caller, after verifying both modules. The original public function
remains available. Inspect `imported_calls` and `copied_checks_emitted`.
`linked_verified=false` means the request alone gives no evidence
that the linked caller actually eliminated the call. Adding
`--force-all-checks` keeps runtime checks in both copies. Imported
inlining supports the portable implementation only. See
[the RFC](../../../llp/0046.022-inline-imported-records.rfc.md#second-review)
for the closure and size limits.

The additional comparisons need matching LLVM 22 tools in PATH,
including `llvm-link` for the bitcode controls. Use `--check` to
skip timing, or repeat these runs to collect both link orders.

```sh
python3 -B cache_trial.py /path/to/3b2d0647 --imports > /tmp/forward.log
python3 -B cache_trial.py /path/to/3b2d0647 --imports --reverse > /tmp/reverse.log
python3 -B -c 'from placement_summary import report; report("cache", 56)' \
  3b2d0647-normal=/tmp/forward.log 3b2d0647-reverse=/tmp/reverse.log > /tmp/imports.csv
```

[Measurements](imports.csv) follow the same right-over-left convention.
Rows labeled `final` repeat both link orders after limiting byte
literals before expansion. All the following cases use the two
original K modules. `copied` asks
for the imported hint. `forced` adds all checks and `plain` forces
checks without the hint. `split` compiles two unoptimized bitcode
files separately at O3, `joined` combines them first, and `hinted`
also requests inlining in the provider. The suffix `all` forces all
checks in those three controls. The driver checks global symbols in
each archive, examines calls and instruction counts in the linked
consumers and compares each result with Rust. The
[assessment](../../../llp/0046.022-inline-imported-records.rfc.md#assessment)
includes the regressions on repeat streams and the different starting
point for a caller with decoded rows.

## Selecting proved words

Repeat the two link orders on the 3b2d0647 checkout. Use the same
tools as above and the [model build](../../direct/README.md#checking-a-selection-during-the-build)
prerequisites. The compiler does not install a replacement in Ibex.

```sh
python3 -B cache_trial.py /path/to/3b2d0647 --selection > /tmp/words.log
python3 -B cache_trial.py /path/to/3b2d0647 --selection --reverse > /tmp/words-r.log
python3 -B -c 'from placement_summary import report; report("cache", 44)' \
  3b2d0647-normal=/tmp/words.log 3b2d0647-reverse=/tmp/words-r.log
python3 -B scan.py /path/to/3b2d0647 --bench --selection > /tmp/scan.log
python3 -B scan.py /path/to/3b2d0647 --bench --selection --reverse > /tmp/scan-r.log
python3 -B placement_summary.py --scan \
  3b2d0647-normal=/tmp/scan.log 3b2d0647-reverse=/tmp/scan-r.log
```

The [property comparison](selection.csv) uses `same` and `selected`
for portable and explicit versions of the identical merged helper.
`allsame` and `allwords` repeat them with runtime checks forced.
All four keep the five original allocation certificates. `modular`
uses the actual two-module files with the imported hint. Other labels
have the meanings given above. The driver checks every field of the
decoded rows and the full consumer result. It also inspects all three
linked instruction sites before collecting times.

For [the scanner](selection-scan.csv), `direct` and `narrow` use
`--prove-asm` and `scalar` uses the portable bodies with Lean. These
three request `no_alloc` on the walk. For `direct` the left side is
the engine's Rust implementation. `kernel` uses the already integrated
K routine as the left side. The `neon` comparison is against the
handwritten intrinsic Rust loop. These are trials on stored strings
and synthetic lengths. See [the assessment](../../../llp/0046.023-check-selected-words.rfc.md#workloads)
for scope and limitations.

## Selecting functions in the same source

From this directory on the same Darwin Arm64 setup, run both
placements on the 3b2d0647 checkout. These are longer comparisons.

```sh
python3 -B cache_trial.py /path/to/3b2d0647 --choices > /tmp/functions.log
python3 -B cache_trial.py /path/to/3b2d0647 --choices --reverse > /tmp/functions-r.log
python3 -B -c 'from placement_summary import report; report("cache", 140)' \
  3b2d0647-normal=/tmp/functions.log 3b2d0647-reverse=/tmp/functions-r.log
python3 -B scan.py /path/to/3b2d0647 --choices --bench > /tmp/views.log
python3 -B scan.py /path/to/3b2d0647 --choices --bench --reverse > /tmp/views-r.log
python3 -B placement_summary.py --scan \
  3b2d0647-normal=/tmp/views.log 3b2d0647-reverse=/tmp/views-r.log
```

The [decoder results](choices.csv) give right time over left time.
In [the experiment](choices.py), `port` keeps both helpers portable,
`width` selects width, `rest` selects shape and opcode after checking
width, and `both` selects both helpers. The same four names prefixed
with `early` use a second source with the shape and opcode call first.
Each group holds the source, IR, portable witness and verdict fixed.
`rows` compares writing every row against the matching Rust table.
`matched` uses that table for the property walk, `shipping` includes
fresh Rust decoding and `ready` starts from decoded rows.

`same` and `selected` use one three-field helper. `sourcebits` adds
masks to uses of its results. `retained` computes width independently
but keeps the three instructions. `split` and `late` compute width
directly and select two fields before and after validation respectively.
These additional comparisons change the K source except for the
`same` and `selected` pair.

In the [scanner results](choices-scan.csv), `scalar` keeps both helpers
portable, `small` selects the 16-byte reads, `wide` selects the
64-byte reads and `direct` selects both. All four builds include the
two K helpers and their common consumer. Standalone names compare
with the engine Rust scanner. Paired names compare the indicated
builds. `portable` remains the separate vector K implementation.
[LLP 0046.025](../../../llp/0046.025-select-exact-functions.rfc.md#workloads)
records the measurement limitations and decision.

## Counting live registers

On Darwin Arm64 with LLVM tools, the release compiler, Lean and
a local Ibex3 checkout at `3b2d0647`, run

```sh
python3 -B examples/ibex3/bytecode/live.py /path/to/ibex3 --csv /tmp/live-pairs.csv
```

Choose a new CSV path. Omit `--csv` to skip timing. The driver
builds the engine tools offline, regenerates both applications and
uses `ibex_aot::analyze::analyze_function` to get the native
`live_in` and `live_after` sets. The test also sweeps every prefix
cardinality, every value in each byte, unaligned views and short
inputs. It checks allocations separately, compares compiler and
LLVM encodings and locates the sequences in both linked functions.

[The K source](live.lsrk) takes a borrowed view of four little-endian
words. `length` requires 32 bytes. `total` counts complete sets
and ignores an incomplete final chunk. The latter is an experimental
consumer for measuring a traversal. The driver does not replace any
part of Ibex3 analysis.

[Paired observations](live.csv) give nanoseconds per traversal.
Each process contributes 12 paired comparisons with balanced order.
For `wide`, `split` and `portable` the reference sums four Rust
`count_ones` results per set on the same slice ABI. `noise` repeats
that reference. `neon` compares wide K to Rust with the same
vector algorithm. `engine` compares prepacked wide K against
the original by-value `RegSet::len` over native sets. `borrow`
takes a read-only view of exactly that native array in the timed
operation. `words` copies four little-endian words from the Rust
accessor to an existing buffer before calling K. `iteration`
instead reconstructs those bytes through the live-register iterator. The layout
test pins the Rust declaration and checks every byte against the
iterator before accepting the borrowed view. It makes no claim
of a stable Rust representation.

See [the assessment](../../../llp/0046.027-widening-reductions.rfc.md#results)
for the measurement limits and the difference between a proved
instruction result and a checked consumer.

## Native word slices and the AOT emitter

Use the same toolchain and checkout as the live-register trial.

```sh
target/release/laser query machine examples/ibex3/bytecode/words.lsrk joined --proof-input
python3 -B examples/direct/prove.py examples/ibex3/bytecode/words.lsrk count joined
python3 -B examples/ibex3/bytecode/words.py /path/to/ibex3 --csv /tmp/word-pairs.csv
```

Use a fresh output path. The [driver](words.py) runs against
Ibex3 3b2d0647, with Rust 1.99.1, Clang, LLVM tools and the pinned
Lean on Darwin Arm64. It writes only temporary emitter variants.
Its input arrays come from `RegSet::words()`. The caller flattens
its own arrays and borrows the resulting `&[u64]`. The additional
byte control uses those same initialized words. No private engine
record is reinterpreted.

[The K example](words.lsrk) compares two ways to operate on a
register set. `count` loads into vector registers and `joined`
loads into integers. Each implementation has an ordinary K
definition. An independent Rust [harness](words.rs) checks
short inputs, partial tails, asymmetric data, every single bit,
all prefix counts and all sets from both freshly compiled apps.
The integrated trial invokes Ibex3's own `emit_c_module` on
complete bytecode. It compares all generated C before timing.
One temporary emitter passes four words through K's slice
interface. Another supplies four scalar arguments. The original
Rust method can inline normally.

In [the observations](words.csv), the first time in each pair
is the reference. Times are nanoseconds per traversal or per
complete module. Each process supplies 12 balanced pairs.

| Comparison | Reference | Candidate |
| --- | --- | --- |
| noise | Rust sum of word populations | same |
| loop | K offset and limit, two vector loads | K remaining length, two vector loads |
| load | K remaining length, two vector loads | paired K |
| unit | paired K on bytes | paired K on words |
| count | Rust sum of word populations | paired K |
| scalar_loop | Rust sum of word populations | portable K loop |
| neon | Rust NEON | paired K |
| sets | original Rust length | paired K on previously extracted words |
| fill | original Rust length | extract four words per set and run paired K |
| empty | Rust OR on words | K using X pairs |
| native | original Rust emptiness | K using X pairs on previously extracted words |
| fill_empty | original Rust emptiness | extract four words per set and check in K |
| placement | X pair overwrites base | separate output register |
| plain | portable K emptiness | K using X pairs |
| emit_noise | unmodified Rust rebuild | same |
| emit_build | Cargo release | unmodified Rust rebuild |
| emit_cargo | Cargo release | K via a borrowed temporary array |
| emit_k | unmodified Rust rebuild | K via a borrowed temporary array |
| emit_value | unmodified Rust rebuild | K via four scalar arguments |
| emit_args | K via a borrowed temporary array | K via four scalar arguments |

See [the results and limitations](../../../llp/0046.028-word-views.rfc.md#results)
before applying these figures to another engine, machine or input.

## Borrowing four sets for liveness

Use the same local Ibex3 3b2d0647 tree as for the word tests. On
little-endian Darwin Arm64, build the release compiler and run

```sh
python3 -B examples/ibex3/bytecode/transfer.py "$IBEX" --csv /tmp/transfer.csv
```

Use a fresh file. Omit `--csv` to omit timings. The script reuses the
offline Cargo build, copies the AOT sources to a temporary directory
and recompiles the two TSX applications. It needs the pinned Lean
toolchain, Rust 1.99.1, Clang and LLVM tools on PATH. Allow time for
three fat LTO links. None of the substitutions goes into Ibex3.

[transfer.lsrk](transfer.lsrk) returns the two sets computed for a
single instruction. A normal edge loses definitions that the
instruction overwrites. Exception edges retain their own inputs.
The engine still removes the handler's exception register before
calling K. The K code never borrows a private Rust record. The
experiment takes references to actual arrays inside the declaring
Rust module. The four inputs can overlap each other. Output storage
must remain separate. The checker proves the modeled result on
successful inputs. It leaves guards, caller storage, scheduling,
termination of the surrounding loop and the binary outside this proof.

[transfer.py](transfer.py) selects implementations and verifies the
requested sequences in every linked image. [transfer.rs](transfer.rs)
tests every per-bit truth table, shifted overlaps, short slices with
sentinels, actual update traces, final sets, a synthetic self-loop,
the engine exception regression and byte equality of generated C.
Memory uses a separate allocator-instrumented executable. This observes
Rust allocation calls and peak incremental live bytes. It excludes
stack, allocator overhead, C-library allocations and process RSS.

| Suffix | Candidate |
| --- | --- |
| `control` | Rebuilt Rust with the original transfer |
| `kvec` | Exact K with vector loads, BIC, OR and eight D moves |
| `kint` | Exact K with integer load pairs |
| `kplain` | Same K with portable selection |
| `khalf` | K returning only four after words, caller computes live-in |
| `borrowed` | Vector K borrowing the single normal successor directly |
| `kaligned` | Same borrow with bases in x0, x2, x4, x6 |
| `klanes` | Same borrow, K fields in four final vector registers |
| `kstores` | Same borrow, explicit paired stores with the high half first |
| `kearly` | Same borrow, interleaved loads and arithmetic, low half stored first |
| `rustneon` | Same borrow, inline Rust NEON on fixed-size arrays |
| `rustthin` | Same calculation out of line with statically known extents |
| `kcombo` | Integer K with that successor borrow |
| `rustborrow` | Rust with the same successor borrowing policy |
| `rustsimd` | Explicit Rust NEON on the original inputs |

For `rows_`, replay every transfer captured from the original loop.
The matched Rust function has a checked slice and status ABI.
`rows_inline` compares vector K to an inline Rust expression.
`rows_aligned` uses the register map above with the same traces.
`live_` recomputes liveness on prepared functions against the rebuilt
original. `analysis_` runs `analyze_function` on every function against
the shipping Cargo implementation. `emit_` compares complete module
emission to that same build. `direct_` after one of these prefixes
pairs `kvec` and `kint` with `rustsimd` and the successor borrow
variants with `rustborrow`. The other paired references are `integer_`
for `kcombo`, `neon_` for `rustneon` and `thin_` for `rustthin`. `noise` and `rows_control` pair
Rust with itself. The analyzer work includes allocation and
destruction. The harness never executes the generated C.

Every line of the timing files carries twelve balanced pairs of
integer nanoseconds per traversal, computed over twelve traversals
for rows and two per side otherwise. Each candidate has nine
processes per link order. Divide candidate by reference in each pair,
take the process median, then the median of those nine. `live.summary`
resamples process medians 10,000 times with seed 46 for the central
95% interval. Report link orders separately. See
[LLP 0046.033](../../../llp/0046.033-eight-outputs.rfc.md).

### Keeping the vector result in a register

[stores.lsrk](stores.lsrk) uses two final store pairs. The high
half goes first. To check just this function on Darwin Arm64,
use a fresh output directory and a release K compiler.

```sh
target/release/laser build examples/ibex3/bytecode/stores.lsrk --release \
  --prove-asm --emit-abi out --static-lib out/lib.a --json
llvm-objdump -d out/lib.a
```

The full `transfer.py` trial uses the command above the table.
It derives `lanes` by binding the final D lanes and removing
the explicit stores. It also tries `early` with a different
instruction schedule and store order. `rows_lanecheck` and
`rows_scratch` include the portable comparison and the latter
stores through a temporary. These are diagnostics against the
same checked Rust row. The linked-word test constrains explicit
stores. For compiler-chosen stores it reports observed register
pairs and coverage. See [LLP 0046.035](../../../llp/0046.035-result-stores.rfc.md#measurements)
for linked caller costs and the adoption decision.

[Raw transfer timings](result-placement.csv) include both store
orders and the Rust NEON and fixed-size array comparisons. The
earlier [placement timings](placement.csv) cover the scanner.

## Whole liveness traversal

[walk.lsrk](walk.lsrk) computes the least live sets from empty
columns. Its caller supplies the graph, handler edges, definitions,
uses and two disjoint scratch columns. All row offsets are in words.
Each four-word graph row holds up to two successors (`0xffffffff`
means absent) and a contiguous half-open range of words in the
edge list. Each pair in that list names a handler row and exception
register. Graph and edges are u32. Each set is four u64s.

Invalid input returns `0xffffffffffffffff` before writing. That
limit is reserved. Zero means the pass budget ran out. A valid
positive count includes the last unchanged pass. Scratch starts
empty and cannot be reused as a partial solution. Discard it after
a check failure. On success every row matches the engine's original
order, including reads of its own previous value. See [the
assessment](../../../llp/0046.037-reverse-traversal.rfc.md).

Use the same pinned engine, release toolchain and host as for
[transfer](#borrowing-four-sets-for-liveness). Run from the root
with a new CSV path. Omitting `--csv` still checks all three links.

```sh
(cd lean/LaserCheck && lean -DwarningAsError=true ../../examples/ibex3/bytecode/Walk.lean)
python3 -B examples/ibex3/bytecode/walk.py "$IBEX" --csv /tmp/traversal.csv
```

The driver checks [Walk.lean](Walk.lean) and its axiom lists. It
also forces the original Rust fallback by reducing the maximum
representable row and edge counts separately in temporary builds.
The proof establishes convergence from empty sets and the stopping
rule for the ordered equations. The independent machine proof concerns `changed`.
[walk_checks.rs](walk_checks.rs) uses a queue to propagate live bits
to predecessors, checks every budget prefix against the original
Rust loop and exercises invalid, exceptional, cyclic and large
inputs. [walk.py](walk.py) patches temporary copies only. The
integrated run compares final sets, PC maps and generated C. It
never executes the emitted C. To inspect the generated carry case,
run this in `examples/ibex3/bytecode`.

```sh
python3 -B -c 'from walk import variants; print(variants()["carry"])'
```

| Implementation | Contents |
| --- | --- |
| `control` | Original analyzer rebuilt with access for the harness |
| `flat` | Checked flat Rust, direct successor for the common case |
| `carried` | Checked flat Rust carrying the fallthrough row |
| `prepared` | Flat Rust for a graph the engine constructed, omitting preflight |
| `tuned` | Rust with native sets, row indices, fallthrough carry and direct results |
| `kplain` | Ordinary K using the general word loop for every row |
| `kcarry` | Ordinary K carrying the preceding result on fallthrough |
| `kportable` | Common single-successor branch using the portable K helper |
| `kexact` | Same K with the proved inline Arm64 block |

[Paired times](walk.csv) follow the transfer protocol with alternating
executable order between process pairs. `prep_flat` compares graph
construction and destruction with the original. `rows_` times the
whole solver including reset on preallocated buffers, against flat
Rust. `rows_carry` uses carried Rust. `rows_replay` runs the portable
comparison with certification removed. `rows_words` pairs exact with
portable K, `rows_local` pairs carry with plain K, `rows_rust` pairs
carried with flat Rust and `rows_internal` pairs exact K with prepared
Rust. `rows_clear` times clearing alone relative to the flat solver
with clearing. `noise` is a Rust self-pair.

`live_` times liveness including graph construction and result conversion
against the original rebuild. `analysis_` and `emit_` use shipping
Cargo Rust. After any of those prefixes, `direct_` means the checked
flat Rust comparison (carried for `kcarry`), `internal_` means prepared
Rust and `tuned_` means the native-set Rust experiment. The last two
operate only on graphs constructed within the engine.

[Allocation measurements](walk-memory.csv) give incremental Rust
allocation counts and peak live bytes for the reference and candidate
in each pair. Solver measurements exclude preallocated inputs and
scratch. The [assessment](../../../llp/0046.037-reverse-traversal.rfc.md#measurements)
includes their sizes and the time intervals.

## Carry across iterations

Use the same setup and Ibex3 revision as the whole traversal. The
contiguous trial additionally pins the complete symbol listing from
Clang 22.1.8 on Darwin Arm64. A change in that output calls for
inspection of the first difference. Regenerating the expected list
from the current output would defeat the test.

```sh
python3 -B examples/ibex3/bytecode/walk.py "$IBEX" --carry --csv /tmp/carry.csv
python3 -B examples/ibex3/bytecode/chain.py --csv /tmp/chain.csv
```

[The graph trial](carry.csv) uses [carry.lsrk](carry.lsrk).
All new solvers reuse an adjacent first successor even at joins,
apply definitions to normal successors and walk handlers once.
The trailing names in the comparison key above change as follows.

| Implementation | In the carry trial |
| --- | --- |
| `flat`, `kplain` | One change accumulator |
| `carried`, `kcarry` | Four independent change accumulators |
| `prepared` | Four accumulators on internally prepared input, skipping external validation |
| `tuned` | [Native Rust sets](walk_compact.rs), compact row indices, first-use detection during construction, no external validation or conversion |
| `kportable`, `kexact` | Four accumulators, with portable or selected `step` for simple fallthrough |

`rows_plain` pairs the one-accumulator versions. The other K to
checked Rust pairs including `rows_exact` use four accumulators.
`rows_internal` uses prepared Rust. `rows_rust` and `rows_local`
compare four against one within Rust and K respectively. `rows_broad`
compares `kcarry` with the previous narrow K traversal. `rows_body`
compares `kportable` with `kcarry`. `rows_words` compares `kexact`
with `kportable`. `rows_replay` is a differential development build
without the allocation certificate. The same `direct_`, `internal_`
and `tuned_` conventions apply to the integrated comparisons.
The driver prints [memory measurements](carry-memory.csv) for both
sides independently. It checks the [run counts](runs.csv) from the
original Rust pass loop and checks flat graph preparation separately.

[The small trial](chain.csv) measures individual lengths three and
four and the combined, shuffled run lengths with synthetic values
and zero initial carry. `scalar`, `portable`, `exact`, `authored`
(hand-written assembly in Rust) and `vector` (Clang vectors) use
a safe Rust reference. `stores` compares exact K with the same
instructions and indexed stores. `schedule` compares exact K with
hand-written assembly. `words` compares exact with portable K.

Both new CSVs retain nanoseconds for the entire batch per side.
Divide by 120 for a single small trial workload or `prep_flat`,
12 for `rows_` and 2 for `live_`, `analysis_` and `emit_`.
The `runs` workload includes all 1,684 runs per repetition. See
[LLP 0046.039](../../../llp/0046.039-register-carry.rfc.md#measurements)
for the difference between matching a listing and proving a loop.

## Complete reverse loops

On Darwin Arm64 use the Ibex3 tree at 3b2d0647 with the same
toolchain as [the carry trial](#carry-across-iterations). From
the Laser root, set `IBEX` to that tree and run the following.

```sh
cargo build --offline --release -p laser-cli
out=$(mktemp -d)
python3 -B examples/ibex3/bytecode/sweep.py "$IBEX" \
  --csv "$out/sweep.csv" --lengths "$out/sweep-lengths.csv"
```

Omit both output flags for the graph checks, memory counts, linked
word comparisons and Lean replay alone. Use fresh output paths.
The script builds in temporary storage using the local Rust, Lean
and Laser toolchains. It modifies copies of the Ibex3 analyzer.
Read [the selected loop](sweep.lsrk) next to
[the reference](sweep_reference.s) and [the model](Sweep.lean).

[Graph times](sweep.csv) use the preceding batch sizes.
[Memory](sweep-memory.csv) counts Rust allocator calls and peak
live requested bytes in a separate run. `kplain` and `kcarry`
are unsplit release K. `kportable` groups runs and forces runtime
checks. `kexact` selects the 17-word leaf with `--asm`. `replay`
is an independent 18-word schedule. `prior` is the older narrow
solver. `live_` compares to a rebuild of the original Rust,
`analysis_` and `emit_` to shipping Cargo Rust. The suffixes
`direct`, `internal` and `tuned` select a checked Rust solver,
an internally prepared solver and compact Rust respectively.

| Graph comparison | Candidate | Reference |
| --- | --- | --- |
| `rows_split` | Grouped portable K with forced checks | Safe Rust with the same runs |
| `rows_split_exact` | Selected K | Safe Rust with the same runs |
| `rows_hand` | Selected K | Rust calling the matching assembly through C |
| `rows_vector` | Selected K | Rust calling Clang vectors through C |
| `rows_words` | Selected K | Grouped portable K with forced checks |
| `rows_unsplit` | Selected K | Unsplit release K with broad carry |
| `rows_body` | Grouped portable K with forced checks | Unsplit release K with broad carry |
| `rows_second` | Second schedule | Selected K |
| `rows_exact`, `rows_replay` | First or second schedule | Unsplit checked Rust with broad carry |

[Run length times](sweep-lengths.csv) use batches of 120 solves
of the given graph or sets of application graphs. The candidate
is selected K. References are unsplit release K (`usual`), unsplit
K forcing all checks (`checked`) and grouped release K (`grouped`).
`noise` runs unsplit release K on both sides. Each CSV row records
12 reference/candidate pairs of batch nanoseconds for one process.
See [LLP 0046.041](../../../llp/0046.041-closed-reverse-loops.rfc.md#measurements)
for placement, uncertainty and limits.

## Checked reverse calls

[LLP 0046.042](../../../llp/0046.042-reverse-selection.rfc.md)
uses the preceding toolchain and graph pair. The tests also run
a separate [proof replay](sweep_replay.py) with changes to the
instructions, wrapper mapping and portable computation.

```sh
out=$(mktemp -d)
python3 -B examples/ibex3/bytecode/sweep_replay.py
python3 -B examples/ibex3/bytecode/sweep.py "$IBEX" --proved \
  --csv "$out/proved.csv" --lengths "$out/proved-lengths.csv"
```

In [the new graph pairs](proved.csv), the split module requests
`no_alloc` in all four functions. `portable` uses `--portable-blocks`.
`exact` and `replay` select the two schedules with `--prove-asm`.
The `prior` slot is now the same proved 17 words with
`--force-all-checks`. `rows_mask` compares selected to forced in
place of the earlier `rows_broad`. `rows_words` compares selected
to the verified split K control. All four check disjoint mutable
ranges at the C boundary. Regular unsplit K uses its ordinary
release ABI contract. The Rust controls use exclusive references.
[Memory observations](proved-memory.csv) use the same allocator
as before. [Length trials](proved-lengths.csv) use the proved
candidate and the same controls and batch sizes as the earlier
length trial. Its `grouped` control is a regular release build,
distinct from the guarded portable control in the graph pairs.

## Indexed reverse calls

[LLP 0046.043](../../../llp/0046.043-indexed-reverse.rfc.md)
keeps carry and differences live across conditional rows.
The [portable loop](join.lsrk) and the [assembly control](join_reference.s)
share a subview origin for indexed reads and the mutable cursor.
The two K schedules, safe Rust using four-word chunks, Rust
calling the assembly and a separate Clang vector implementation
use the same graph. The call adapters for the latter two use
an explicitly trusted boundary. No new representation is built.

```sh
out=$(mktemp -d)
python3 -B examples/ibex3/bytecode/sweep_replay.py --indexed --elf
python3 -B examples/ibex3/bytecode/sweep.py "$IBEX" --indexed \
  --csv "$out/join.csv" --lengths "$out/join-lengths.csv"
```

The optional `--elf` check needs Clang with the bare Arm64
target, `ld.lld`, `llvm-nm` and `llvm-objdump`. It compares
the cross-linked code and both direct calls without executing
that image. The graph trial runs on Darwin Arm64. Use a clean
output directory. The earlier `--proved` trial remains available.

In [the graph pairs](join.csv), `rows_join` compares indexed
K to the proved straight-only loop from LLP 0046.042.
`rows_unsplit` uses ordinary release K. `rows_split_exact`,
`rows_hand` and `rows_vector` use safe grouped Rust, Rust calling
the hand loop and Rust calling Clang vectors respectively.
`rows_words` compares selected to portable for the same grouping.
`rows_second` compares early loads to the first schedule.
The [length pairs](join-lengths.csv) add `straight` for the
previous proved loop and use `grouped` for ordinary portable
K with indexed grouping. All pairs record reference first
and candidate second. The [memory run](join-memory.csv)
captures Rust allocator calls and extra peak live bytes.
See the preceding protocol for batch sizes and limitations.

## Replay both schedules and the forward scan

[LLP 0046.044](../../../llp/0046.044-programmable-machine-regions.rfc.md)
uses the same source graph interpreter for [sweep](join.lsrm)
and [initial](initial.lsrm). See the [syntax and case format](../../direct/README.md#inspect-and-replay-a-programmable-arm64-region).

```sh
cargo build --offline --release -p laser-cli
python3 -B examples/ibex3/bytecode/sweep.py "$IBEX" --regions
```

Use the same Ibex3 tree at 3b2d0647 as above, Rust 1.99.1,
LLVM `llvm-mc` and `llvm-objcopy`. This run captures every
eligible interval on every pass of the checked Rust solver.
The capture configuration keeps four change words and reads
both successors from current storage. The ordinary timing
builds omit capture. The [case writer](region_cases.rs)
records the full buffers before and after each run. Both
schedules receive the same cases. The forward scan also gets
one clean input per function. The driver checks the replay
counts, proposed words against LLVM, both closed schedules
and the first schedule against the hand reference.
It prints taken and fallthrough counts for each branch.
Zero counts are missing coverage. The [focused tests](../../../crates/laser-pilot/src/region/tests.rs)
include the empty, invalid, self-read and overlapping cases.
This is a correctness experiment. It neither runs the graphs
natively nor measures speed.

## Whole solver

[LLP 0046.044.000](../../../llp/0046.044.000-whole-solver.rfc.md)
pushes validation, every pass, exception edges and the stopping
rule into [one graph](solver.lsrm). The portable body is
[solve](carry.lsrk). The preceding `--regions` command also runs
this graph with 475 application calls and 46 cases from an
independent bitwise calculation. It runs the [three panel
challenges](../../direct/holdouts) with Rust expectations.
It requires each proposed word to match LLVM. Replay includes
every edited element as well as the return value.
[LLP 0046.044.001](../../../llp/0046.044.001-validated-indices.rfc.md)
also requires all 28 conditional spans to match every visited
access and checks the number of completed validation walks.
These are source graph results. They authorize no native call.

To run the separate hardware experiment on Apple Arm64, use
the same environment as the indexed experiment.

```sh
out=$(mktemp -d)
python3 -B examples/ibex3/bytecode/sweep.py "$IBEX" --whole --csv "$out/whole.csv"
```

This adds a trusted, fixed [hand routine](solver_reference.s)
called from [Rust](whole.rs). Only the frozen assembly file
is eligible for this control. The driver checks its digest,
three ABI instructions and the full 179-word body against
the graph and LLVM, then checks linked words and direct
calls in both the prepared and integrated callers. The
graph remains inspection-only. The control retains all input
validation and omits the interpreter's per-access checks.
Both listings share an author.

In [the paired times](whole.csv) the second side of each
new comparison is Rust calling that assembly. The existing
harness calls the integrated variant `kwhole` and labels
the second side `K` in raw allocator output. Neither denotes
native K execution of this graph. The [memory report](whole-memory.csv)
records allocation calls and extra peak live bytes.

| Pair | First side |
| --- | --- |
| `rows_whole` | Checked safe Rust with full scratch scan and uniform adjacent carry |
| `rows_whole_carry` | Checked safe Rust with a distinct common path and early dirty exit |
| `rows_whole_k` | Ordinary unsplit release K |
| `rows_whole_indexed` | K with the indexed reverse loop |
| `rows_whole_hand` | Rust calling the indexed hand loop |
| `live_direct_kwhole` | Full scratch scan and uniform carry in safe Rust |
| `live_internal_kwhole` | Prepared Rust trusting construction |
| `live_tuned_kwhole` | Compact native-set Rust |
| `live_kwhole` | Original Rust traversal rebuilt for the harness |

Replace `live` by `analysis` or `emit` for function analysis
or C generation. The latter two use shipping Cargo Rust
for the original comparison. The emitted C is compared
byte for byte. Timing ends before the C runs. Batch sizes
and noise controls follow the indexed trial.

## Comparing compiler architectures

[LLP 0047](../../../llp/0047-compiler-alternatives.research.md)
compares changes in the work, its representation and the evidence for
the generated instructions. Use the same Apple Arm64 environment as
the whole solver, including Lean, LLVM tools, Clang, the Apple linker,
rustup 1.99.1, Python 3.9 or later and the unmodified Ibex3 revision
`3b2d0647` with its cached dependencies. The first command reproduces
the trial. The second summarizes the checked-in sample.

```sh
out=$(mktemp -d)
python3 -B examples/ibex3/bytecode/alternatives.py "$IBEX" --csv "$out/paired.csv"
python3 -B examples/ibex3/bytecode/alternatives.py --csv examples/ibex3/bytecode/alternatives.csv
```

[The driver](alternatives.py) emits K variants into a temporary
directory from the same [portable program](carry.lsrk), checks
two pairs of schedules in [Lean](Alternatives.lean), tests the
original Pilot fuel cost, and builds the [native comparison](alternatives.rs).
All graph queries are inspection only. The only hand-authored
native leaf in this trial is the separate [vector C control](alt_vector.c).
The private solver variants require a valid constructor result,
fresh zeroed storage or both. The three-bit constructor summary
in the fused experiment must describe this exact invocation.
Do not call these specializations on arbitrary slices.

[The field checks](loans.py) require the same validated slot
in the two solver schedules and both lanes of a separate
swaps loop. They compare the proposed words to LLVM, run
seven conditional Lean checks and challenge the checker with
thirteen altered instances. To check just the solver claim
from the Laser root, use the [field query](../../direct/README.md#checking-the-field-used-in-an-address).

```sh
d=examples/ibex3/bytecode
u=$(mktemp)
target/release/laser query region "$d/carry.lsrk" "$d/solver.lsrm" \
  --loan-proof edges 580 0 incoming 588 > "$u" &&
  (cd lean/LaserCheck && lean -j2 --stdin < "$u")
```

The remaining row premise is important. At the reload the
cursor must address an even edge index with room for two
u32s. The validation of edge targets alone cannot tell us
which pair the handler will read.

[Paired times](alternatives.csv) are ns per batch repetition.
[Allocation counts and peaks](alternatives.memory) use the same
left and right order. A ratio below one favors the right. `rows_`
includes reset of preallocated output except `hot`. `live_`
includes building the graph and returning register sets and the
PC map for every function in an app. Neither times bytecode decoding.

| Comparison suffix | Left | Right |
| --- | --- | --- |
| `noise` | Ordinary K | Same K |
| `skip`, `thin`, `joint` | Ordinary K | Skip confirmation, narrow, both |
| `first`, `built`, `fresh`, `trusted` | Ordinary K | Fold first change, omit graph recheck, omit scratch recheck, omit both |
| `folded` | K without either recheck | Also fold first change |
| `rskip`, `rthin`, `rjoint`, `rfirst`, `rtrusted`, `rfolded` | Rust | Analogous Rust alternative |
| `uniform` | Scheduled Rust with fused classification | General traversal with staging disabled |
| `stream`, `plan` | General traversal in Rust | Scan runs on demand, allocate a plan |
| `single`, `single_rust` | Combined private K or Rust | Same with one specialized forward loop |
| `single_equal` | Rust with specialized forward loop | K with the same specialization |
| `equal` | Checked Rust with both changes | Checked K with both |
| `schedule` | Uniform scheduled Rust | Ordinary K for rows, joint K for live |
| `prepared`, `compact`, `original` | Previous prepared, compact, original Rust | Joint K |
| `tuned` | Previous prepared Rust | Checked joint Rust |
| `fused` | Ordinary K | Private K using constructor summary |
| `fused_equal`, `fused_compact`, `fused_prepared`, `fused_original` | Same construction in Rust, compact, prepared, original Rust | Private K using constructor summary |
| `copy` | Rust consuming each column | Rust forcing a copy |
| `line`, `intrinsic` | Straight-line safe Rust | Assembly-disabled K, vector C |
| `vector`, `hot` | Assembly-disabled K | Vector C with reset, without reset |
| `reset` | Ordinary K | Reset alone with call overhead |

### Check the source of a solver access

```sh
d=examples/ibex3/bytecode
u=$(mktemp)
target/release/laser query region "$d/carry.lsrk" "$d/solver.lsrm" \
  --interval-proof graph edges 580 0 incoming 588 > "$u" &&
  (cd lean/LaserCheck && lean -j2 --stdin < "$u")
```

The solver validates rows, walks them backwards and visits
each row's pairs forwards. This checks the path from a pair
in its own row through the first lane to the `incoming` read.
The emitted file states the remaining assumptions. Check both
axiom lists. To exercise the same rule on a forward traversal,
see [buckets](../../direct/README.md#follow-a-pair-through-a-range-of-items).
[The assessment](../../../llp/0047.001-checked-edits.rfc.md#interval-results)
distinguishes the conditional proof from replay.

### Compare the authored instructions on hardware

On Apple Arm64 with Clang, use the same Ibex3 checkout and
toolchain as for `--regions`.

```sh
python3 -B examples/ibex3/bytecode/sweep.py "$IBEX3" --regions --hardware
```

The [hardware trial](../../../llp/0046.044-programmable-machine-regions.rfc.md#hardware-results)
includes the original solver, a schedule using three advancing
cursors and a displaced pair load, both indexed schedules,
the initial scan, [a vector scan](initial_vector.lsrm) and
independent algorithms. Each `hardware` line reports the
graph, cases file, call count, executed source instructions,
source and linked word counts, guarded sites, relocated
branches, three elapsed times in milliseconds and the digest
of the linked test routine. The times cover preflight, test
compilation and the complete test process. Keep those costs
separate from solver benchmarks. The extra `invalid` and
`tails` expectations are hand-specified.

[The single-function command](../../direct/README.md#test-the-graph-on-apple-arm64)
accepts new schedules without rebuilding Ibex3.

With the repository's pinned Lean, repeat the experiment with

```sh
python3 -B examples/ibex3/bytecode/sweep.py "$IBEX3" --regions --hardware --exact-body
```

This adds [a scan with two scalar OR chains](initial_pairs.lsrm)
and [a four-phase scan](initial_phases.lsrm) that checks scratch
before reading uses. Each of its four counts lives in x9.
The [complete-row scan](initial_rows.lsrm) has a
[separate contract](initial_rows.lsrk) that rejects partial rows,
as the solver does. It steps by four and reuses x9 after the loop.
The command compares unchanged words for those scans, the two
original scans, overlap,
both LEB128 schedules, [three reverse joins](join_split.lsrm),
and two cycle walks. The [indexed tests](indexed_trials.py)
also exercise fixed-offset stores, including a one-item tail.
Each `exact` row
reports the graph, case set, calls, body and linked word counts,
then proof, build and test milliseconds, followed by the BLAKE3
digests of the proof input and linked routine. The program
also checks for refusals on altered graphs that pass a guarded
sample. The two original solver schedules, chain and buckets
stay guarded. Each `bounds` row gives the graph, cases,
peak guarded steps, maximum static bound and chosen ceiling.

[Loop trials](loop_trials.py) also run the [indexed solver](solver_indexed.lsrm)
unchanged. For the original limits, 449 calls fit the default
static budget. A separate termination trial compares all 521
using an explicit ceiling of 2^42. The [K caller](pass_limit.lsrk)
computes a tighter limit from the graph. The suite compares
this caller and the ordinary compiled K solver with original
expectations on fresh buffers. It then feeds the computed
limits and unchanged Rust answers to the indexed solver.
All 521 adjusted calls fit the default budget. The 25 invalid
and 176 constructed cases have separate expectations.
[The proof](PassLimit.lean) is for a single-bit recurrence.
See [results and limitations](../../../llp/0046.044.003-loop-induction.rfc.md#results)
for what remains to connect the caller, recurrence and body.

[Field trials](loan_trials.py) add an [alternative schedule](../../direct/holdouts/swaps_streams.lsrm)
to the [original swaps](../../direct/holdouts/swaps.lsrm)
and run four implementations of [a row's exception edges](handlers.lsrk).
The [first](handlers.lsrm) validates the offsets once, then reads
offsets and selectors together. A generated variant validates
with paired loads and a different register. The [third](handlers_fused.lsrm)
validates while merging into private accumulators, publishing
the result only after success. The [fourth](handlers_reuse.lsrm)
copies one bound cursor and uses the same physical countdown
register for validation and reduction. See the
[register lifetime trial](../../../llp/0046.044.002-register-lifetimes.rfc.md#results).
The Rust capture records the
actual incoming array and accumulator before each nonempty
exception range, then the expected result. All 894 application
calls select the first lane. A separate [bit oracle](region_cases.rs)
covers every selector through 256, larger values and longer lists.
The `edge-tests` file adds hand-written expectations for errors
and boundaries. See [scope and results](../../../llp/0046.044.001-validated-indices.rfc.md#field-trial-results).

The extra 432 join inputs come from the
[safe Rust join](join_compare.rs) with partial blocks, low offset
bits and aliasing. The [cycle control](../../direct/holdouts/oracle.rs)
follows one path, compares positions after each whole round and
generates an additional 144 cases. The original cycle schedule
still runs guarded on all 4,900 inputs. Its unchanged run uses
4,490 of those inputs. The excluded batch must fail its time
budget. The [bounded schedule](../../direct/holdouts/cycle_bound.lsrm)
must pass all 4,900 and all 144 extra calls.
See [indexed trial results](../../../llp/0046.044.001-validated-indices.rfc.md#indexed-trial-results)
and [streaming results](../../../llp/0046.044-programmable-machine-regions.rfc.md#exact-body-results)
for scope and limitations.

### Compare complete callers

The hardware sweep also runs [two K callers](caller_trials.py)
on the original cases. Each calls the [same solver](solver_indexed.lsrm)
directly in the test link. The [second caller](quick.lsrk) uses
the number of rows as a conservative bound before resorting
to [a scan](pass_limit.lsrk). The test checks the actual
charge at entry even if the shortcut succeeds.

On Apple Arm64 use an absolute path for `IBEX3`. Run the fixed
timing experiment separately from the hardware sweep.

```sh
cargo build --offline --release --bin laser
python3 -B examples/ibex3/bytecode/sweep.py "$IBEX3" --regions --hardware --exact-body
work=$(mktemp -d)
LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/caller.csv" \
  cargo test --offline -p laser-cli --bin laser measured_region_caller -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/caller.csv"
```

The checked-in [pairs](caller.csv) divide the time of the
second caller by the named control. `rows` includes reset and
solve. `live` includes graph preparation and result conversion.
`safe` is optimized scheduled Rust, `facts` uses extra information
from constructing the graph, `scan` measures the first K caller
and `original` rebuilds the original Rust algorithm. The
[memory log](caller.memory) counts allocations and additional
peak live bytes seen by the Rust allocator.
See [measurements](../../../llp/0046.044.004-machine-callers.rfc.md#measurements)
for what the timed link includes.

### Compare register handoffs

Set `LASER_HANDOFF=1` for the same ignored test. This measures
the original frame path, a direct branch with the original
validation storage, and a direct branch whose validation
storage is local. All three compile the typed K caller
and use the same solver words. Each optimized executable
runs all 521 Rust cases on both observed and unobserved
direct calls before timing.

```sh
work=$(mktemp -d)
LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/register.csv" LASER_HANDOFF=1 \
  cargo test --offline -p laser-cli --bin laser measured_region_caller -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/register.csv"
```

In the [paired measurements](register.csv) the right arm
is the direct call with local entry checks. `frame` is
the frame adapter. `registers` is a direct call with
the same file-scope register image as the adapter. `wide`
is the local version with the old 64-slot argument arrays.
`empty` repeats a valid zero-row solve per function. All
other tags follow the comparison above. See the
[results](../../../llp/0046.044.005-direct-register-calls.rfc.md#measurements)
for the earlier runs and what the stack numbers cover.

### Reuse facts from construction

The [construction trial](../../../llp/0047.002-constructed-inputs.rfc.md#private-machine-calls)
compares four versions of the same Arm64 traversal with four
safe Rust versions. Run on Apple Arm64 against the same pinned
Ibex3 sources. Use a fresh output directory.

```sh
cargo build --offline --release --bin laser
work=$(mktemp -d)
LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/construction.csv" \
  cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/construction.csv"
```

The [raw timings](construction.csv) use nanoseconds for all the
functions in one application. Divide right by left. `both`,
`geometry`, `scratch` and `neither` name which scans remain.
All four read the uses. In `matched` pairs Rust is on the left
and K on the right. In `k` and `rust` pairs the named control
is on the left and the same language with neither scan on the
right. `noise` uses identical K on both sides.

`only` times already cleared outputs with a separate clock per
batch of functions. `rows` includes clearing the outputs. `live`
builds the graph, solves, converts and destroys the result.
`priced` compares Rust computing the same admission cost to K.
`price_cost` compares that Rust version to unpriced Rust on
the left. Both Rust versions use the wide schedule. The final
four integrated pairs compare K without either scan against
scheduled Rust, specialized ordinary K, specialized Rust and
the rebuilt original respectively. See the [memory log](construction.memory)
for prepared and integrated measurements. The test-only Rust
owner and generated C adapters are private to a single-threaded
disposable benchmark.

### Share one graph check inside K

The [validated calls trial](../../../llp/0046.040.002.000-validated-calls.rfc.md#ibex3-trial)
adds two callers to the construction experiment. Use the same
Ibex3 revision, Apple Arm64 host and release build as above.

```sh
work=$(mktemp -d)
LASER_VALIDATED=1 LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/validated.csv" \
  cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/validated.csv"
```

In [these measurements](validated.csv) the right arm of
`shared_*` uses an explicit K guard and a 151-word machine
solver. It checks graph geometry once and still checks scratch.
The [allocation run](validated.memory) uses the same key.

| Left arm | Work performed |
| --- | --- |
| `repeat` | Check geometry in K and again in the 193-word solver |
| `previous` | Check geometry in the 193-word solver with the original pass cap |
| `prepared` | Receive valid geometry from the private Rust owner and check scratch |
| `constructed` | Receive valid geometry and clean scratch from that owner |
| `matched` | Wide safe Rust with both scans and original limit |
| `priced` | Wide safe Rust with both scans and the same pass cap calculation |
| `portable` | Portable release K with the same validation requirement |
| `noise` | Same code on both sides |
| `specialized`, `k_facts` | Specialized Rust and K using more construction facts |
| `scheduled`, `original` | Scheduled Rust and the original Rust rebuild |

`rust_repeat` compares wide Rust checking the graph twice to
wide Rust checking it once. Both compute the pass cap. The
extra four application comparisons use `live` only. As in
the previous experiment, the hardware caller is test-only.

### Reuse a borrowed view

Run the [host trial](../../../llp/0046.040.002.001-borrowed-host-views.rfc.md#measurements)
on Apple Arm64 with the same Lean and Ibex3 setup as above.
Set `IBEX3` to the absolute path of the source at `3b2d0647`.

```sh
cargo build --offline --release --bin laser
work=$(mktemp -d)
LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/borrowed.csv" \
  cargo test --offline -p laser-cli --bin laser measured_borrowed_view -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/borrowed.csv"
```

The right side of the [pairs](borrowed.csv) and [memory counts](borrowed.memory)
uses the generated Rust view over portable K. `view` uses the ordinary
build and `hint` additionally selects `--inline-record step`. Both
construct a view once per graph, then call `quick` with fresh loans
for the scratch columns. No machine solver runs in either candidate.

`live` covers preparation through destruction with one solve.
`rows` uses prepared graphs and buffers, includes validation
and resets the output columns before each solve. Suffix `0`
and both `rows_hint` cases replay all 475 pass-prefix calls
over 113 functions, including pass zero, convergence and the
original budget. Suffixes `1`, `2`, `4` and `8` are sensitivity
tests. They use limits from one through N minus one and finish
with a full solve. Production uses one solve per graph.

| Left arm | Work performed |
| --- | --- |
| `public` | Ordinary K `checked` with one graph scan per call |
| `view` or `noise` | Same K view without the inline request |
| `matched` | Safe wide Rust view with validation, pass cap and scratch check |
| `constructed` | Same Rust given valid geometry by construction |
| `base` | Ordinary K solver with both checks and the original limit |
| `prepared` | Same K given valid geometry, still checking scratch |
| `original` | Original Rust liveness rebuilt in the trial |
| `specialized` or `kfacts` | Specialized Rust or K using construction facts and effective width |

### Check records during construction

Using the same environment as the borrowed view trial,
run the [construction trial](../../../llp/0046.040.002.002-checked-construction.rfc.md#ibex3-measurements).

```sh
work=$(mktemp -d)
LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/writer.csv" \
  cargo test --offline -p laser-cli --bin laser measured_checked_writer -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/writer.csv"
```

For [paired timings](writer.csv) and [allocation counts](writer.memory),
both K views inline `step`. The original is called `view` in
the harness and the one with a writer is `hinted`. They share
the solver. Only the validation loop changes. The writer uses
the K predicate to check offsets on append. Rust converts
indices to word offsets using checked arithmetic.

| Comparison | Left | Right |
| --- | --- | --- |
| `live_write_scan` | Rust preparation then revised K scan | Writer and K solver |
| `live_write_previous` | Rust preparation then original K scan | Writer and K solver |
| `live_write_public` | Original public K entry | Writer and K solver |
| `live_write_repeat` | Writer plus explicit Rust target checks | Writer and K solver |
| `live_write_same` | Writer and prepared Rust solver | Writer and K solver |
| `live_write_constructed` | Rust preparation and prepared Rust solver | Writer and K solver |
| `live_write_matched` | Rust preparation, validation and solver | Writer and K solver |
| `live_write_base` | Ordinary K with original limit | Writer and K solver |
| `live_write_kfacts`, `live_write_specialized` | Specialized K or Rust | Writer and K solver |
| `live_write_original` | Rebuilt original Rust | Writer and K solver |
| `live_produce_rust` | Rust preparation and prepared Rust solver | Writer and prepared Rust solver |
| `live_make_scan`, `live_make_prepared` | Rust preparation with or without the revised K scan | Writer through finish |
| `live_write_noise`, `live_make_noise` | Repeat right arm | Writer with or without solve |

All `make` comparisons include destruction and exclude the
solver. The other comparisons include all of liveness from
the decoded function. `same` uses the writer's success to
admit the original buffers into a private Rust control. Its
Rust loop still uses checked indexing.

### Recheck named tails and helper placement

Use the same pinned Ibex3 checkout, Apple Arm64 environment
and Lean checker as the writer trial. Put `llvm-objdump` on
`PATH`. From the repository root, supply a second release
compiler from the parent of the proof change.

```sh
work=$(mktemp -d)
mkdir "$work/prior"
git archive ce6ff43b398949cc01ce85c412941d0ec496ad18 | tar -xf - -C "$work/prior"
cargo build --release --offline --bin laser --manifest-path "$work/prior/Cargo.toml" --target-dir "$work/old"
cargo build --release --offline --bin laser
LASER_EXTENT_BEFORE="$work/old/release/laser" LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/extent.csv" \
  cargo test --offline -p laser-cli --bin laser measured_checked_writer -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/extent.csv"
```

[Source variants](borrowed.py) all use the same writer grammar
and portable row body. [The paired driver](extent_pairs.rs)
checks the pass prefixes, graph construction, full results and
a second straight-line recurrence before timing. See the
[measurements](../../../llp/0046.040.002.003-tail-extents.rfc.md#measurements),
[raw batches](extent.csv) and [allocator counts](extent.memory).
`live_` includes the producer, scratch, execution and conversion.
`rows_` resets both columns and solves with the view already open.
`rows_line_` resets and runs the separate `run` function.

| Arm | Compiler | Minimum lengths | Named inline request |
| --- | --- | --- | --- |
| prior | previous | no | no |
| baseline (view) | previous | no | yes |
| oldreq | previous | yes | no |
| current | new | no | no |
| proved | new | no | yes |
| newreq | new | yes | no |
| candidate (hinted) | new | yes | yes |
| forced | new, force all checks | yes | yes |

For a variant suffix the variant is on the left and `candidate`
on the right. `inferred` compares `baseline` to `proved` directly,
`unhinted` compares `prior` to `current`. For controls with
`inferred_` before the control name the right arm is `proved`.
Otherwise the right arm is `candidate`. `rust` uses prepared wide
Rust or the Rust chain for the straight recurrence. `same` shares
the checked writer. `facts` and `kfacts` both mean specialized K.
Other control names follow the writer trial. Times exclude checks
of the answers. The forced variant retains runtime checks. Only
the earlier compiler with both minimum lengths and the explicit
request refuses to build.

### Checking fields in the authored solver

Use the pinned Ibex3 root, release compiler, Lean and Apple
Arm64 tools from the preceding trials. Run from the repository
root. The second command checks the negative instruction cases.

```sh
cargo build --release --offline --bin laser
cargo test --offline -p laser-cli --bin laser optional_field_proof -- --ignored
target/release/laser test-region examples/direct/linked_pairs.lsrk \
  examples/direct/linked_pairs.lsrm --replay examples/direct/linked_pairs.cases \
  --caller digest --exact-body --json
work=$(mktemp -d)
LASER_ENTRY_FIELDS=1 LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/entry.csv" \
  cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/entry.csv"
```

[Results](../../../llp/0046.044.006-entry-fields.rfc.md#measurements),
[raw pairs](entry_fields.csv), [memory](entry_fields.memory).
The [driver](field_pairs.rs) uses the same graph preparation
and reset on both sides of each solver comparison. The
[caller trial](caller_bench.rs) keeps the K validator. Only
`scanned` and `loaded` add the independent field scan. Only
`loaded` shortens the loop. `rows_short` and `rows_long` are
synthetic controls repeated under both application labels.

| Suffix | Left | Right |
| --- | --- | --- |
| scan | prior | scanned |
| body | scanned | loaded |
| total | prior | loaded |
| noise | loaded | loaded |
| matched | Safe Rust with graph validation and a scratch check | loaded |
| rust | Prepared Rust without graph validation | loaded |
| portable | Checked K view with explicit step inlining | loaded |
| base | Ordinary K | loaded |
| original | Original Rust rebuild | loaded |
| specialized | Rust specialized to the graph and active bits | loaded |
| writer | Checked K writer and portable solve | loaded |

### Reusing the validator walk

The [follow-up experiment](../../../llp/0046.044.007-reuse-fields.rfc.md#measurements)
uses the same Apple Arm64 environment, pinned Ibex3 checkout
and Lean installation as the preceding trial. From the repository root
the following commands exercise both the independent two-word example
and the five solver variants.

```sh
work=$(mktemp -d)
cargo build --release --offline --bin laser
cargo test --offline -p laser-ir recheck_the_whole_validator
cargo test --offline -p laser-cli --bin laser row_evidence
cargo test --offline -p laser-cli --bin laser optional_field_proof -- --ignored
sed 's/check fields/reuse fields/' examples/direct/linked_pairs.lsrm > "$work/gather.lsrm"
target/release/laser test-region examples/direct/linked_pairs.lsrk "$work/gather.lsrm" \
  --replay examples/direct/linked_pairs.cases --caller digest --exact-body --json
LASER_ENTRY_FIELDS=reuse LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/reuse.csv" \
  cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/reuse.csv"
```

[Paired times](reuse_fields.csv) and [memory](reuse_fields.memory)
use the earlier comparison key with the changes below. `walked`
and `reused` have the same K validator with a local coverage
check. The caller pays for no additional row traversal. The
adapter still checks origin, length, register bindings and cost.

| Suffix | Left | Right |
| --- | --- | --- |
| scan | prior (151 words) | scanned (151, separate scan) |
| body | scanned | loaded (143, separate scan) |
| audit | prior | walked (151, shared traversal) |
| shorter | walked | reused (143, shared traversal) |
| move_full | scanned | walked |
| move | loaded | reused |
| total | prior | reused |
| noise | reused | reused |

For all other suffixes the left arm is as in the preceding
trial and the right arm is now `reused`. The synthetic controls
also compare `matched` Rust. The assisted runs are test links
and do not select a native production implementation.

### From writer to Arm64

[Trial and assessment](../../../llp/0046.044.008-writer-entry.rfc.md),
[raw batches](writer_entry.csv), [heap requests](writer_entry.memory).
Use the same Darwin Arm64 tools and Ibex3 `3b2d0647` source
tree as above. This private comparison cannot select a
machine implementation for an ordinary build.

```sh
work=$(mktemp -d)
cargo build --release --offline --bin laser
cargo test --offline -p laser-cli --bin laser writer_tests
LASER_ENTRY_FIELDS=writer LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/writer.csv" \
  cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/writer.csv"
```

The [driver](authored_pairs.rs) uses the same finished
storage for prepared calls and the same checked writer
for integrated `scan` and `rust`. The right side is the
143-word Arm64 solver entered from a completed writer.
`rows` includes reset. `live` includes graph preparation,
conversion of both results and disposal. `build` ends
before allocating scratch and compares producers alone.
The right side for `build` is the experimental writer.

| Comparison suffix | Left side |
| --- | --- |
| scan | The same writer and loop with validation repeated in K |
| rust | Safe Rust reading the writer's borrowed slices |
| noise | Repeat the right side |
| portable | Ordinary checked writer and portable K with inline step |
| previous | Ordinary graph builder and the same K rescan and loop |
| specialized | Safe Rust specialized to the graph and active bits |
| original | Rebuilt original Rust |
| audit | Ordinary checked writer |
| writer | Ordinary graph builder |

The driver prints input digests per placement. Its link
checks couple the machine loop, C units and Rust writer
bindings. Those identities locate a particular experiment.
They cannot establish that the implementation is correct.

### Choose a different width for each column

[One word per liveness row](packed.md) compares prepared
storage, conversion and direct construction with the same
graph offsets, including handlers and wide fallbacks.

[Independent wide solvers](adjacent.md) compare two K schedules
with matched, independently tuned and original Rust. The author
used a frozen compiler and a shared checked writer.
