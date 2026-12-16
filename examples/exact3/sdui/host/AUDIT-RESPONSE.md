# SDUI host audit response

## Third review

The reviewer refuted the chart row on x86-64 Linux. The two PRJ1
findings concern tests that accepted changes to the limits. The previous
report combined the 49 tests in suite.lsrk with one private boundary
test in edge.lsrk. They are counted separately below.

### F1 · Target-dependent signed zero

The reproduction commit eba81ba7ba added both recordings before the K
fix. The unchanged implementation failed A1–A7 and A12 on the x86-64
table in Pilot, native O3 and native ASan/UBSan. All other 58 tests in
the combined replay passed. The arm64 words came from stock Rust here.
The x86-64 words are the reviewer's stock Linux observations transcribed
from the F1 table. They have yet to be regenerated locally on Linux.

In chart.lsrk, sh_domain uses the right operand on finite ties for the
pinned x86-64 Rust fold. On arm64 the minimum of opposite zeros is
negative and the maximum is positive. The Bar and Area baseline applies
the same rule to min(y_min, +0). Both implementations run in one K
program. The adapter passes only the target bit in addition to the
original inputs. Chart coordinate products and bar offsets now round
into f32 locals before the final addition.

* oracle/chart.rs records each of the eight charts through lower_chart.
  Every test_sh_zero_a* checks all four public fields by their binary32
  words. The full check requires byte equality with the local target's
  recording and replays both target tables. The earlier three hand-coded
  expectations have been removed.
* oracle/zprobe.rs compiles at -O and records min and max for all four
  ordered zero pairs. oracle/writers.rs compares K's public extrema
  with the probe. It also compares A1–A14 and S1–S8 against the stock
  host, including the full chart result and the A9 error. The common
  vectors include test_sh_scatter_overflow for that exact diagnostic.
* oracle/mutations.tsv guards the baseline, both sign choices and all
  four x86-64 comparisons. U5 fails test_sh_zero_a3_aarch64. Removing
  the x86-64 baseline rule fails test_sh_zero_a3_x86_64.

The arm64 Mac has the x86_64-unknown-linux-gnu Rust target. Cross-compiling
the probe with -O --emit=asm produced minsd and maxsd with the second
argument as source. No Linux runtime or local emulator is available.
The lane forbids installs and remote execution. The full x86-64 run is
outstanding and chart.rs remains partial. A Linux checkout can run
the same check. If wasm-ld or Node is missing, evidence names what
was unavailable and the native stages still run.

### G1 · Sandboxed 513-node header

oracle/prj.rs records 25-byte PRJ1 headers through from_prj1_bytes.
test_sh_sandbox_header lends space for 513 rows, so the destination
guard cannot mask the budget check. A declared 512 reaches the first
missing node and returns Truncated (3). At 513 the decoder returns
BudgetExceeded (5) from the header. U2 changes >512 to >513 and fails
this test. The fixture with zero captured transport frames separately
tests the writer. Its two sh_large_scene observations cover 600 and
513 nodes. The report lists the PRJ1 writer observations separately
from frame counts.

### G2 · Exact final string length

oracle/prj.rs records the stored length from stock to_prj1_bytes for
65,534, 65,535 and 65,536 ASCII bytes. test_sh_text_limit runs the
actual sh_put_str with the source slice ending at the last character.
It checks the cursor, error, two-byte prefix and every retained byte.
The exact limit keeps all 65,535 bytes. U7 changes >65535 to >=65535
and traps at index 65,535 of a 65,535-byte slice. Both G1 and G2 controls passed before the edits
were applied in scratch. scene_project.rs returns to complete.

### Third review verification

As a separate check, Cargo type-checked sh_record and sh_compare, then
the integrated host and server libraries and their tests, for
x86_64-unknown-linux-gnu in release mode with the lockfile offline.
The integrated check initially lacked x86_64-linux-gnu-gcc. Zig
rejected Cargo's four-part target name, then succeeded with its
x86_64-linux-gnu spelling and llvm-ar. The host emitted warnings.
This step checks the target-specific Rust code without linking or
running a Linux executable.

The clean archive at 321beb6260 ran on macOS-27.0.1-arm64-arm-64bit.
All 84,658 manifest entries matched after the four modes.
The stock recorder matched 15 fixtures, 152 transport frames and
433 common observations, plus 8 aarch64 domain cases.
Both target tables ran in K. The main suite passed 67 tests and
the separate private boundary unit passed 1. All 68 passed in Pilot,
native O3, ASan/UBSan and release Wasm. Standalone replay and sample
both passed 68 with RUST_TREE unset. Each of the 61 named faults
failed the designated test. Each named run links that test with its
transitive K declarations.

| Lean unit | Sites |
|---|---|
| Native host | 2,188 approved and 1,868 residual |
| WebAssembly suite | 3,850 approved and 2,010 residual |
| WebAssembly boundaries | 2,448 approved and 1,883 residual |

These units overlap. The stock and integrated lists matched for
17 host and 40 server tests. The suites reached 75 bindings and the
supplemental caller reached 5 more. For all 80 bindings the harness
confirmed a caller failed both when skipping K and when replacing
a successful result with an error. The stock control without K traces
failed the call coverage gate for every binding. These controls
demonstrate calls and error propagation. Recomputing results in an
adapter after unwrapping a successful K call would require separate
inspection.

The two new sweeps rejected 76 of 80 edits initially. All four
remaining edits failed the additional chart tests. No new equivalences
or timeouts were counted. The hash check covered 89 files.
Separate scratch edits to chart, PRJ1, the x86-64 vectors, replay,
Wasm driver, result table and a vendored declaration each caused the
hash check to fail. The ten unchanged implementations retain their
older compiler pins and samples only as history.

Seven pairs of 1,000,000 role lookups yielded medians of 654,916 ns
for Rust and 1,702,542 ns for K with binding overhead. Each checksum
was 4,200,000. The scalar role lookup allocates no heap memory. This
benchmark does not measure whole-host performance.

## Second review (historical)

The reviewer confirmed the three complete source rows and both replayed
test files. The verdict was **verified with gaps**. All 62 edge inputs
agreed, including the signed-zero chart cases. The three gaps were in
dependency freshness and test coverage. The coordinator reserves rung 4.

### F1 · Stale vector dependency

The clean check at the reviewed integration revision stopped on
`AssertionError: vendor/vector/wire.lsrk`. After merging `e8e8008207`
I copied the current [vector wire](vendor/vector/wire.lsrk) and
[core types](vendor/engine/core/types.lsrk) without changes. The core
types also differed at this newer revision. The 20 vendored base files
already matched snapshot 007. The [check](oracle/check.py) still
compares peer files byte for byte, checks base against its published
snapshots and compares the fresh recording with the committed vectors.

### F2 · PRJ1 delta eligibility

[The replay](oracle/replay.lsrk) now checks the frame type, node count
and first emitted node. With revisions 8 and 6 and one text edit,
requests for 5 and 7 require both nodes in a full frame. A request for
6 returns only the edited node. Changing Text to Kpi in one frame
forces a full frame. The check also varies the kind at node 300 of a
512-node sandboxed scene and checks the empty current-revision delta.

[The writer comparison](oracle/writers.rs) adds one million histories.
It varies each condition independently, including the revision, node
kind, parent, index, profile, arena, skeleton and length. Each K result
must match the entire Rust frame or the exact refusal. The supplemental
[public caller](oracle/routes.rs) includes P1, P2, P3 and P11. The
stock and overlay programs must print identical output.

### F3 · High semantic tags

The replay checks the spelling and length of `component-island` at 128
and `deferred-slot` at 129. It also checks 127, 130 and a short buffer.
The native comparison calls K for all 256 possible tag bytes and checks
both roles and spellings against stock Rust for every defined kind.
K supplies the spellings for the K writer inputs. The public caller
also visits every defined kind through the integrated crate.

### Second review fault controls

The unchanged Wasm sample passed. Each of the five edits that escaped
the earlier sample now fails the named K test below. Each edit is in
[the regular fault list](oracle/mutations.tsv).

| Edit | Test | Native evidence |
| --- | --- | --- |
| A1, ignore the previous revision | `test_sh_delta_topology` | Reapplied to native K, first disagreement at eligibility case 0 |
| A2, ignore a kind change | `test_sh_delta_topology` | Reapplied to native K, first disagreement at eligibility case 10 |
| A4, reduce the minimum x range | `test_sh_plot_bounds` | The reviewer also observed a mismatch on generated Scatter case 33,909 |
| A6, change the high tag offset | `test_sh_island_tags` | Reapplied to native K, wrong spelling at 128 |
| A7, negative zero baseline | `test_sh_plot_bounds` | The reviewer also observed a mismatch on generated Area case 2 |

The chart replay checks a range of 5e−13 and the threshold of 1e−12.
For an all-positive series it checks the sign of the Bar and Area
baselines and the positive Line minimum. A3, A5 and A8 were already
refused by the PRJ1 error, SDV1 and projection tests.

### Clean run and mutation sample

The clean archive of `9985d933ac` used compiler `3214567e` and Rust
1.100.1. All 40 K cases, 33 named fault controls, 17 host tests and
40 dependent server tests passed. The server and remaining skip controls
had been outside the reviewer's time budget. Each of the 72 direct K
bindings had a failing skip control. The benchmark, standalone replay
and Wasm sample also passed. All 67,140 entries in the source manifest
were unchanged. The later work below extends this run.

The [current sample](oracle/mutation-round2.tsv) records the compiler
on each row. I reran `kmutate` on PRJ1, scene projection and chart for
the new audit tests, and on the two new implementation files. Of 200
edits, 197 failed immediately. Two chart changes preserved the result.
One storage change refused a batch with no new rows. The added checks
for empty and populated stores with zero writes now reject that edit.
I also added it to the regular named fault list.

The seven unchanged modules retain their 280 results on `91ed8193`.
In total, 466 changes failed and [14 have equivalence arguments](mutation-survivors.tsv).
Build failures count as refusals. No sample timed out.

### Additional K ownership

The [slot and event operations](storage.lsrk) and [JNI helpers](jni.lsrk)
extend the partial rows. The [core replay](oracle/replay.lsrk) now calls
the merged K quota and rollback implementation. The [coverage table](coverage.csv)
names the public maps, graph snapshots, session, callbacks and platform
operations that remain in Rust. The [research notes](research.md)
describe the costs and the parts that require Rust-owned state.

### Final verification

[The current evidence](evidence.json) comes from the expanded archive
`6e111108d1` with compiler `3214567e` and Rust 1.100.1 on macOS arm64.
All 44 cases passed on optimized native, ASan/UBSan, Pilot and release
Wasm. All 40 named faults failed their intended tests. The unmodified
host and server passed 17 and 40 tests respectively. They reached
75 direct bindings, including all six new ones. The supplemental caller
covered the other three. Each of the 78 skips failed on its first caller.

The PRJ1 eligibility stream matched 785,682 full frames, 214,286 deltas
and 32 refusals. The separate storage comparison matched one million
slot batches, one million cell comparisons and one million event
operations. The benchmark and both standalone modes passed. The latter
ran without a Rust tree setting. All 67,146 entries in the archive
manifest were unchanged. Linux and Android remain untested.

## First review

The first audit found two wrong chart domains, a missing delta comparison
and gaps in generated coverage. This response covers the fixes in the lane.
The second review confirmed the corrected results on all 62 of its inputs.

### F1 · Chart domains lost the sign of zero

I reproduced C1 and C2 before editing [chart.lsrk](chart.lsrk).
Both Wasm exports returned status 0 with a false result. In the Line
example the x coordinates were +0 then −0. In the Bar example the y
coordinates had that order. A strictly smaller comparison cannot
distinguish those zeros.

The extrema loop now breaks ties on finite equal values using their
binary64 representations. Only zeros can differ in this case. The minimum
keeps −0 and the maximum keeps +0 when both occur. Bar and Area continue
to replace only a strictly positive minimum with a zero baseline.
The replay tests `test_sh_zero_line`, `test_sh_zero_bar` and
`test_sh_zero_reverse` inspect binary32 metadata returned by the actual
lowering call. Two named faults restore each old minimum comparison.
The stock and integrated [caller](oracle/routes.rs) print all four domain
words for C1 and C2. Rust's zero tie choice was observed on macOS arm64.
The comparison keeps signed zeros distinct on every host.

### F2 · IEEE equality in PRJ1 deltas

The existing K comparison already uses floating-point equality. The
missing test now encodes a delta for each optional numeric column
(number value, minimum, maximum and step). It checks frame kind, byte
length and emitted node count. Switching between signed zeros omits
the node. Reusing the same NaN payload includes it. A one-bit subnormal
change also includes it. This catches a wrong choice even when the
encoder omits a nonfinite number from the payload.

### F3 · Generated comparisons for the writers

[writers.rs](oracle/writers.rs) runs in the normal native comparison.
The stock and K-backed implementations receive the same typed inputs.
Failures include a case index, seed and the input. Each entry gets
one million comparisons. The count for chart lowering spans all six marks.

| Entry | Comparison and boundary cases |
| --- | --- |
| `to_json_bytes` | Exact bytes for optional properties, control characters, UTF-8, actions, extreme numbers, NaN and infinities |
| `to_prj1_bytes` | Full and delta bytes or the same refusal, including profile limits, long UTF-8, assignment counts, hidden fields and float equality |
| `encode_hit_targets_wire` | Exact strings for arbitrary binary32 coordinates, decimal ties, signed zeros, extreme indices, delimiters and newlines |
| `lower_chart` | Public error text or every public result field, including target order and raw coordinates, wire, base64, labels, domain words, legend and ticks |

The pie comparison uses the shared portable libm reference and records
differences against platform Rust separately. Other marks use the stock
crate directly. Numeric NaNs compare by class. Signed zeros and all
other numeric results compare by bits. Encoded bytes compare exactly.

### Mutation checks

The following changes are in [the named fault list](oracle/mutations.tsv).
Each must fail the indicated replay test. The supplemental Rust caller
also compares these cases on both sides of the integration.

| Audit change | Test | Distinguishing input |
| --- | --- | --- |
| M2, compare float bits in deltas | `test_sh_delta_ieee` | Same NaN bits and opposite signed zeros |
| M5, accept one extra label byte | `test_sh_label_limit` | Two points with names of 65,518 through 65,520 bytes. The middle label must report the exact 65,536-byte error |
| M8, mask the assignment count | `test_sh_assignment_limit` | Counts 65,534 through 65,537. The encoded count saturates at 65,535 |
| M9, advance the final scrub partition on equality | `test_sh_scrub_nan_neighbor` | Sorted coordinates [0, NaN] with pointer 0 |

M9 looked equivalent for finite targets. With the NaN neighbor, advancing
on equality makes the distance comparison unordered and selects index 1.
Rust selects index 0. This input is also in the native comparison.
The existing tests for M1, M3, M4, M6, M7 and M10–M12 remain in place.

### Check and ownership

The Wasm runner isolates exports and reports every failure before exiting
unsuccessfully. The original million-input fixture streams remain. An
additional pass varies every distinct nonempty seed. SDV1 now selects its
primary seed by success and length, removing a positional assumption.

The coverage table keeps Rust ownership explicit for runtime storage,
remote region maps and snapshots, FFI handles and module reexports.
The audit found no Rust implementation fallback in the three portable
modules. The adapter continues to check span widths before packing.
Infallible APIs still have no recoverable error for a span over the u32
ABI limit. The platform JNI and Android files remain outside the K claim.

### Independent edits and the new sample

I applied each of M2, M5, M8 and M9 in isolation to a scratch copy.
The unchanged Wasm sample passed. Each edited sample failed its named
test, as did the two individual F1 reversions. I also linked a fresh
native library for each M edit and ran the stock comparison. The first
disagreements were PRJ1 case 10 for M2, Line case 24 for M5, PRJ1 case 2
for M8 and the two-target scrub query above for M9.

The [new inventory](oracle/mutation-response.tsv) records 40 changes
per implementation file. Each invocation of `kmutate` used the copy's
joined K and committed tests via `./check.sh sample`. Of 400 changes,
380 failed immediately, including build failures. No timeout counted as
a failure. The sample spans test revisions as the checks were added.

Six chart changes exposed further gaps. [The boundary test](oracle/edges.lsrk)
now checks invalid UTF-8 in raw label bytes, CR/LF/pipe replacement,
the inclusive maximum on both viewport axes, a short output buffer,
and the error strings for statuses 15 and 18. I reapplied each change,
including both operator positions on ambiguous lines. All six failed.
The [equivalence table](mutation-survivors.tsv) explains the remaining
14 changes. For example, the next sweep check also skips nonpositive
pie slices, and reassigning an identical binary64 maximum preserves
all bits.

### First review verification from a clean archive

The first review’s full check and benchmark used the
implementation, replay and private boundary tests from archive
`2f9c54c2e` on macOS arm64. The lane supplied compiler `91ed8193`
(Update 5) and Rust 1.100.1. The full check verified all 20 vendored
base files against snapshot 006 and compared the other vendored K
files with the merged sources. The vector wire copy was refreshed
before the run.

* All 37 cases passed on optimized native, ASan/UBSan, Pilot and release
  Wasm. All 28 named faults failed the expected tests. The sanitizer
  stall reported by the reviewer did not recur in either clean run.
* All 17 host tests and 40 server tests passed. Skipping each of 72
  direct K bindings made a caller fail. The first caller selected for
  `sh_wire_error` still passed. A second caller failed as required.
* The [coverage table](coverage.csv) contains 11 distinct Rust files.
  Each of the three complete source rows reached rung 3. Four other
  source rows remain partial. Both Rust test files are replayed.
* Standalone replay and development Wasm passed with `RUST_TREE` unset
  and a separate build directory. All 54,691 archive entries were
  unchanged after the four modes. Linux and Android were not run.
