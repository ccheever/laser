# Scenario port study

## History

The oracle links the stock release rlib. The names and negative run alias
come from wasm_drive.rs, with prefixes, non-ASCII, NUL and seeded edits added.
The first 41 records passed two batches on all three arms and Wasm. Changing
loaded to load failed. Names are compared as complete validated byte slices.
No claim about Sim follows from parsing its history tag.

The history-600k workload alternates ten optimized pairs after warmup.
[Raw samples](oracle/bench.txt) include elapsed nanoseconds and combined
process peak RSS. Neither parser allocates per call. The Rust caller already
has a valid str and K validates the byte loan on entry. The K ABI call and
validation are included. The first run (commit f139b4b6) cost 8.78–10.82 ms in K and
0.61–0.94 ms in Rust, peak RSS 2,129,920 bytes for the pair. The gap is
large and there is no shipping recommendation or integrated speed claim.

## Dependencies

Snapshots under vendor mirror game/{core,data,input,render-core,replay}.
The initial base 001 through 003 snapshots were superseded by 004 in the
final join. Only files listed in modules enter the join.
Reusing gd_utf8 and base_compare avoids local Unicode and ordering helpers.
The 005 snapshot changes text tables outside the called subset. This
join uses no case conversion or Unicode character properties. The other
four selected base files are identical in 004 and 005. No scenario
operation delegates transcendental math to the platform C library.
The merged core snapshot has partial scheduling and presentation support.
It still lacks a complete registered simulator and renderer. Render core
has the frozen schema and scheduling math. Replay has admission, growth
and progress operations. Its own coverage leaves the live queue,
publication, simulation and playback in Rust.
No competing definition of any dependency record is maintained here.

## Reports

In a scratch workspace the test call observer invokes the unchanged rlib,
then serializes public fields separately from Display. 93 reports yielded
identical bytes, verdicts and counts, including preflight details, UTF-8
punctuation and the failed line appearing first. None of this proves the
simulation that produced those fields. The observer changes call sites
only when harvesting. Integration uses the untouched tests.

## Drive continuation and CLI

The resumable K owner validates pin ordering before enqueue ordering,
then requests a load, an input, one step, or a pin. The first pin only
admits its recorded input prefix. Compare 30 stock drives including the
two interface prefixes, history load and restart counts, invalid cursors
and skipped input. Eight CLI cases exercise the run alias, canonical words,
write and usage errors. The combined overlay passed 68 scenario and 19
playtest checks including input_click_owner_and_drive_parity. Generated
bindings live in a separate rlib so forbid(unsafe_code) remains intact.
The K continuation issues requests to a Rust Sim. The load callback, actual ticks, raw allocations and individual core
event codec are external effects. K selects histories, reads counts and
pin words, requests each typed event, verifies the returned offset and
rejects a trailing suffix. The 58 decoder refusals include all proper
prefixes of a 54-byte drive, three corrupt counts and a trailing byte.
Twelve real CLI invocations compare files, stdout, stderr and exit code
to a stock executable. They include a missing file, failed write, short
drive and bad argument lists.

## Visibility and feedback

The renderer fixture from why.rs is an extra harvesting test. It routes
real entity and instance owners into the public Rust function, then varies
layer, depth, equality, cover and clip. The K record selector needs no
allocation. It returns borrowed indices into the report, which the adapter
projects into enum fields. No Rust classification, geometry, equality
or sorting remains in that operation. The 98 percent boundary first failed
both native arms (7/9 batches passed, pilot=Ok(1) arm1=0 arm2=0 for both why
batches). Explicit f32 thresholds fixed promotion in C. See lane BLOCKERS.md.
The 80 classifications pass in all arms, including Wasm and integration.
The fixed join remains necessary for ScRect fields of type f32 and Wasm.

Feedback uses an append-only row log with an explicit count. A scan
per event builds a four-bit set, and ordered filtering preserves duplicates
in policy requirements. Seven cases cover both Rust unit fixtures and
saturation. This trades the original lookup for quadratic work on long
histories. K selects the first equal cause slot or publishes a new one, and
scans a frame of policy keys and ordered channel vectors. Exact empty
requirements suppress the wildcard. The caller supplies comparisons of
opaque Cause values, physical storage and typed materialization. Neither component was timed in isolation.

## Schedule minimization and sweeps

The K shrinker owns stable ordering (base 004 order), deletion granularity,
budget checks, candidate admission, earliest failure and hash retention.
It explicitly requests a fresh fork, input or step plus predicate. K requests child release before a new fork,
publication or an input refusal. It requests a hash only on a hit. Nine schedules compare every predicate tick,
hit count, returned hash, credit and surviving input order to Rust. Zero
credit still permits the first evaluation. Hitting the limit between
whole passes is distinct from exhaustion inside a pass. This is one game,
not an independent test of checkpoint isolation or allocation refusal.

The original jump fixtures yield 29 traces and four sorted sequences.
An original candidate index is the secondary order even when results
arrive worker first. K schedules candidate indices, edits,
page-counter baselines and release on each strided worker. The adapter
provides scoped threads, snapshots, raw samples and callbacks. No integrated timing claim.
The current K snapshot does not supply those calls.

## Scenario execution

The step word encodes press/release order, held duration, pointer,
axis and message submission, and checkpoint requests. The portable
planner consumes it with wrapping ticks and records each pin's input
prefix. The live runner consumes it with per-effect errors. Wait and
rollback use separate progress machines. For rollback, attempt the
speculative prefix, always request restoration, then compare both hashes
on every confirmed tick before draining output. Compare the delivered
sequence and require a second drain to be empty before publication.
The replay controller checks single consumption, divergence and the
unequal journal tail tick. The host still performs save/load, operates
the engines, returns equality for typed outbound values, retains saves
and supplies external error descriptions. K composes the scenario
diagnostics, including replay and rollback divergence.

The Rust oracle exercises 48 step plans including u64 wrap. It also
compares bad schedules, wait deadlines, counted versus uncounted
budgets, absent and invalid views, safe areas, rounded pixel sizes and
the union of multiple placements. The 40 geometry cases use the actual
Marks, TwoMarks and RoundedMarks producers from acceptance.rs. Their
rectangles are fixture inputs, independent of the observed verdict.
The point scale and inset conversions deliberately round intermediate
f32 values. A one-based union loop failed Lean's cutpoint check. The
zero-based remainder loop verifies with no change to the rectangles.

For bindings, use the public validated Bindings::each projection.
The K selector discards axes and other players. Sorting and deduplication
operate on validated length-prefixed names. The comparison is quadratic
and the scratch output is bounded by the number of names. Names remain
owned by the Rust start. This avoids parsing another copy of the input
crate's canonical text grammar.

## Wasm and example

The standalone suite uses the actual wasm32 target. Cross-link tests
also compile the generated C with freestanding clang and llvm-ar because
the Wasm builder cannot emit a linkable object. Two runs share the upstream JS assertions under Node. The check returns
additional pin and refusal fields for comparison. The first uses the unchanged Rust
example. The second uses K for initialization, counter increments,
fixture encoding, length and every byte lookup. Each run checks 1,000 pairs, a refused 0xffffffff-byte allocation,
and recovery. Both measured 1,245,184 bytes after the first and last pair.
K controls reservation results, history, input admission, retries and
retirement. The Rust macro exposes addresses and drops the backing box. sc_example uses the contiguous sc_encode fixture path. Production
Drive::encode requests packets from sc_emit.
The local fixed-layout three-word writer was removed. The generic
core Data codec for an individual event still runs in Rust. The counter oracle reads
both the original exported bytes and the actual Count resource before
and after a tick. The bindings, recipe and compiler output stay in scratch.

## Integration scope

The observer and adapter each get a separate private workspace. Neither
edits the reference. The adapter byte-compares every Rust integration test
and example with the original and checks the embedded test modules before
building. A separate wrapper around the unedited generated bindings records
the first K return in each test thread and every distinct binding per
suite. The native scenario suite reached 92 distinct bindings and playtest
reached four. CLI and Wasm calls have separate evidence. All 59 integration cases and eight
unit cases reached K. The other scenario check is the compile-fail example.
Two of 19 passing playtest cases called K directly, the abandoned-input-log
case and input_click_owner_and_drive_parity. A hit can be a constructor,
a check or a report operation. It establishes replay, not full control of
that test's path. Keep source rows at rung 2 where the overlay leaves
substantial work to Rust. Whole-crate rung 3 remains open.

The minimum local substitutes are operation numbers and flat continuation
state for unavailable engine calls, byte frames for opaque owners and event
values, and a canonical loan of encoded input events. No simulated world, copied
implementation of Game, or competing shared schema is claimed. Base 004 supplies UTF-8 validation, lexical comparison, stable
permutations, decimal formatting and the little-endian write cursor. Rust supplies the scoped game callbacks, object storage,
collections and all engine work named in coverage.csv. The compiler's
integer-only record import cannot share ScRect, float arguments or a
Wasm module graph. The fixed order in modules remains the build contract.

## Refresh and boundaries

After the local integration merge at d45a2a5d3, the copied core modules
include delivery, events, motion, pages, pose, schema and world work.
The public scenario operations still need a real Sim, renderer and game
callbacks. For example, gr_recorder_observe checks legality but does not
publish the recorder queue. Calling that check on invented successful
engine results would give false evidence. The same limitation applies to
the frozen view schema and schedule projection math. Keep the actual
engine as a visible effect. All copied files are byte-identical.

45 wire cases check section sizes, arbitrary argument bytes, nonzero
identity, zero or multiple inputs, wrapped enqueue times and ordered pins.
The contiguous fixture writer measures before publishing. The adapter serializes each core
InputEvent using its Data implementation. K assembles the enclosing
Drive and strips transport lengths. The 55 caption cases include every
step and expectation and use an unopened scenario to avoid running a
u64::MAX-duration step. Five f32 pairs include a subnormal, signed zero,
NaN and infinity. The stock Rust constructor is the oracle for the 12
journal cases. K compares the complete name and both entity words. The
caller hands K the rows of the right kind, uses its count and retains
the backing objects. K produces the listing, target and contextual
text, and target triples from platform facts. K renders Entity fields. External difference descriptions and Debug of
typed delivery lists come from the corresponding host objects.

The 173 manual mutation checks compile each selected group with its transitive K
definitions, first unedited and then with exactly one text substitution.
The control has to pass. Compiler or linker failure cannot kill a mutant.
The log must show a failed test in the named family. Normal parity and
Wasm use the whole join. Refusals include malformed frame lengths, invalid
UTF-8, a short output loan, retry, a paused drive on a pin boundary,
lost speculative cleanup and a second journal delivery. The evidence
does not establish coverage for every combination of opaque game errors
or host allocation failures.

## Development failures

* The installed Apple ar reported `illegal option -- D`. Apple SDK stubs
  also produced `error: unknown target arm64e.x1-macos` with ld64.lld.
  Compile the generated C with contraction off, use ar rcs and let the
  platform clang select its native linker. The wrapper preserves all
  sanitizer flags.
* A first overlay hit Rust E0046 when matching a trait implementation
  instead of a method. A missing rlib search path gave E0463 and an
  incomplete sweep fixture import gave E0425 for World. Corrected the
  signature match, dependency search path and fixture imports.
* K reported LSR0108 for positional string arguments and LSR0002 for a
  parameter named out. Use labels and result. The precise f32 discrepancy,
  cutpoint diagnostics and ABI probes are in the lane blocker log.
* The JS build hook uses Node because the available Bun is 1.4.2 against
  a 1.4.5 pin. The unchanged JS seed loop detected the omitted release
  (1,245,184 to 1,572,864 bytes) and an unchecked allocation (unreachable).
* git diff --check flags a new blank line at EOF in the vendored
  core/delivery/reader.lsrk and core/pose/math.lsrk. The dependency copies
  are required to remain unchanged. No authored file has that warning.


## Earlier steering pass on Update 2

The local integration branch was current at d45a2a5d3. Compiler Update 2
arrived during the pass. That run used 378c10b8 and Rust 1.100.1.
SILENT-FINDINGS lists zero real, zero test-void, zero unchecked
and two false alarms for this crate. The stale comparison in the unused
vendor/data/about.lsrk was replaced by the upstream copy. It never
entered the modules list. All 173 vendor files then matched the merged tree. The compiler
now checks unknown calls and supports nonliteral needles, signed i64 slice
loans and the system ar. The local audit retains its narrower source
conventions for this join. The fixed-width record import restriction and
the native f32 literal issue applied then. Update 3 fixes the literal issue.

The source audit checks
the joined declarations, resolves call names against declarations and the
reviewed builtin set, rejects eq_at and signed 64-bit slice loans and
bounds the aggregate fixed arrays in each frame. The Wasm link specifies
a 1 MiB stack. The source and full test join have separate audit records.
Explicit typed locals now precede the depth, opacity and inset operations.
The adjacent float cases exercise promotion differences on native code.

ScLine carries a tag and a payload index. K publishes rows in authored
order and validates the payload store at each read. A ScTarget borrows
a byte window by offset and length. The K start machine opens games,
saves, capsules and saved content through explicit requests. The view
machine installs safe insets before anchors. Scenarios use the actual
game registration and real typed engine resources in the private overlay.
No vector answer is an implementation input to those tests.

K now selects preflight error codes, the ordering of post-tick confirmation,
reference comparison, recorder observation and sample publication. The
transfer protocol checks view identities before transfer and retains the
first reference across later loads. A failure during speculative work
requests restoration before publishing a failure. The adapter retains
the game instance, renderer, view loans and delivery cursors. The public
report and start collections and caller-defined condition payloads remain
Rust-owned. See the file-level totals and outstanding operations in REPORT.md.

The first buffer implementation lost the allocation error when a new
scratch buffer was passed to run. The unchanged JS check failed with
`a length the instance cannot hold is refused with its reason` and a
NUL-filled result. A new response code retains the earlier reason. A
readback test gave `error: wasm32 Lean certify gate failed (1767/2837 sites Lean-certified)`.
Moving the pin comparison into a helper and iterating by event bytes
removed the three cutpoint failures without dropping any comparisons.
The first transfer overlay emitted an extra closing delimiter, fixed in
the generator. An exclusive write after a shared test view gave LSR1003.
A helper now consumes the view and returns before the next write.

## Ownership after the compiler update

A scenario now retains two tables of numeric rows and byte spans. It
stores no Rust Line values. The K code validates variant widths, copies
names and payloads and selects the table and insertion index. The host
keeps only function pointers for user-defined predicates and projects
typed lines from the stores. The public constructor layer still creates
standalone Rust values before insertion. The returned read-only condition
result is copied on completion. A short buffer requests growth without
a second observation.

The freeze protocol selects the argument, capsule or content effect.
It owns the tag, clock, identity and source index. An ordered end-offset
directory separates content even when consecutive entries are empty.
The view constructor copies raw float bits. Public Start fields and the
derived Data schema still need Rust. The report writer similarly reads
current public collections and asks K to publish a detached display store.
All 93 Rust report frames are reconstructed and compared before rendering.

The runner requests confirmation mode, initial recording, delivery,
registration, journal rows, views and rendering in sequence. The execution
loop publishes a row before advancing and retains the first stop position.
The tick operation still borrows a live Sim and Renderer. Their controlling
implementations remain untouched upstream. See the affected line ranges
and the rejected direct forms in the lane’s BLOCKERS.md.

The first kmutate pass exposed missing checks for invalid states, exact
capacities, inclusive clipping edges, worker page counter decreases and
the rounding midpoint above 2^53. Each pass runs in isolated copies of
the source. The selector follows lexical dependencies back from every
test that can call the selected file, retaining the required declarations.
Each run rebuilds the framed cases from the committed vector bytes.
The independent source audit also checks names, float literals and local
array sizes on the full control join. The additional private checks under
oracle/seeds run in the sweep. Seed counts include invalid programs
refused during compilation. Only the separate manual mutation suite
requires a named failing test for every change.

During this pass the first replay driver used positional arguments where
K required labels (LSR0108) and an output variable named out (LSR0002).
A generated Python import also ran into the next statement and caused a
SyntaxError. Separating those statements, naming the arguments and using
packed for the local resolved these failures. The earlier failed Wasm
checks and the corrected behavior are recorded above.

## Prior clean checkout and runtime audit on Update 2

The previous driver assumed a particular shell startup file, workspace
and Cargo layout. The build now gets both tools and writable roots from
the environment. The default command obtains the compiler commit from
K_PIN or LASER_PIN and records the compiler hash and actual rustc version.
Cargo reports dependency files through compiler-artifact messages. A
cold run initially failed with `JSONDecodeError: Expecting value: line 1
column 1 (char 0)`. Cargo's progress stream and JSON shared the captured
output. Reading only JSON records before selecting artifacts fixed the
cold run. No profile directory convention is required.

The separate native control instruments the C emitted by the compiler
for the entire checked test join. Each scenario function sets one flag
on entry. All 133 bodies, including 23 private helpers, ran. The control
calls every exported test and checks its result. The unmodified generated
library still supplies the regular parity and integrated runs. The CLI
records every return from K in a separate file so its output, diagnostics,
status and drive file can be compared directly to the reference.

The 26 additional Rust records retain the prior 687. Seven more input
and pin combinations per history exercise simultaneous violations and
the order of refusals. Five new traces include infinities, different
NaN payloads and signed zero. Floating results compare by NaN class and
otherwise compare bit for bit. The sort key still uses the original raw
bits to implement total ordering.

The rollback capacity preflight checks host width before byte layout.
Its debug fault invokes that same check and translates a rejected
count back into a panic. The ordinary path returns the diagnostic.
Trace capture used to check the host layout, then a K index limit, then
completion and the next tick. The new streaming path removes that index limit. K accepts a full-width worker request
before clamping it to the candidate count. A shrink clock overflow
releases the fork before the adapter raises the panic. Boundary tests
use small loans and explicit limits to avoid exhausting the host.
The harness and adapters use checked conversions for narrow lengths.

The first clean sweep caught six additional holes. The shrinker
accepted a short result loan under a changed guard and rejected a
legitimate last step at u64::MAX under a changed comparison. In the
sweep worker tests, two changes to the ranking length check plus
changes to text validation and the unknown error tag survived. The
first report rejected the unexpected rows. New controls exercise the
valid final tick, one tick beyond, a short best-index loan, mismatched
ranking lengths, invalid UTF-8 in each argument and code 10. A prior
worker equality mutation was no longer selected, so its stale
explanation was removed. The test selector changed for drive, report,
why, shrink, sweep and run/types. Those six files were reseeded. The
other eleven selected programs were byte-identical.

The first archive's `./check.sh sweep` exited 1 at the survivor check.
The first set lists unexpected survivors and the second lists stale
explanations.

```text
AssertionError: ({('sweep.lsrk', '64', 'or', 'and'), ('shrink.lsrk', '7', 'or', 'and'), ('sweep.lsrk', '57', 'false', 'true'), ('shrink.lsrk', '33', '>', '>='), ('sweep.lsrk', '66', 'code==9', 'true'), ('sweep.lsrk', '57', 'or', 'and')}, {('sweep.lsrk', '50', '>', '>=')})
```

After running `oracle/sweep.py` on the six affected files in the new
archive, `oracle/seed_report.py` checked all 17 result tables against
the source and the explanation file. It printed
`627 seeded, 614 refused, 13 explained` and exited 0.

The repeat sweep refused 461 of 467 changes in the 13 K files behind
complete rows. Across all 17 files it refused 614 of 627.
The 13 equivalent survivors are explained in mutation-survivors.tsv.
There were no timeouts. The 104-test control includes seven extra
private tests in oracle/seeds. It passed optimized native, ASan/UBSan,
Pilot and standalone Wasm. See mutation-evidence.json for the per-file
counts and source, vector and compiler hashes.

## Independent audit and compiler Update 3

The previous Linux audit reproduced the fixed vectors and integrated tests,
then found three accepted mutations, observation work in Rust, missing
generated inputs and bypass controls, and narrower adapter limits. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the findings and the failing
regressions. I merged aa1a78cb3 and compared all 255 vendored files byte
for byte. The partial core history and frame operations do not supply a
complete live game. The compiler now handles the literal and loop issues
listed in Update 3. The explicit f32 temporaries remain valid.

### Width and representation

The decoder can skip a maximum-length argument field without lending the
whole stream. The state carries absolute positions and the K decoder asks
for the next header. The reader for a nested InputEvent sees the original
byte slice, so its own errors use the original stream offset. The
contiguous entry point delegates to the same state machine. The K writer
checks counts at each section, requests the event bytes from core and
writes the envelope in order. The pin tick and input cursor are separate
columns for the integrated drive. The wire format still uses little-endian
u32 counts. The boundary fixtures model wide offsets directly, without
allocating a multi-gigabyte Vec.

The worker schedule now uses the host's full index width. Trace capture
folds each sample as it arrives and still checks Rust's allocation layout
before the first sample. For ranking, K requests a pair of raw error bits
and original indices. It chooses which index to copy, advances the runs
and swaps banks. The adapter moves each owned outcome once after the final
permutation. No Rust comparator or sort participates. This costs two index
buffers. A candidate beyond 2^32 remains distinct in an equal-error tie.

### Negative controls

The first signed-zero regression gave `FAIL test_sc_audit_zero` (2/3
passed). The 32-bit plan reproduced `FAIL test_sc_limits_large_cursor`.
Both pass after correcting the target tie rule and widening the cursor.
The original negative test selection recorded `test
seeded_unchecked_rollback_capacity_is_refused ... ok` even with sc_action
skipped. That test intentionally accepts a panic. The selector now uses
a caller that must complete normally for each binding, retaining the
panic test in the normal suite. The Wasm no-op control tests for changed
pins even if repeated execution gives stable memory.

The inventory uses wc -l and totals 6,390 lines across 25 files. The new
compiler approves 1,361 sites and retains 545 runtime checks on each target.
There are 713 reference vectors in 46 batches and 60 private tests.
The unmodified scenario suite has eight unit cases, 59 integration cases
and a compile-fail doctest. The integrated copy byte-compares test files
and checks embedded test modules before compiling. Only the harvesting
workspace adds observation points. Runtime counts, pin strings, parser
counts, refusal details and bypass drivers are in the evidence files.

### Secondary checks on Update 3

A local probe passed an anonymous read-only zero mapping to both stock
data::decode and the compiled adapter. A 36-byte empty Drive succeeded.
At lengths 37, 4,294,967,295, 4,294,967,296 and 4,294,967,297 both returned
`offset 36 does not hold the end of the value`. The probe read the header
and checked remaining length, using 2,228,224 bytes peak RSS. This
exercised the actual dispatch across the slice boundary. It did not
materialize a 4 GiB argument vector. The committed window tests cover
large absolute positions independently.

I repeated the original 98 percent f32 reproducer against Update 3.
It passed 1/1 on all three arms. The old failure remains in the lane's
blocker history. The repository check passed 22/22 budget tests, issue
format and 1,673 references in 271 LLP documents with no unchecked refs.

The initial sweep exposed missing checks on merge run changes, empty
workers, rectangle selection and flags, bad source tags, window sizes
and invalid drive tags. After the writer changed, the fresh sweep
reported `drive.lsrk: 40 seeded, 33 refused, 0 timed out, 7 SURVIVED`.
Three added tests check mismatched columns, invalid phases, exact and
short windows, positions beyond the source and a short writer buffer.
The repeated drive run gave `40 seeded, 40 refused, 0 timed out, 0 SURVIVED`.
I compared the selected K test sources before and after the new cases.
Only the drive join changed.

The two less-than comparisons on sweep.lsrk line 156 have different
effects. In separate Wasm builds the original and the change from
`left < n` to `left <= n` passed all 11 selected tests. Extending the
left run by one instead gave `Error: laser_test_sc_extra_merge`.
The first comparison is redundant at equality. The final shortened
run has no right input and the pass already ended on its last write.

The sweep of the pre-fix snapshot exited 1 at the survivor gate. Its
assertion listed drive.lsrk lines 31, 48, 177, 185, 233, 266 and 296
and sweep.lsrk line 156, with no missing previous explanations.
The final check used the rerun for drive and the 16 unchanged test joins.
I compared production file bytes, checked that the ordered drive mutation
list was identical, and ran oracle/seed_report.py against all 17 tables.
It exited 0 with `627 seeded, 612 refused, 15 explained` and zero timeouts.
The combined control passed 118/118 on optimized native, ASan/UBSan,
Pilot and standalone Wasm. The stored sweep command reproduces all tables
from scratch.

For the new [history benchmark](oracle/bench.txt), all ten paired
checksums agreed. K took 8.752–11.127 ms and Rust 0.611–1.126 ms.
Combined peak RSS was 2,146,304 bytes. The host was shared. K includes
UTF-8 validation and the ABI call in this measurement.
