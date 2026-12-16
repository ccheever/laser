# exact-num port study

[observed] The first slice accepted the same grammar as Rust on 10,000
seeded strings. One K test passed all three arms. Removing uppercase E
failed all three. One Lean site approved, none residual. The one-pass
grammar borrows bytes and allocates nothing. It assumes no valid CSS
number contains a non-ASCII byte. Measure parsing and printing together
once the interface is complete.

[observed] Original workspace command `cargo test --release -p exact-num
--offline --locked` failed before compilation.

```
error: failed to get `ibex-bc` as a dependency of package `exact-js-ibex v0.1.0`
unable to update https://github.com/expo/ibex3?branch=main#d0d501f0
can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)
```

The isolated workspace in oracle/stock.sh keeps the package manifest,
links the original sources and copies the workspace settings. All 17
tests passed. No fetch needed. Initial driver builds hit
`ar: illegal option -- D`, `requires panic strategy abort`, then
`Unknown attribute kind (105)` reading LLVM 23 bitcode in Apple's
LLVM 21. Compile emitted C with contraction disabled, archive via
llvm-ar and match the Rust release profile including ThinLTO.

[observed] Parser checkpoint. The reader from examples/decimal needed
only local names and a private entry. The pin puts parsing in lib.rs.
720,318 strings matched both widths on native64 and Wasm32, including
all original seeds and loop counts. The 11 direct tests passed three
arms and the first ten mutations failed. 20,000 additional CSS tuples
and 20,000 basis-point inputs matched natively. Lean approved 124/216
sites in the library. The slow reader's two fixed limb arrays avoid
allocation. Output cursors count required bytes even after refusal.
Partial bytes past the old cursor have no meaning on failure. Initial
mutation script quoting produced a Python SyntaxError on line 13.
Correcting the quotes allowed all ten checks to run.

[observed] Date conversion and names match optimized Rust over 801,005
days and all 19 strings. Negative remainders need an explicit correction.
The upper 719,468 day values use release wrapping for the epoch shift.
Checked debug Rust would panic there. No date allocation.

[observed] The five number layouts passed 876,692 records, including
the original random bits and everyday loops plus 49 longer fixed cases.
80 derived and custom debug strings matched on native. The test build
also passed 17 direct tests. Dragon uses the reader's limb operations
for every shortest output. The Rust integer and u128 shortcuts are
absent. Fixed output cancels powers of two before scaling and appends
any exact zero suffix directly. An oversize request still reports its
full u64 length. These representation choices avoid a growing vector
but put more work on the stack. No proof of optimality or rounding.

[observed] JavaScript shares the Dragon stopping decision. The pin
tries adjacent strings and reparses them to detect an even tie.
At the decision in K both interval tests and the exact doubled
remainder are still available. Selecting even at a two-sided midpoint
from digit 16 reproduces all 17 original examples and 20,000 seeded
random bit patterns and quarter integers, fresh and appended, on both
targets. The direct tests passed all three arms.

[observed] All built-in piece implementations share an explicit tag
and payload boundary. The pinned integer and float loops added 220,609
cases to the replay. Template examples include a second append after
borrowing, Unicode and brace escapes. The extra 30,000 native writes
cover fresh and appended output with short, exact and spare capacity.
All 65,536 two-byte strings went through both string and template
validation. The initial local UTF-8 decoder has since been replaced
by base snapshot 002. No missing workspace or external dependencies.

## Measurement plan

The integrated workload parses twelve numbers as f64 and appends the
JavaScript representation to reusable 64-byte storage. Alternate the
order in four paired samples and compare checksums. Count allocations
and incremental peak live heap in a separate instrumented pass over one
list. This one run checks the workload and makes no parity claim.

## Evidence before independent audit

[observed] The first full run harvested the pin before building K. It records
1,837,619 ordered binary vectors (95,621,568 bytes) and 84 generated
literal vectors. The latter include the two inline js.rs tests, the
actual template macro arguments and prefixes, CSS percentages,
diagnostics, name tables and calendar boundaries. See
[the Rust recorder](oracle/harvest.rs) and [instrumentation](oracle/fixtures.py).
The Rust test module copies used in harvesting retain the original
assertions and seed counts. The integration run uses the original files.

[observed] The binary vectors passed 5,973 generated tests in 108
shards under optimized native, forced ASan/UBSan and Pilot. The
literal vectors and 24 prior K tests passed together. The original
test translations predate the revised rules and remain as regression
tests, including refusal, prefix preservation, retry and reborrow.
Each generated test uses a bounded group because the pinned CLI gives
each test five million Pilot fuel units. Grouping by cumulative bytes
and count keeps the injected literals and compilation units small.
Repeated runs can reuse verified shard receipts with the same source,
vector bytes and compiler digest. The final run used these receipts
after all 108 fresh shards passed.

[observed] Library verification on both targets approves 321 of 501
Lean sites. The 180 residual checks include overflow and bounds on
limbs and output cursors. Verify's separate first-pass repair queue
shows 188 unresolved obligations and zero counterexamples. Lean
certification succeeds. It does not establish correct decimal rounding,
termination, ABI layout or native instruction safety. Release Wasm
occupies 37,699 bytes with the CLI's default exports.

[observed] The adapter links the generated K library, builds calendar
constants by calling K and replaces the crate's Rust code in scratch.
The first exact-color link attempt reported
`error[E0463]: can't find crate for num_k which exact_num depends on`.
Adding the generated rlib directory to the dependency search path
resolved it. 17 unmodified crate tests and 22 exact-color tests passed.
Coverage excludes handwritten adapters and harness code. This first adapter
eagerly rendered custom pieces and missed effects on the destination.
The audit follow-up below supersedes that adapter and its coverage.

[observed] The first joined module had 1,008 lines. Shared records live in
records.lsrk. The local UTF-8 helpers replace Rust's guaranteed string
validity at the ABI. The merged base directory at ede7efbc had no
numbered snapshot.
No other Exact3 crate is needed by num. The independent review rung
belongs to the coordinator.

[observed] The first repository check ran npm's default version
notifier. Its log shows `http fetch GET 200 https://registry.npmjs.org/npm`.
This automatic metadata request violated the offline lane restriction.
No package was installed. The reproduction command explicitly disables
the notifier and runs offline.

## Single benchmark run before audit

[observed] On macOS arm64, `./check.sh bench` produced these raw
samples. Each row covers 512 repetitions of the 12 inputs in
[bench.rs](oracle/bench.rs). Rust used the release package with
ThinLTO. K used the generated native ABI and clang -O3 with contraction
off. Both sides reused the output buffer and hashed every output byte.

```text
parse_f64_then_push_js,values,rust_ns,k_ns,checksum
0,6144,38459334,4489250,2c61e0a30af29f41
1,6144,37229916,4506875,2c61e0a30af29f41
2,6144,36850125,5280667,2c61e0a30af29f41
3,6144,38850042,5216750,2c61e0a30af29f41
use_k=false values=12 allocations=537 peak_bytes=6280
use_k=true values=12 allocations=0 peak_bytes=0
```

[observed] K was faster on this list. The workload includes unusual
values that exercise Rust's reparse and long fixed digit paths.
The allocator pass counts requests to Rust's System wrapper, including
replacement before release. It excludes the reusable output buffers.
K uses fixed arrays and no heap calls. Clang reports individual static
frames of 2,128 bytes for num_shortest, 496 for num_high, 640 for
num_exact and 608 for num_decimal_slow. This is neither a peak stack
measurement nor a process memory comparison. The shared machine,
small fixed mix, boundary costs and different algorithms limit the
comparison. This run only establishes a baseline. Keep shipping Rust.

[observed] The pre-audit check rejected 36 source mutations. Both normal
and forced builds matched the binary stream on native64 and Wasm32.
The standalone Wasm library matched 20,000 Node strings. The initial coverage overclaimed the open trait and the
three Rust test files.

## Audit follow-up

[observed] Seven external callers exercised the open Piece interface.
The pinned package passed all seven. The old adapter reported
`test result: FAILED. 1 passed; 6 failed`. The only successful case
was a pure append. Clearing the destination hit a status assertion,
and unwinding left only the old prefix. A first experiment that
shared a Cargo target between packages with the same name gave a
misleading all-pass. Rebuilding in a separate target reproduced the
failures. The scripts isolate stock, integrated and mutated packages.

[observed] The shared K scan yields at holes. The adapter now dispatches
against the real String at that point. All seven cases pass, including
a panic after an escaped brace and a prior piece. K owns the built-in
renderers, the template grammar and validated segment progress. Rust
still owns dynamic dispatch and user-defined effects. Four source
rows are complete, one partial, and three test files replayed.
The 2,175-line inventory counts each trailing empty split field.
The eight files have 2,167 newline bytes.

[observed] The joined library has 1,045 lines. Snapshot 002 text.lsrk
is vendored intact. The join selects base_scalar and base_validate
without the case mapping tables. Both Lean targets approve 328/514
sites with 186 residual. The release library Wasm is 38,696 bytes.
The first standalone script attempted native ABI emission for wasm32
and reported `wasm32 builds produce a Wasm module, not native artifacts`.
The separate output flags now build both with RUST_TREE unset.

[observed] The first padding regression used a destination one byte
short. That missed the changed width constant because both writes
still traversed the UTF-8 encoder and counted actual bytes. The
mutation driver stopped with `AssertionError: ('pad-width', ... returncode=0 ...)`.
A one-byte destination forces a size-only decision and rejects the
mutant. The vectors retain all three capacities. The two decimal
window mutations need binary replay. Records 20164 and 20166 reject
them on Wasm. See [the audit response](AUDIT-RESPONSE.md) for the
checks and [the generated evidence](evidence.json) for counts.

[observed] The relocated run rejected all 55 seeds, including the 13
audit seeds. Both new external color tests passed on the original and
integrated packages. With the fast window widened, the dependent read
a component one binary64 step too low. With the last digit iteration
removed, it serialized 0.0 for the successor of 1. The other color
probe passed in each mutated run. The original 22 tests still count
separately. All 108 shards passed fresh. The relocated run regenerated
the same vectors and checked the matching receipts with NUM_RESUME=1.
Its evidence matched the checkout's regenerated evidence byte for byte.

## Second audit

[observed] The two accepted refusal mutations redistributed end and
remaining space, or reset a segment cursor to zero. Checking the sum
or status alone had missed them. Independent checks for each field
catch both. The CSS sign and percent probes now run directly against
the pin under the three-arm harness. The segment origin check needs
a multibyte scalar before the resumed cursor. The raw descriptor
entry points have rung 2 comparisons. The adapter uses the scanner
and built-in piece API at rung 3.

[observed] The ten kmutate controls passed. The default sample tried
292 changes at 763df512. It yielded 235 nonzero exits, 56 survivors
and one timeout. The tool counts compiler failures among nonzero
exits. Only explicit test failures count in the live gate. In the
padding timeout a mutated guard caused a loop over the entire
u32-width fill. A two-scalar sentinel catches that change immediately.
Eight changes preserve the result for the reasons in
[mutation-survivors.tsv](mutation-survivors.tsv).

[observed] The first attempt to reconstruct the picked faults failed
with `AssertionError: ['digits.lsrk', '134', '<', '<=', 'SURVIVED']`.
The source also contains a shift operator. Selecting the comparison by
its operands disambiguates it. The same approach separates the two
upper bounds on text line 112. The mode 4 test already rejected the
first. The maximum binary32 payload now rejects the second.
See [the response](AUDIT-RESPONSE.md#round-2) for the full breakdown.

[observed] The second-round export passed with NUM_RESUME=1 and
regenerated byte-identical evidence. The check reused the 108
matching shard receipts and ran the normal and forced binary
replays again. All 37 direct tests and 149 literal vectors passed
on the three arms. The live gate refused all 109 mutations, including
the 49 retested after the exploratory run.

## Compiler updates 6 and 7

[observed] The unchanged export at e8e8008207 passed the complete check
with compiler 3214567e. Both targets approved 326/514 sites, down from
328/514 with dc92ac9b. At decimal.lsrk lines 93 and 94 the checked
multiplications by 32 now precede the indexed limb reads. Both sites
remain checked. The lane's reduced limb_bits program reproduces the
residual. The base snapshot 007 refresh left the 32 selected lines
of scalar decoding and validation unchanged.

[observed] An exported operation taking a mutable byte slice and a
function parameter is rejected with LSR0105. The compiler requires a
private function and a concrete target. A downstream implementation of
Piece need not be known when this library is compiled. Specialization
cannot cover that open set.

K now writes a table of NumAction records in a single call. Rust lends
the row storage, retries a short table, and executes the requested
String pushes and trait calls. The plan holds no pointer to a caller
object. Rust no longer walks an argument iterator, counts holes, picks
the next argument or decides whether one is available. Literal ranges
also preserve separate pushes at escaped braces. Nine successive
one-byte pushes and a single nine-byte push can lead to different
capacities before a callback. The new external test compares the
observed capacity with that from the separate pushes, then clears
the actual String. Another hole with no argument follows.

[observed] Native64 and wasm32 approve 337/528 sites in the expanded
1,091-line library. The release Wasm library is 39,486 bytes. The table
has at most one row per two input bytes plus a final row. The largest
argument index is below the no-call sentinel. The two residual additions
in num_plan increment the row count and skip a two-byte token. Only a
matched pair can enter that branch. Both checks remain in the program.

The two changed files passed their kmutate controls. The record module
has no mutable expressions. Of 40 sampled changes in piece.lsrk, 37
were refused immediately. Three survived the initial sweep. The new
payload test distinguishes boolean value 2 and the largest legal
binary32 payload. A one-row table for a single hole catches the final
out-of-bounds tail write. All three now fail specific tests. The prior
sweep and its compiler pin remain separate from this sample.

A private copy of the generated bindings logs each completed native
call. The initial observer link failed with "could not parse bitcode
object file" on the reference rlib. Matching the differential driver's
thin LTO settings fixed it. All 116 probes then matched the stock output
and recorded the required K call. Linking those probes to the original
Rust implementation in place of the adapter yielded the same answers
and 116 missing calls. The harness requires exit code 3 in that control.

## Formatter audit of aa4e82d684

[observed] The seven audit inputs passed on the pin and failed on the
unmodified port. Six gave different strings. Debug of Fixed with
usize::MAX places failed while building a small string. Separating
the printed u64 count from the Display precision fixes that panic.
The pinned formatter exposes both Debug hex flags through the public
deprecated flags method. The Rust adapter copies this word. K chooses
the digits, sign, prefix, field width and padding, including indentation
after a newline fill in a pretty tuple.

[derived] Binary64 needs at most 309 digits to the left of the decimal
point and 1,074 places to its right. After 1,074 places every remaining
fractional digit is zero. This bounds the unsigned magnitude scratch
array at 1,400 bytes. K appends any excess zero run directly to the
destination after computing field padding. Widening a finite binary32
is exact and allows the same fixed-precision routine to serve both types.

[observed] The expanded library verifies at 358/561 sites on both
targets. The 203 residuals remain checked. Release Wasm is 42,740
bytes. The native comparison exercises 6,144 flag combinations per
build. All 57 extra harvested vectors are part of the three-arm run.
A test-only result perturbation caught the discarded K call that passed
the earlier symbol-only check. The new sweep manifest invalidated on
each independent edit to code, vectors, trial script, vendor, results
or compiler pin. Earlier exploratory counts were removed from evidence.
See AUDIT-RESPONSE.md for the individual findings and controls.

The first post-audit run stopped on an invalid mutation entry. Removing
the writer capacity guard made the maximum-width case take the full
five-minute sanitizer allowance. Running the existing one-byte case
first rejected this mutation without dropping any original vector.

The benchmark smoke test on the refreshed Cargo artifact lookup gave
the same checksum 2c61e0a30af29f41 for all four 6,144-value pairs.
Rust/K nanoseconds were 41552625/5156208, 40972209/5190792,
41331917/5816625 and 41615000/5589375. The separate 12-value allocation
sample recorded 537 calls and 6,280 peak bytes for Rust, zero calls
and zero heap bytes for K. This was a shared-machine smoke test.
