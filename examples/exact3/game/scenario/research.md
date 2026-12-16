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
The join uses the published base 006 files. The check prints all matching
snapshot versions and requires each file to match the newest version.
Only files listed in modules enter the join. Reusing gd_utf8 and
base_compare avoids local Unicode and ordering helpers. No scenario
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

Feedback used a scan across every event and response. The second audit
measured the quadratic cost for distinct causes. An AVL tree now directs
the comparisons on each response insert and event lookup. Its one-based
node IDs stay stable through rotations. A response bucket keeps insertion
order. For each event K builds the four-bit set from just that bucket.
Policy filtering preserves duplicates and exact empty requirements
suppress the wildcard. The policy frame is scanned per event. This can
still cost more than Rust's map lookup with many policy keys.

## Schedule minimization and sweeps

The K shrinker owns stable ordering (base 006 order), deletion granularity,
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
suite. The native scenario suite reached 93 distinct bindings and playtest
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
implementation of Game, or competing shared schema is claimed. Base 006 supplies UTF-8 validation, lexical comparison, stable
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

The 178 manual mutation checks compile each selected group with its transitive K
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

## Second audit, compiler Updates 4 and 5

I merged the local integration branch at 513a16a27, read both compiler
updates and compared all 315 copied files with their published sources.
The lane was absent from the stale-base TSV. The review identified two
older files anyway. I replaced the whole selected subset with 006. The
new check accepts text from 005 or 006 only when the bytes also match
the newest version. Replacing it with 004 in a scratch copy yielded
`AssertionError: ('edited or stale base', PosixPath('vendor/base/006/text.lsrk'))`.
Adding one private comment yielded `vendor/base/006/text.lsrk matches none`
and the same refusal. Restoring the snapshot passed.

### Feedback

The first stock-versus-overlay comparison failed. Public Debug exposed
the packed row tag 9223372036854775808 and the internal capacity fields.
The exact old and expected strings are in [the response](AUDIT-RESPONSE.md).
After the repair the integrated probe matched the public output and
caught a skipped call at each of 13 bindings. The host uses debug_struct,
debug_map and debug_list for nested Rust values and their formatting flags.
K supplies the public field names, ordered traversal, bucket assignments
and response order. The implementation keeps the derived Clone but no
longer derives Debug on the private representation.

A response insertion now asks the caller to compare an opaque key with
one borrowed cause at a time. The K tree stores left, right, parent and
height words. An inserted leaf can require a rotation or a double
rotation. Stable node numbers allow the backing vectors to stay in
place. In-order traversal shares one output buffer between the prefix
of published bucket IDs and a stack at the far end. The private tests
verify balance, height and parent links after every insertion. An early
Rust match pattern produced `error: unexpected > after inclusive range`
because the two dots touched the match arrow. A space disambiguates it.

The scale probe compiles the actual feedback module at Rust optimization
level O, with the same workload as stock. It counts calls to the Ord
implementation and asserts one report row with the expected key, tick,
name and channel for each event. Distinct keys were inserted in ascending
order. This would expose a degenerate unbalanced tree.

| Causes | Rust insert / report (ms) | K insert / report (ms) | Rust comparisons | K comparisons |
|---:|---:|---:|---:|---:|
| 16,000 | 1.95 / 3.07 | 10.90 / 4.93 | 827,380 | 415,248 |
| 64,000 | 12.70 / 7.86 | 29.37 / 8.85 | 3,880,834 | 1,916,946 |

These single measurements include the Rust host and backing allocations.
The K path was slower. With four times as many keys its comparison count
grew by about 4.62 times. The test gates on work and correctness. It does
not infer a speed ratio from one shared machine.

I checked the generated sc_insert and sc_feedback_debug bindings. Both
convert the number of words to u32 with try_from. Four header words and
four words per node bound the tree to 1,073,741,822 distinct response
keys. Three words per response bound a single bucket to 1,431,655,765
entries. Allocation could fail first. I did not allocate buffers at
these limits. The adapter unwraps an out-of-range length. These are
limits of the current representation relative to a 64-bit Rust Vec.

### Rollback and Data

The rollback mutant reproduced an integer overflow at 18446744073709551616.
With the new inputs the original audit group passed 5/5 and the checked
addition passed only 4/5. The public stock and integrated calls both
enqueued at tick zero. This is distinct from the press and release
timestamp tested in the earlier audit.

The public Data traits still participate in arbitrary enclosing readers
and schema evolution. A Reader may have bytes after the nested drive and
an evolving wire table. The standalone decoder checks the end of a whole
drive. I left the original generic implementations visible and reduced
the row to partial. No derived Data call supplies the result on the
replaced scenario paths.

### Review of the Lean baseline

I ran `laser verify --lean --target=native64 --json --explain` with the
Update 5 compiler on both production joins. The previous join had
1,358 approved sites and 548 residuals, matching the reviewer's counts.
The new join had 1,396 approved sites and 649 residuals. I compared
the residual lists by function.

| Changed functions | Change in residual sites |
|---|---:|
| sc_insert, sc_rotate, sc_height | +46, +25, +13 |
| sc_feedback_debug, sc_cause, sc_feedback | +14, +5, −14 |
| base_char_case, base_flags, base_kind, base_case | +6, +4, +1, +1 |

The net increase of 101 is accounted for by the new feedback index
and the published base changes. The default verification found the
same totals for wasm32. Both targets retain the runtime checks. The
reviewed counts are in lean-baseline.json, separate from run evidence.

Two negative builds from a separate archive exercised the gate. With
M2 applied to plan.lsrk, the first stopped on native64. With the source
restored and the baseline pin replaced by forty zeroes, the second
stopped on the pin. The final lines were

```text
AssertionError: ('native64', {'approved': 1396, 'residual': 650}, {'approved': 1396, 'residual': 649})
AssertionError: ('review the Lean baseline for this compiler', '91ed8193ec878057442a32463ff2c33e4a7b57be')
```

### Mutation reruns

I ran `./check.sh sweep` on the 17 implementation files at 1084ccefc.
All unmodified copies passed. The run stopped at the survivor check
with the following three unlisted changes and no stale explanations.

```text
AssertionError: ({('feedback.lsrk', '66', '<', '<='), ('feedback.lsrk', '180', 'mask>15', 'false'), ('feedback.lsrk', '95', 'parent>=id', 'false')}, set())
```

The height calculation returns the same value for equal children. I
recorded this case in mutation-survivors.tsv. I added the invalid parent
and channel mask inputs to oracle/seeds/limits.lsrk. I compared the full
text selected by oracle/mutants.py for each implementation file before
and after these additions. Only the drive and feedback test joins changed.

I reran `python3 oracle/sweep.py feedback.lsrk drive.lsrk` on the new
tests. The ordered fault lists agreed with the first pass. Feedback
refused 39 of 40, leaving only the equal-height comparison. Drive refused
all 40. I verified the production bytes against the first run, retained
the 15 unchanged results and their attempt counts, and ran
`python3 oracle/seed_report.py` on the combined 17 tables. It reported
`627 seeded, 611 refused, 16 explained` with zero timeouts. Each survivor
matches one line of mutation-survivors.tsv. Refusals include build
failures. The combined control passed 122/122 on optimized native,
ASan/UBSan, Pilot and Wasm. The command in mutation-evidence.json
reproduces the sweep from scratch.

### Clean check and timings

I extracted the scenario and base snapshots from 0176e4a54 into a new
directory containing spaces. I used empty build and cache directories,
ran `env -u R -u RUST_TREE ./check.sh build`, then supplied the Exact3
checkout to `./check.sh` and `./check.sh bench`. Before and after SHA-256
manifests agreed on all 555 extracted files. The default check logged
264 commands, including 178 expected failures for the 178 manual faults.
It regenerated the committed 713 vectors, passed 41 manual controls,
and passed 109 tests per execution path. The Rust overlay produced nine
warnings. Stock and overlaid scenario each passed 68 checks and playtest
passed 19. The public probe and all 12 CLI comparisons agreed. Individual
early returns were detected in all 145 scenario K functions covered by
the native control. The bypass controls rejected 93 skipped test bindings,
17 skipped CLI bindings and 13 skipped probe bindings.

| Generated inputs | Accepted | Refused |
|---|---:|---:|
| Drive | 336,790 | 663,210 |
| History | 144,138 | 855,862 |
| Command | 205,545 | 794,455 |

The comparisons include refusals and 4,105 float displays. For each
Wasm example the initial and final linear memory sizes were 1,245,184
bytes across 1,000 pairs of successful and refused drives. Pins and
the byte offset in the refusal text agreed. This measures linear memory,
not the browser's native heap.

[Ten alternating history samples](oracle/bench.txt) agreed on checksum
1288490188800000. K took 9.134–23.959 ms and Rust took 0.607–6.795 ms
for 600,000 history lookups. The combined process reached 2,146,304
bytes maximum resident set size. K includes the ABI and UTF-8 checks.
The K path was slower in every pair.


The nine overlay warnings were an unused Write import and eight
unnecessary mut bindings. The repository's `npm run check` passed
budgets, 22/22 caps tests, issue format and 2,089 references across
310 LLP documents with zero unchecked references. I also compared
the nine integration test files with their original bytes, reconciled
the runtime binding list with the scenario log and checked the six
remaining ownership rows against the lane's diagnostic files.

## Third audit and Update 7

The third reviewer confirmed the coverage table on Linux, including
the partial drive row. The reviewer compared 600,000 generated feedback
cases, 24 edges and a million-key scale run with stock. Those are the
reviewer's results. My fresh run used the merged 03cc742837 sources on
macOS arm64. [The response](AUDIT-RESPONSE.md) records the two gaps.

### Dependency and compiler checks

I could reproduce the immediate failure on the integration tree with
the Rust-free build. The final line was
`AssertionError: vendor/base/006/cursor.lsrk`. All five K files were
already identical to 007. I copied 007 and its updated index, refreshed
the five peer trees and checked 406 files byte for byte. The production
join still hashed to 1e73e7c9 before the tick change. The snapshot gate
now accepts an identical new release and requires the actual contents
of the latest version. I tried both a stale text file and an extra
comment after simulating another identical snapshot. Each refusal ended
with `AssertionError: ('edited or stale base', PosixPath('vendor/base/007/text.lsrk'))`.

Three upstream files trip git's blank-line-at-EOF check. They are
vendor/data/shared/diagnostics.lsrk, shapes.lsrk and values.lsrk. I
kept the upstream bytes. None of those files enters the production join.

The previous Lean result was 1,396 approved and 649 residual sites.
With the resimulation change, Update 7 gave 1,401 approved and 644
residual on each target. The new wrapping operation adds no checked
addition. I reviewed every laser test call. Each existing invocation
had one file and no parameterized test. I made the check examine
version 2 JSON results, including the path and state of every entry.
The one-hour timeout accommodates the shared host. The initial
archive command was relative to the crate and git reported a missing
pathspec. I reran it from the repository root. No build used a partial
archive.

### Rust horizon vectors and resimulation

The changed operator in N6 passed the old selected replay (1/1).
The new Rust vectors add 24 tick and step pairs under two budgets.
The first failing step k ranges from 1 through 4. Times 0 through 5
include a prior input, an input at k, and an input after k for every
step. A separate Rust assertion compares the actual reduced schedule
to the expected singleton or empty list. Both batches failed on the
mutant (0/2) and passed on the original (2/2). Resimulation now uses K
for the wrapping addition. The checked change failed the tick test
with integer overflow at 18446744073709551616. The old and new Rust
harnesses differ only in the added shrink vectors.

### Incremental mutation checks

I exported 2a0a13dbd3 as the previous crate and compared each selected
test source. The new shrink vectors and resimulation test changed the
selected joins for shrink, run/rollback, drive and report. The other
13 files retained the earlier compiler pin and results. The comparison
checks the previous complete source, vector and suite digests, the bytes
of each implementation and the selected K source including the vector
literals. The current control still includes every test. Run
`./check.sh sweep` to regenerate all receipts independently. For a
pin change the two Python commands in mutation-evidence.json specify the
selected rerun and the previous crate path argument.

### Audit repair verification on Update 7

The build, default check and benchmark ran on a fresh git archive of
e1ebb5087c and the published base snapshots. The source-only build, default
check and benchmark all returned zero. All 683 source and snapshot files
were unchanged. I checked the reference vector bytes, source hashes,
compiler binary digests, all nine Rust test files and the binding lists
against the fresh output. 761 vectors, 47 batches and 64 private tests
covered 146 bodies. 94 test bindings and all 17 CLI and 13 feedback
bindings failed individually when suppressed. The private scenario overlay emitted 9 warnings.

Both targets approved 1,401 sites and retained 644 checks.
The suite passed 111 tests per path. The 41 control groups passed and all
180 manual mutations failed named tests. The combined mutation control
passed 124 tests per path. Across 17 files kmutate refused 611 of
627 faults, including compile failures. The other 16 changes have
[individual equivalence explanations](mutation-survivors.tsv). None timed out.

For 64,000 distinct keys and one response per event, K performed
1,916,946 comparisons and answered every event. Recording and reporting
took 162.95 and 148.20 ms in K, 13.29 and 9.14 ms in Rust. Many events with
the same key can still scan a shared response bucket repeatedly.

All ten paired history-600k checksums agreed. K took 51.022–332.626 ms
and Rust took 0.609–138.818 ms. Combined peak RSS was 2,129,920 bytes.
The K path includes ABI and UTF-8 checks. The machine was heavily
shared during the run. These samples do not establish a speedup.

### Private data in the five partial files

I tried Update 7 against the remaining ownership limits. Nested numeric
rows work through both targets and the generated bindings. Four record
pairs now describe authored lines, runner samples, pending verdicts and
screens. The earlier line payload was an eleven-word Rust array. K now
validates and publishes the tag, both byte boundaries and eight operands
into ScAuthored. The runner no longer has a Rust Sample type or a Rust
match for the budget column. K computes the upload delta and rejects a
decreasing counter without modifying the old row. A view snapshot
preserves the raw size, scale and inset bits used for initialization,
preflight, pointer conversion, observation and restore. Anchor objects
remain with the live View. Both opened and refused runs keep verdict
rows until publication, when the adapter moves the two original strings
per line into the caller's report. K still owns the published counts.

The row tests cover first and last fields, length mismatches on both
sides, a refused replacement, every column, counter equality and reversal,
the high bit of zero and a NaN payload. The payload tests also cover an
unknown tag, invalid key and incorrect size. Five additional manual
mutations change the debit, a column, a text index, an inset and a stored
operand. I reviewed the generated nested record sizes as part of the
fixed-array audit.

A preview built with debug assertions against release dependencies gave
E0560 on Settings.prove_scratch and E0599 on prove_scratch. Compiling
that preview with the dependencies' release settings succeeded. The
default check builds its own test workspace with normal assertions.

An operation argument can specialize a call to a K function in the same
module. A Rust game can install an arbitrary function over Read returning
an owned ConditionValue. K cannot retain that pointer and its result as
a field. Rust also keeps independently mutable public Vec and String
fields, the generic Data protocol for embedding a drive among other
fields, live game resources and module reexports. An envelope decoder
would consume the enclosing reader incorrectly. The five mixed rows and
the facade therefore keep their previous rungs.

### Capacity guards found by mutation

The first run on the nested rows refused 40/40 changes in rows.lsrk.
The first run on run/types.lsrk refused 37/40. No seed timed out.
One survivor allowed a three-word line state or a wrongly sized result.
The new shape test reads the same valid line with too few, exact and
too many state and result words. It also checks a truncated row.

The other two survivors removed the sentinel check for literal text
or changed the hex key length comparison. For a 24-byte prefix the
previous integer division rejected 2,147,483,635 key bytes, even though
the required length is 4,294,967,294. That length is representable one
byte below SC_NONE. This is an arithmetic boundary, not an observed
multi-gigabyte rendering. A scratch copy of the old length expressions
failed the boundary test (0/1). With widened arithmetic both new tests
passed. Each of three manual substitutions failed its named test.
The capacity predicate receives the position, count and width as u32.
The maximum product plus position fits u64. A literal requires one
byte and each key byte requires two. Guard tests straddle the sentinel
for odd and even prefix lengths without allocating the output.

I stopped the initial follow-up check and sweep after the new finding.
The preliminary storage build approved 1,414 sites and retained 648.
The widened helper changed the reviewed counts to 1,412 and 651.
I restarted from the corrected sources and rechecked both targets.

After the helper changed the deterministic fault sample, a second
run/types pass exposed three more holes (37/40 refused, zero timeouts).
The K seed now checks a partially fitting hex pair, a new row in an
incomplete slot, inconsistent counts and an invalid tag with otherwise
valid storage. Previously the invalid tag test had an empty expectation
store, which could independently reject the bad tag. Both new private
tests passed in the selected native join. I stopped the superseded
drive sweep, which reported "AssertionError: drive.lsrk" because no
completed receipt was available, and restarted with those tests. Only
the sweep reads oracle/seeds. The default run uses the same production
K and regular test files.

### Private runner storage verification on Update 7

The build, default check and benchmark ran in a clean copy of the
updated implementation using the initial Cargo and compiler caches.
The source-only build, default
check and benchmark all returned zero. All 688 source and snapshot files
were unchanged. I checked the reference vector bytes, source hashes,
compiler binary digests, all nine Rust test files and the binding lists
against the fresh output. 761 vectors, 47 batches and 70 private tests
covered 151 bodies. 98 test bindings and all 17 CLI and 13 feedback
bindings failed individually when suppressed. The private scenario overlay emitted 9 warnings.

Both targets approved 1,412 sites and retained 651 checks.
The suite passed 117 tests per path. The 43 control groups passed and all
188 manual mutations failed named tests. The combined mutation control
passed 132 tests per path. Across 18 files kmutate refused 652 of
667 faults, including compile failures. The other 15 changes have
[individual equivalence explanations](mutation-survivors.tsv). None timed out.

For 64,000 distinct keys and one response per event, K performed
1,916,946 comparisons and answered every event. Recording and reporting
took 40.18 and 58.81 ms in K, 103.90 and 51.36 ms in Rust. Many events with
the same key can still scan a shared response bucket repeatedly.

All ten paired history-600k checksums agreed. K took 10.329–62.831 ms
and Rust took 0.604–4.909 ms. Combined peak RSS was 2,146,304 bytes.
The K path includes ABI and UTF-8 checks. The machine was heavily
shared during the run. These samples do not establish a speedup.

The second clean run used Cargo's original job count. To stay within
the lane limit while the sweeps ran, a scratch RUSTC_WRAPPER took an
exclusive file lock and executed the original rustc with its unchanged
arguments. The wrapper changed no source, flags or results. A change to the shared
caption formatter also changed the joins for
files outside the runner. I compared the selected K inputs before
reusing any results. The previous crate for this pass was the
Update 7 audit repair with its 627-fault receipt.

### Verification details

I matched the clean source copy against the committed production files,
regular tests, adapter and check scripts. The two extra tests in
oracle/seeds/rows.lsrk belong to the separate sweep. All six tests in
the small line and target join passed on the three native paths. I
corrupted that JSON report in seven ways. A missing test, invalidated
entry, changed path, skipped status, entry error, changed test name
and false overall result were each refused.

All three new capacity mutations failed the intended tests. The
weakened line shape guard failed the storage check.
The inclusive sentinel and old integer division failed the arithmetic
check. The final run/types sweep refused 40/40 with no timeouts. The
same was true for the new rows module. The types module contains only
declarations. Its unchanged control passed and kmutate found zero
possible changes. The previous file set matched byte for byte only for
plan, shrink and wasm after selecting reachable tests. The shrink
receipt was already on Update 7. The other two retain the earlier pin.

The verification run used macOS arm64. I could not repeat the Linux
linker setup here. The upstream Node assertions ran with offline Cargo
builds. No changes were made to the Exact3 reference or compiler.


### Repository checks on the shared machine

The repository gate ran out of its 60-second allowance three times. The first
run reported "4 check(s) failed in 60.28s." The next reported "4 check(s)
failed in 60.10s." A third run reported "4 check(s)
failed in 60.09s." All three passed budgets, then reported ETIMEDOUT for the
caps tests, issues and LLP reference checks. I ran the same four
commands separately from the repository root. All returned zero.
The budget scan passed, the caps tests passed 22/22, issue format passed
and ref-check reported 337 LLP docs, 2,308 references in 60,960 files,
zero errors and zero unchecked. The time limit was unchanged.

## Ownership pass after integration aa4e82d684

Before any edits I ran the source-only build, default check and benchmark
at fcae7958eb with fresh targets on compiler 3214567e. The only changed
field in the complete evidence was feedback_scaling. The vectors were
byte-identical. Both targets approved 1,412 sites and retained 651
checks. Each path passed 117 tests. The 151 early returns, 188 manual
mutations, 98 test, 17 CLI and 13 feedback bypasses all failed as
expected. Scenario passed 68 tests, playtest 19, the harvest 75. All
three million generated cases agreed, including 663,210 drive, 855,862
history and 794,455 command refusals. The peer refresh brought the
vendor inventory to 490 files. Their bytes match the merged sources.

### Runner rows

The runner now retains K anchor boxes, name indices and complete name
bytes. Name loans can split a UTF-8 sequence. The public String already
guarantees validity and the final conversion checks the complete bytes.
A restore uses the captured fields and lends each name directly to
View::with_anchor. Preflight reads the K operand row without allocating
a Vec of Rust lines, and resumes at subsequent matching players if the
first row lacks an action. The K clock returns the elapsed ticks and
confirmation tick. K also debits iterations and accumulates advances.

The compiler refused take on a row slice (LSR0107). I used separate
one- and two-row arrays and direct loans. The sibling module checked
independently. The three tests passed on the native paths. A Rust
comparison with an empty registered game exercised duplicate player
records, two anchors, save/load and 99 variations on screen and anchor
coordinates. The implementation still needs game registration, mutable
worlds, actual renderer calls, delivery and open Rust functions.

### Authored line storage

ScStored holds one ScAuthored value and three absolute u64 byte offsets.
The two typed arrays share a single pool. The K installer checks its
destination and one-row source before editing. Line projection borrows
the validated ranges, without keeping a Rust tuple and Vec per line.
Larger payloads cross in pieces. The directory tests check offsets
around 2^32, including an exact sentinel length and the final u64
position, without attempting those allocations. The focused test and
99 public runner variations passed. The predicate table remains open.

### Report pins

Ordered pin facts now live in ScPinFacts until publication. The K append
checks monotonic positions before writing tick, world and emitted hashes.
Only the final conversion attaches the public target evidence. The focused
pin test, public sample and 99 geometry comparisons passed. The publicly
mutable Report and its nested types still cross the host boundary.

### Drive plan

sc_drive_item selects the operation, duration and rollback length from the
shared directory. Planning no longer rebuilds all Line values. The adapter
materializes one input-bearing step at a time for public InputKind values.
The focused projection covers 19 tags plus malformed rows. The public
drive sample and 99 runner cases still agree. A new pin test tries an
equal position in an empty destination slot, before any prior write.

### Start storage

sc_stage_source retains absolute u64 spans for the primary save and each
Content visitor entry. The adapter hands visitor bytes to sc_blob directly
in 64 KiB loans. There is no intermediate Vec<Vec<u8>> clone, no second
visitor pass and no aggregate u32 byte ceiling for this pool. The focused
source test, API comparison and 99 geometry cases passed. Standalone
mutable Start values and the caller's Data implementation remain in Rust.

### Overflow policy and zero ties

On rustc 1.100.1, cfg(overflow_checks) is unstable (E0658). The adapter
applies one actual Rust overflow on K's overflow signal, in the same
compilation unit and before publication. K supplies the wrapped value.
The checked twelve-word shrink protocol stays available. A thirteenth
word delivers the signal before the caller advances or releases the child.
The new optimized native probe independently crosses overflow checking
and debug assertions. All 48 arithmetic cases matched including the
effect prefix after a caught panic. The four ordered pairs of signed zeros
matched min/max bits in each build. The probe compares the arithmetic
expressions in isolation, without advancing a Sim to the end of u64.
The reviewed Lean counts changed from 1456/659 to 1424/694 per target.
The two supported continuation lengths leave additional indexed accesses
checked at runtime. No proof or runtime check was removed.

### Module and mutation checks

The first standalone check of why.lsrk failed with LSR0102 for SC_NONE.
The separate run/types.lsrk import of ../types.lsrk also failed with
"expected a sibling .lsrk filename". The file is now step_types.lsrk.
The source join checks the declared imports. A second build compiles the
operation group with its real sibling types.lsrk. The compiler accepted
both modules with zero diagnostics. The generated ABI still uses a join.

The empty-payload case at the byte pool boundary killed two off-by-one
survivors. A duplicate pin into an empty slot caught an index mutation
that the previous overwrite test missed. Two-item ranking and invalid
UTF-8 error details exposed the last two non-equivalent changes. The
final changed-file pass refused 375 of 378 mutations in 11 files, one
of them declarations only. The three equivalent mutations weaken
private preconditions already checked by the caller or change a bound
for a loop that executes zero times. All are in mutation-survivors.tsv.

The twelve unchanged files retain 467 historical mutations and their
original pin and binary hashes. For the oldest two, I recovered the
original archive at 2a0a13dbd3. Their selected cases are unchanged even
though the whole vector set has since grown. The other ten come from
8789edf266. The script confirms all original selected tests still match,
with additional reachability recorded separately. Those old batches
are historical measurements. A fresh run of all 23 files is deferred
to the coordinator's freeze. The combined 142-test control runs now.

A private scratch copy rejected a changed vendor/core/types.lsrk, a
changed scenario types.lsrk, oracle/seed.py, the vector bytes, a private
test and the survivor table, each independently. The unchanged copy
retained all 23 per-file records. The new default command checks the
checkout digest and the native and Wasm control results. Each manual
mutation uses fixed vectors and stops on the first named failure.

### Integration gate design

Native early returns use the original test, CLI or public API driver.
For a second control, the instrumented wrapper first records its scalar
answers on a successful driver. It calls K again and substitutes a Rust
replay of those answers. The driver must still pass and the return gate
must reject that entry. Edited slices still come from K in this test.
The recorded scalar matches the passing driver. This control does
not implement the private K helper independently in Rust. The reference comparison
runs the unmodified public drivers separately. A further check compares
the projected Rust sources, to catch a caller that ignores the answer
after the wrapper returns. The Wasm example builds the actual stock
Rust expression in place of each K return, still executing the K call.

The first private release projection emitted ten warnings for unneeded
imports and mutability. Removing those after body replacement gave a
clean focused compile. No original test or reference source was changed.

### Final comparison

The build without the Rust checkout, default check, sweep hash check
and benchmark passed. The default run compared all three million inputs,
4,105 displays and 99 view/anchor cases. The 127 tests per arm included
80 private cases. There were 162 K body refusals, 117 native binding
skips and 117 scalar substitutions, plus four real stock expression
substitutions in Wasm. All 195 named changes failed their intended
tests in Wasm, with 48 passing group controls. The stock and overlaid
crates passed 68 scenario and 19 playtest checks each. The integrated
scenario log was free of warnings. The repository check passed in
33.25 seconds. See REPORT.md for all counts, timings and remaining
limitations, including the u32 limits outside the new byte stores.
