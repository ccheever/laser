# Bytecode port research

## Instruction scan

The named baseline is a 256-instruction mixed body (Number, Str,
Command, Return repeated 64 times). Time 2,000 complete scans per sample
with the same six scalar fields folded into a wrapping checksum. Compare
optimized Rust and release K through its native ABI, alternating order
after warmup. Keep all seven pairs, count the caller's fixed scratch
bytes and record process peak RSS. This measures a synchronous boundary,
including copying the K instruction window and folding it in Rust. It
does not measure whole-plan admission or establish shipping parity.

Vendor files are unchanged. The join selects ce_instruction and its
constants from core-eval. CpInstruction and CpLiteral come from the
frozen schema. Raw u64 payloads avoid float canonicalization. The Rust
harness links exact-core-plan and includes the private source unchanged
to observe instruction counts, order and errors. The test profile sets
external dependency optimization to zero for both reference and overlay
to bound cold build time on the shared machine.

## Domain analysis

The first Lean gate refused cp_bytecode_valid with "function 17 failed
Lean cutpoint check". Binding both endpoints to locals passed. The
branch walker uses a stack of deferred right arms and one bit per
derive and depth. It rescans the byte ranges for decisions instead of
building a vector of decoded steps. This saves a body-sized loan at
the cost of repeated decoding on a deep branch. The limit remains 32.
The caller supplies transient backing. The domain owns publication of
the ordered value prefix and discards the entire branch on failure.
Slot writers retain their already observed prefix.

## Queries and dependency order

The local dependency queue follows exact-core demand/bindings.rs,
whose DependencyOrder has no provider in the merged core K work. It
records one edge per read, in order, and keeps FIFO readiness and join
tracking separate. Resource surface reads use a LIFO walk with derive
bits, two resource flags and an ordered unique UTF-8 result. Host and
runner name classification uses plan/semantics/sources.lsrk unchanged.
The new query ABI returns one body per predicate call batch. Rust
makes the external calls. The fixed command predicates execute in K.

The optimized driver first failed with "panic strategy abort ... incompatible"
and then "could not parse bitcode object file" (LLVM 23 versus Apple 21).
Matching the release profile with -Cpanic=abort and using rustc thin LTO
fixed linking. wait4 records the child peak RSS without the compiler.

## Differential and integration

The initial 151 tests passed on optimized native, forced-check native,
Pilot and wasm32 in Node. They included 137 projected plan cases. The
expanded suite takes the remaining owner fixture through compile_path,
replays the shared hello census bodies at both sizes, and mutates the
optional display and toggle control-flow words as in tests/hello.rs.
It includes paginated cycles, repeated derives at the depth boundary,
signed zero, clipboard aliases and lazy cache results. Plan input rows
precede their expected query results in oracle/vectors.tsv. A status of
one with a nonempty prefix is observable for an open writer.

On the first integrated trial, both trees ran 492 passing tests with
17 ignored and one failed. The unmodified engine/core-plan/tests/census.rs
printed "census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT
before updating the ledger". The expected ledger starts at 81 apps,
the stock and overlay reports at 83. Both files had SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The failure stays in the check.

The native archive imports CpInstruction, CpLiteral and CpClipboardSite
from a scratch sibling copy of the frozen types. The remaining private
fragments use record parameters and mutable loans. The portable source
join is also used for replay and the standalone verifier.

## Timing and memory

The first rotate-XOR checksum cancelled on repeated identical blocks
and produced 2,000. I added a wrapping multiply to both drivers and
repeated all seven pairs. The replacement checksum is
11813730563728756445 for each arm and each pair. baseline.txt holds
the raw nanoseconds after one warmup pair. The median paired K/Rust
ratio is 1.485. Individual medians are 4.711 ms for Rust and 10.408 ms
for K. The process had 1,998,848 bytes peak RSS and K used a 12,304-byte
result loan. The RSS includes both implementations and the harness.
Shared-machine variation was large, with three reversals of the
faster arm. This gives a reproducible workload for later measurement.

## Mutation sample

I ran kmutate on each of the ten implementation files with its default
seed and three mutations per file. CP_TYPES points at the absolute
path of the frozen parent types file so a disposable group can find it.
I used the following command in the lane environment, once per file.

```sh
kmutate "$file" --root . --max 3 --jobs 1 --out "$output" \
  --run 'source "$LANE_ROOT/lane-env.sh" && ./check.sh mutant'
```

The initial replay refused 25 of 30. oracle/kmutate.tsv retains those
observations. The expanded tests refuse the same five surviving edits
individually. oracle/seeds.tsv contains 26 edits and oracle/followup.tsv
contains seven. The sampled and named edits overlap.

| Original survivor | Added observation | Repeat |
|---|---|---|
| dispatch op 21 excluded | Invalid private branch span | followup |
| domains arm comparison always false | Binding copied across two descriptor indices | followup |
| queries past-end cursor succeeds | Cursor one beyond an empty table | followup |
| tables rejects exact capacity | 15 words accepted and 14 refused | seeds |
| orders flips paginated selection | Query-key edge closes a resource cycle | seeds |

The previous suite compared 2,474 Rust results. There are 2,256 operations
on 184 plan projections, 146 scan and literal cases, 60 guard calls
and 12 guard flows. The scan generator uses seed 0x5eed, with a
separate exceptional-number set. A dash now represents a zero-length bytecode pool in oracle/vectors.tsv. Repeated plan queries
share an input, so test counts differ from result counts.

## Limits and shared assembly

The differential suite samples the crate's fixtures and selected
mutations of those inputs. It does not reconstruct a vector from every
individual Rust test. The unchanged crate tests exercise the runtime
adapter separately. No Rust test file belongs to this group. The
mutation sample gives no exhaustive guarantee for arbitrary corrupt
descriptors, every policy combination or resource exhaustion.
The adapter projects admitted plans per call, so full session timing
will include costs outside this scan baseline. Views and iterators
returned to Rust can be materialized eagerly in a result loan.

The standalone graph now uses the base 007 text implementation, core-eval
wire decoder and plan alias and source fragments. The standalone join
selects whole declarations in oracle/join.py. The bytecode manifest
provides the plan reader and base_compare in the combined library.
orders.lsrk supplies the missing exact-core dependency order.
The checked-in ten-group join at 404779dbb reported LSR0102 for
base_read_decimal, base_padded and PLAN_CODE_LAYOUT, followed by
LSR0107 unsupported call target errors. Omitting bytecode left the
same errors. Adding these providers resolved that build. See NOTES.md for the updated graph.

The stock census delta against tests/census.tsv includes new app rows
for frame and web-fixture/routes/appearance. The apple-appearance row
also adds three style findings. The ledger comparison itself belongs
to the test group. Both candidate output files are preserved in the
scratch run by oracle/integration.py.

## Compiler refresh and silent-result audit

The initial release and the refresh used the pinned Rust toolchain.
The compiler changed during the audit. The final run uses one fixed
copy of the 2f0700f0 executable for every command. The source of the compiler pin is
K_PIN or LASER_PIN and the Rust identity comes from rustc --version.
The core-plan scan listed seven false alarms, with no known real
wrong results. The standalone source checks duplicate top-level names
before building. There is no f32 arithmetic, Slice[i64], arena or
loop invariant in this group's implementation. The largest production
array is 132 u32s for branch continuations. Replay uses a 1,152-word
u64 result buffer and two 1,024-word u32 buffers, below the 64 KiB
wasm stack. The archive imports the shared records. The standalone
source includes them once for the verifier, wasm and three-way replay.

cp_bytecode_word used one nonliteral needle. The current compiler
handles it, but the explicit bounded comparison makes the byte access
and rejection of short spans visible. The alias vectors change the
first and last bytes independently, shorten the name and extend it.
The remaining eq_at calls use literals behind length checks.

## Refresh observations

The 400-edit sample in [oracle/km40.tsv](oracle/km40.tsv) used the
following command on each of ten implementation files at 8f98b9b52.
The unmodified copy first passed 215 tests. The K source came from
the copy and CP_TYPES pointed at the original parent schema.

```sh
kmutate "$file" --root . --jobs 4 --timeout 90 --out "$output" \
  --run 'source "$LANE_ROOT/lane-env.sh" && ./check.sh sweep'
```

293 edits failed the initial check and 107 survived. There were no
timeouts. Each of the two equivalent edits has an argument in
[mutation-survivors.tsv](mutation-survivors.tsv). The other 105 are
covered by the expanded Rust vectors or private tests. Two rows in
flow had multiple possible comparison sites on one line. The original
mutated files were compared with the unchanged join to recover each
edit. The repeat includes all plausible sites for those two rows,
giving 107 explicit edit checks after the unmodified control.
[oracle/recheck.tsv](oracle/recheck.tsv) gives the exact before and
after lines. The resource name change moved two query sites by eight
lines. The driver verifies the full original line before every edit.

The first expanded wasm replay passed 461 of 464 tests. The MIDI test
had included unrelated words in the mutation range. Its corrected
header limits that range to zero rows. Native replay then had the
same two remaining failures, 3191 on plan 33 and 1283 on plan 254.
A 528-byte pool requires more than 1,024 output words. Expanding
the loan avoids testing a retry status against a final result.
Two resources with identical names also exposed a mismatch in the
string ID of the one remaining after filtering. K now selects the
first index of that name. The oracle and input bytes stayed fixed.
All 466 extended tests then passed on wasm. The final run also
uses the updated checked plan alias reader.

## Further checks after the query fix

A second default 40-edit sample on queries.lsrk used two workers and
the expanded suite. [oracle/queries-refresh.tsv](oracle/queries-refresh.tsv)
records 39 refusals, no timeouts and one survivor. Replacing the
LoadResource test with true gave a false read for Str(0) with one
resource. The extended private surface test observes the resource bit
and the output when the operand is identical but the opcode changes.
The unchanged control passed 466/466. The new edit passed 465/466,
failing only test_cp_bytecode_surface_limits. This is the last line
in oracle/recheck.tsv, bringing the exact edit list to 108.

The first recheck left the orders.lsrk line 77 swap undetected.
Swapping gate and argument reads for a single destination can leave
the final order unchanged. A new private test observes the first
allocated edge on a short loan, then repeats with space for both
edges. The unchanged control passed 467/467, the swapped version
466/467. The failure was test_cp_bytecode_gate_before_arguments.

The compiler pin changed during these checks. For the final run I
copied the 2f0700f0 executable into scratch, compared it byte for
byte, and ran the check with LASER pointing at that copy. The check
uses one mutation worker during the two Cargo runs, then three once
Cargo finishes. Each has an independent build directory. The named
laser tests run alongside them.

## Repeated scan baseline

[baseline-refresh.txt](baseline-refresh.txt) contains seven additional
pairs with the same checksum in both arms. The median paired K/Rust
ratio was 1.473. Rust and K medians were 6.789 ms and 9.997 ms.
K used a 12,304-byte loan. The combined peak RSS was 1,998,848 bytes.
This is a noisy shared host. There is no per-arm RSS measurement.

## Shared assembly

At 57ddbe47c both display and links now supply declarations previously
missing from the lead graph. The parent adds them again. Its build
reported `duplicate Lean function 305`. Counting declaration names
showed 20 duplicates with or without bytecode. Removing the two
redundant parent blocks in scratch left 678 unique names and passed
all seven build and link steps. [NOTES.md](NOTES.md) gives the exact
change, and [join-probe.json](join-probe.json) records this diagnostic.
The parent build remains the lead's responsibility.

At 9a723f226 the lead reassigned the plan reader and base_compare
to bytecode. The manifest now supplies the selected declarations and
the standalone join verifies them against the vendor snapshot. The
standalone source before and after the switch compared byte for byte.
Update 3 (2f0700f0) is an ancestor of this integration commit. The new
compiler also checks duplicate declarations and wasm frame limits.

The synchronized lead harness stops on SC_NONE in the sites and
native projections. The same conflict remains when bytecode is
omitted. The two files also define the same sc_flag function.
Selecting only the native definitions exposes the following errors.

```
[LSR0102] unknown K function `base_read_decimal`
[LSR0102] unknown K function `base_padded`
[LSR0102] unknown identifier `PLAN_CODE_LAYOUT`
[LSR0107] unsupported call target in K
[LSR0105] integer literal 9218868437227405312 does not fit `u32`
```

Restoring the decimal, layout and radix fragments as in NOTES.md
cleared the errors. The corrected scratch build passed all seven
steps on compiler 2f0700f0, with 4,246 approved and 4,251 residual
sites at verification. That historical diagnostic is preserved as
join-probe-synced.json at 45fefc1ec7.

## Earlier evidence at 2f0700f0

The native release archive had 592 approved and 963 residual Lean
sites. Standalone verification passed. Rust 1.100.1 reproduced all
3,358 expected results on the committed inputs. The 463 main tests
and then the 467 extended tests passed on optimized native, forced
checks with sanitizers, Pilot and wasm32. The extended wasm build
had 1,924 approved and 1,056 residual sites. The named tests refused
26 main faults and seven additional faults. All 108 exact edits
were refused after a 467/467 wasm control.

The stock and adapter outcomes were identical by test name. Each had
457 passes and one census failure in exact-core-plan, 35 passes and
17 ignored in exact-core-cost. Both census files had the same digest
as the first trial. The two Cargo exits were 101. The group check
returned 1 for integration alone. The original fixture ledger and
all Rust assertions remain unchanged.

## Independent audit refresh

The integration tree at 513a16a27 already included the removal of
the two copied parent coverage claims. The new group work starts
with ac2fc9952, which refreshes the base text snapshot to 006 and
withdraws the code.rs claim pending the regression tests. The
three text declarations in use are unchanged. I committed the new
oracle inputs at d1fce3d3f before changing either implementation.
The otherwise unchanged wasm suite printed the following results.

```
473/477 passed
laser_test_cp_bytecode_plan_359 1171
laser_test_cp_bytecode_plan_360 1171
laser_test_cp_bytecode_plan_363 1171
laser_test_cp_bytecode_72 0
```

The first three are op 17 status differences for bindings with
identical expression spans. The last is the flow group containing
Call 63 and 255. After ba65236e6 the older private press test also
needed to distinguish the IDs it had treated as equal. The first
post-fix run showed 476/477 with that private test alone failing.
The updated test requires the mismatch and the equal-row match.

The old resource path used a linear search for the first pool ID
on each insert and shifted the result window to keep it sorted.
The new path uses the two words per pool entry that fit in the
projected table loan. Stable merging preserves canonical indices
across filtering and duplicates. It costs O(S log S) byte-string
comparisons for S pool entries when any name is selected. With no
eligible resource it skips the sort. This still sorts unrelated
strings when only a few resources are read. The first combined
function failed the Lean cutpoint check. Splitting traversal and
publication fixed that without changing any expectation.

The generated suite ran from a clean archive of 6973561f4 with
compiler 91ed8193 and Rust 1.100.1. It uses seed 9486485818483546499.
Each stream drives multiple comparisons. The reverse-name sample
in that run timed the production K query after projection and
the pinned Rust query including set construction. Times are ns.

| Names | Rust | K |
|---:|---:|---:|
| 500 | 101166 | 37958 |
| 1500 | 246000 | 108250 |
| 3000 | 830958 | 268750 |
| 6000 | 1140750 | 467041 |

These are single observations in the differential build. Rust
uses test profile dependencies. The timings demonstrate the large
case ran, with identical output. Host scheduling was variable and
the paired release scan remains the baseline for timing claims.

The additional mutation sweep used a frozen copy at 81ad318ff
with the group manifest and parent types. It ran this command for
each implementation file using the sourced environment.

```sh
export CP_TYPES="$(cd .. && pwd)/types.lsrk"
kmutate "$file" --root . --max 8 --jobs 3 --seed 37 --timeout 150 \
  --out "$output" --run './check.sh sweep'
```

An initial attempt had overlapped edits to the live working tree.
I discarded its results and ran all ten files again from the frozen
copy. No timeout occurred in the recorded sample. The initial
attempt also prompted the drop-then-bind regression case. The
independent review covered the visible Rust results and a separate
ABI observation for string identity. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
for the correspondence between findings and checks.

## Region guard and clean rerun

At 6973561f4, 29/29 named and 7/7 supplemental mutations failed
their tests. The final recheck caught 115/116. The sole miss was
domains.lsrk line 27. Removing the early return when p[35] was zero
still passed all 480 tests. The press test used two different IDs
with that flag clear, so full identity rejected the pair regardless
of the flag. The check reported both failures.

```
Rung 2 exit 1
RuntimeError: [('recheck', "[('domains.lsrk', 27, 'if false: return false')]"), ('integration', 'Integration did not pass. See rung 3.')]
```

The private membership test at 5b1959fac uses an identical copied
row before and after setting the region flag. It then changes only
the written field. The second run used a fresh Git archive of that
revision, the parent types and the published base snapshots. I
verified that its joined K and test inputs match the working tree.

The same seeded reverse-name comparison produced these timings in
the second run. Output equality held at all four sizes. The 1,500
row observation illustrates the noise on this shared host.

| Names | Rust ns | K ns |
|---:|---:|---:|
| 500 | 115000 | 44875 |
| 1500 | 436750 | 1011584 |
| 3000 | 988166 | 219291 |
| 6000 | 899167 | 443667 |

The repeat refused the disabled region guard with 479/480. The
release library certified 596 sites and retained 1,004 checks.
The main and extended wasm32 builds certified 1,912 and 1,972
respectively and each kept 1,097 checks. The full run confirmed
the two suites passed 476/476 and 480/480 across targets. All 36
named and 116 replayed mutations were rejected. Each of the six
bypass controls failed the specific output assertion for that
export. Both Cargo runs had 492 passes, 17 ignored and only
app_and_declared_fixture_plans failing. They generated the same
16,499 bytes as each other. The combined command exited 1.

```
Rung 2 exit 0
RuntimeError: [('integration', 'Integration did not pass. See rung 3.')]
```

## Release scan after the audit

The release build for `./check.sh bench` disables Cargo profile LTO
so the standalone Rust driver can link the pinned artifacts. Each
recorded pair performs 2,000 scans of 256 instructions per language
after one warmup pair. The run alternates order. All seven checksums
matched. The median per language was 4,468,334 ns for Rust and
6,147,791 ns for K. The median of the paired ratios was 1.394.
The output loan was 12,304 bytes. Peak RSS of the combined driver
was 2,048,000 bytes. See [baseline-audit.txt](baseline-audit.txt).
These observations cover scanning only.

For a separate K-only check I generated the native join from the
archived K files with RUST_TREE and EXACT3_BASE unset. The two
source files matched the full run byte for byte. A release archive
build in an empty cache compiled both modules with zero cache hits
and reported LEAN 596/1600.

## Confirmed files and follow-up checks

The independent reviewer confirmed both coverage rows at rung 2 on
Linux. That host ran 25 passed and six ignored in exact-core-cost.
The previous macOS check had 35 passes and 17 ignored. The checker
records the test names and statuses on the current host and compares
stock with the overlay on that same host. Neither host passed the
stock fixture census.

The merged integration tree at e8e8008207 includes the compiler
sources at 3214567e49. This is the installed successor to the
335a4d45 build described in Update 6. I checked the compiler tree
against the environment pin. A separate K-only archive build with
RUST_TREE and EXACT3_BASE unset and an empty cache compiled both
modules. Lean approved 597 sites and retained 1,003. The base text
file in snapshot 007 equals 005 and 006 byte for byte.

The two rows already use K for the storage algorithm and callback
decisions. The adapter borrows the caller's read-only Plan and
supplies result and scratch capacity. K chooses the live rows, visits,
ordering and command batches. Caller-supplied closures can capture
state, so they still execute at the Rust interface. A same-module
noncapturing K function parameter cannot substitute for an arbitrary
host callback. The lead retains the executable join for the combined
owners and the standalone archive continues to import its records.

I replayed the updated vectors in a frozen copy of 596efae0f3.
Only the flow and resource tests changed. For those two files I ran
the following with compiler 3214567e49a7c269f30b969994aa3e2fde1541a2.

```sh
export CP_TYPES="$(cd .. && pwd)/types.lsrk"
kmutate "$file" --root . --max 12 --jobs 3 --seed 73 --timeout 180 \
  --out "$output" --run './check.sh sweep'
```

Both unchanged controls passed. All 12 flow and 12 query mutations
were refused with zero timeouts. [The raw results](oracle/verified-sweep.tsv)
include the edited lines. For branch, choices, clipboard, dispatch,
domains, orders, scan and tables the unchanged tests retain their
[seed-37 sample](oracle/audit-sweep.tsv) at compiler
91ed8193ec878057442a32463ff2c33e4a7b57be. These samples and exact
rechecks overlap.

The linked generated comparison checks ordering and numeric IDs at
power-of-two transitions. On the 4f0036e740 run it also produced the
following raw observations for descending inputs. K times exclude
the adapter projection and Rust uses test-profile dependencies.

| Names | Rust ns | K ns |
|---:|---:|---:|
| 500 | 114417 | 40250 |
| 1500 | 312583 | 115125 |
| 3000 | 587416 | 234209 |
| 6000 | 997667 | 472042 |

The probe requires each adapter entry to produce the Rust result
and reach its own K operation. Six low bits record the exported
functions and higher bits identify dispatch operations. A direct
stock substitution keeps the result identical but leaves the trace
empty. The probe covers a representative input per entry. A fallback
conditioned on some different input could escape this sample. The
direct Rust/K replay and generated comparisons remain independent
of adapter instrumentation.

### Clean rerun on Update 7

The Update 7 release notes identify 3214567e as the installed
compiler. The group invokes laser test with one file per command.
The text reporter only prints the three-arm count for a completed
entry. A positive replay requires exit zero, a nonempty summary and
all tests passing. A negative replay requires a nonzero exit and a
summary with a lower pass count. No call in the run timed out.

The full check from 4f0036e740 reproduced the committed vector
digest cdf1e8b29499db9f656fa1104913eebc77dc26e07925bfc36a17f6673d66fe44.
The main wasm32 build approved 1,942 sites and retained 1,096.
The extended build approved 2,002 and retained 1,096. The 495
main tests and the 499 expanded tests all passed across targets.
The three new edits reduced the expanded control to 494, 497
and 498 passes for A11, A1 and A12 respectively. See the
[follow-up response](AUDIT-RESPONSE.md) for each distinguishing input.

Stock Rust and the K overlay on macOS had identical outcomes by
test name. Both commands exited 101, each with 492 passes, 17 ignored
and just the fixture census failure. Both generated the same 16,499
bytes. The full check exited 1 and preserved this diagnostic.

```
Rung 2 exit 0
RuntimeError: [('integration', 'Integration did not pass. See rung 3.')]
```

The [release scan](baseline-verified.txt) retained the prior workload
and alternating order. All seven pairs matched checksums. The medians
were 5,816,833 ns in Rust and 12,981,292 ns in K. The median of
individual K/Rust ratios was 1.414. Scheduling varied substantially
on this shared host during the build. K used a 12,304-byte result
buffer. Peak RSS for the combined process was 2,048,000 bytes.

The lead's unedited `./check.sh joined` ran in a separate scratch
archive of the core-plan and base directories from 4f0036e740. All
27 checks passed, including the library, both native owners and
the full link. The eleven-group library approved 9,157 sites and
retained 6,692. [The joint build record](join-probe-synced.json)
is separate from the two assigned files' coverage and the stock
census result.
