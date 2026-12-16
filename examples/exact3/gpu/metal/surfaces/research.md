# Metal surfaces

The first differential adds all session and adapter word differences and
both release threads to the existing Rust fragment harness. Host TLS and
Rc lifetimes still wrap the K count. The benchmark uses the original
check_extent body with its device maximum as the only borrowed field.
[Raw baseline](oracle/baseline.csv) records seven post-warmup samples of a
million calls each. Median K 1,379,875 ns, Rust 1,271,542 ns and repeat
Rust 1,256,083 ns. Both accepted 982,973 queries. Median process peak RSS
was 2,064,384 bytes in both arms. These are short, noisy measurements.
They include the generated binding and exclude GPU work. Keep Rust in place.

## Transitions

The private trace corpus executes the original attach_window, layer_change
and SnapshotSink methods against deterministic native outcomes. The replay
rejects stale generations and old tickets before advancing each effect.
The initial joined Cargo run passed 247 Metal and 60 painter tests but
two private traces failed on all three builds. The debug Unjoined seed
must finish without a settle request. Returning success directly after
the timeout change or the stopping observation fixed both traces. A
direct replay then passed 75 tests including 470 Rust expressions.

## Native selector order

The oracle executes the original DrawableSettings::apply and the two
layer_change calls against a recording layer. The six selector calls for
each of apply and rollback match in both raw and view mode. Independently
the public Cargo probe obtains the surface IDs and sizes from the Rust
tests and uses the real Metal library. Its 68 observations are compared
with both a K replay and the combined Apple overlay.

A first version of the held-update projection shadowed the outer mismatch
action with the route for returning an update. The unmodified host test
caught the fifth mismatch at host.rs:597. Keeping the names separate
preserves the K refusal through the native cleanup. Main-thread posting
is selected independently of zero-size suppression so a queued zero-size
request retains the layer for the same interval as Rust.

## Scope and failure evidence

The stock Metal and painter tests ran with the pinned toolchain offline.
A separate stock `cargo test --offline --locked -p exact-gpu-metal --test
pacing -- --ignored` finished with `pacing: 0 failures`. The first joined
trial under concurrent build load also finished the cycles, with this
output from the windowed test.

```
FAIL events: rate change cycle 145: updates at 30.0 Hz after setting 60
FAIL events: rate change cycle 147: updates at 30.0 Hz after setting 60
FAIL events: rate change cycle 161: updates at 30.0 Hz after setting 60
pacing: 3 failures
```

That trial took 17.175 s for the 600 full-cadence display link frames
and 29.973 s for half cadence. Stock took 5.008 s and 10.013 s.
The different loads and lack of paired live runs preclude attributing
the difference to K or excluding a regression. The host lifecycle
regression in the next trial was independent of timing. Its output was

```
panicked at metal/tests/window/host.rs:597:9:
[Reply { submission: SubmissionId(109), generation: 1, body: PresentSkipped { surface: SurfaceId(7) } }, Reply { submission: SubmissionId(109), generation: 1, body: Committed }, Reply { submission: SubmissionId(109), generation: 1, body: Presentation(PresentSkipped) }]
```

After the route correction the same lifecycle printed
`host layer lifecycle: passed`. The two debug stop traces originally
reported `test_gm_surfaces_request_24` and `test_gm_surfaces_request_26`
as failed. Both now pass. The first benchmark scaffold also failed with
`non-impl item macro in impl item position: include`. Including the whole
impl at module scope fixed that build.

## Reproduction and limits

The driver stages the lead's shared rows, native helpers and full graph
unchanged. No local copy of the device or manifest is needed. K uses
device format tags and borrows exact descriptors through the lead's
adapters. The Rust-only SDK calls include Objective-C selectors, AppKit
window handles, Core Graphics session queries, Dispatch and callback
registration. No platform math was ported. K compares CGSize components
directly, including ordinary IEEE zero equality. The native layer's
identity is an opaque value borrowed for one comparison.

The private Rust harness extracts the exact unmodified bodies it observes.
Its test doubles cannot establish real SDK scheduling or device lifetimes.
The Apple run executes the upstream fixtures themselves. The separate
stock probe samples public inputs, including IDs and extents from three
fixtures. It does not serialize full frame command streams. The vector
count is a count of assertions, including repeated observations.

For the two sampled mutation sweeps run from this directory with TMPDIR
under the build tree. The command below shows the surface sweep. For the
view sweep use gm_view.lsrk and view-replay. Keep the original reports
when changing the compiler or vector inputs. The check compares their
content hashes before reporting a count.

```sh
kmutate gm_surfaces.lsrk --root .. --jobs 1 --max 40 --seed 1 \
  --run 'export CARGO_TARGET_DIR="$KMUTATE_ROOT/work"; cd surfaces; ./check.sh replay' \
  --out "$TMPDIR/surfaces-mutations.tsv"
```

The 40 source substitutions in calls.py restore one original method at a
time and check the lost call sites. They run before compilation because
some old method bodies refer to deleted fields. This detects a complete
body reversion. It cannot prove that all successful calls consume the K
answer. The runtime early-return checks cover a subset. A per-method
compiled stock-answer control for every entry remains a gap. No review
or shipping replacement is claimed.

## Verification

The view graph contains the surface provider and its native dependencies.
It approved 32 of 61 Lean sites. The surface graph alone approved 21 of
50. Their 29 residual checks overlap and stay in generated code. The
joined native and wasm32 builds each approved 601 of 1087 sites. The
Node smoke test exercises the joined entry. It cannot run Metal.

The first repository gate passed caps and issues but reported
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget` at 60.02 s. Direct validation
reported zero errors. An unchanged retry passed 22 cap regressions,
issue format and all 2,305 references across 60,899 files in 52.80 s.

## Combined checks

The same combined archive passed 247 Metal and 60 painter cases. Five and
seven were ignored respectively in the normal suites. Running the ignored
conversion measurement separately raised the scoped named count to 25,
including the host unit case. The optional exact_world_snapshot build
passed the replacement, independent read and saturation probe. Twelve
runtime controls each made a named test fail. Both 40-fault kmutate
samples rejected every fault. The two samples are separate from the
44 deliberate differential mutations.

The next full AppKit run completed the rate test. Its lost-device
population went from 9 to 13 threads across 200 cycles. It reported

```
FAIL events: lost device: 4 threads outlived their cycles
pacing: 1 failures
```

The allowance is two. All three teardown checks returned to their starting
counts. The final one ran 200 immediate device losses and reached six
threads again after 5.75 seconds. Counts alone cannot identify those
workers. The test and threshold remain unchanged.

An immediate unchanged full run used the same pacing binary. The rate
cycles and lost-device count passed (9 to 11). The suspended-layer
teardown then failed at another process-wide threshold.

```
FAIL teardown: a layer that stays suspended: threads never came back to the first cycle's 6: 7 at the fewest over 30 s
pacing: 1 failures
```

In both runs the weak pacing probes cleared. The test measures total
process threads via ps, including framework workers. It gives no thread
names or per-thread ownership. K does not start a thread. The adapter
invokes stop, wait_detached and settle on the pacing provider and preserves
its pending claim until the provider acknowledges detachment. These facts
cannot exclude a lifetime regression. No waiting interval or threshold
was changed. The driver now writes the completed integration evidence
even when the windowed stage fails. For this run I recovered the counts
from the original step logs after the failure.

Both stock and the same joined executable passed all three teardown
scenarios in isolation with `--ignored --only teardown`. Each ran 200
cycles per scenario. The failures above remain unresolved for the full
sequence. No shipping replacement or interactive timing parity is claimed.

## Shared surface loans

After the second integration merge I staged the shared providers directly
from the lead. The new K module imports GmObject, GmPending, GmPaced,
GmExecutorSlot, GmPresentationLog, GmSignal and GmSnapshotSink. The native
overlay holds the completion lock only during gm_surfaces_deliver.
A duplicate cannot deliver the same ticket twice. An SDK failure delivers
None to the ticket and still appends the diagnostic when recording.
The map adapter projects candidate descriptors, using live metadata
from the resource provider. K resolves the staged key first. Full column
access and retained objects are still blocked as detailed in NOTES.md.

The first five private slot tests passed all three arms. Rebuilding
the joined graph and running the unmodified library and surface suites
passed 135 with one ignored. The separate snapshot probe passed once.

The window adapter now stores a completed GmWindowSize beside its
diagnostic, with weak ownership and synchronization on the native side.
The single-use transition refuses both callbacks after cancellation and
a second completion after delivery. Two new K cases exercise those
paths and GmSession classification on all three arms.

After both the window and host edits, separate rebuilds of the joined
native and Wasm graphs passed. Each native library and surface run passed
135 tests with one ignored, plus the snapshot check. The host owner
records its live thread loan and rejects duplicate claim or release
before changing the count. Its release check borrows GmLayer without
moving the native retain. The nine K tests include the arena operations
for session, window size, thread and layer displacement. The actual
cross-thread owners use typed records and retain no K arena across a call.

## Evidence after the shared handoff

The compiler and linker used the binary selected by the sourced lane
environment. Its reported compiler commit was 3214567e49a7. The header
of the shared compiler notes named dc92ac9b, so the check records the
binary's actual pin. The imported slots graph approved 234 of 300 Lean
sites. The combined native and wasm32 graphs each approved 640 of 1129.
The 489 residual sites keep runtime checks. The archive had 216 distinct
ABI exports and the Node smoke test passed. The three K arms passed
97 tests, including the new nine, and the same 542 observations. This
group does not parse or decode a byte grammar. Pixels move opaquely.

The pre-handoff full run and teardown controls are in the evidence at
8ac721a937. For the new build the joined stock and overlay probes each
matched 68 observations. The Metal suite passed 247, with five ignored.
The painter suite passed 60, with seven ignored. The conversion measurement
ran separately and passed, as did the snapshot probe. The scoped total is
the 24 normally run names plus the conversion case. The custom lifecycle
fixture also passed. The three negative builds called K and then replaced
a runtime result, each with the following output in its own run.

```
test layer_presents_on_the_frame_command_buffer ... FAILED
test window_tests::a_session_off_the_console_or_asleep_is_named_and_one_that_can_be_seen_is_not ... FAILED
test host::another_host_device_is_refused_before_claiming_its_layer ... FAILED
```

These cover texture selection, session visibility and device admission.
They leave the per-entry proof incomplete. The static substitution check
covers 41 stock bodies and identifies three new helpers. It cannot detect
a call whose result is deliberately ignored. Earlier counts in this file
refer to earlier revisions. The new resource and pending projections may
need to allocate a temporary K arena. No fault injection proves parity
under native allocation failure. The shared field, thread, selector and
retain limits in NOTES.md still apply.

The gate run started before the merge was interrupted. After the merge
the four gate components passed individually. Caps passed all 22
regressions, issue format passed and ref-check reported 337 LLP documents,
2371 references and 66377 files with zero errors and zero unchecked.

## Shared slot mutation sweep

Only the new implementation file was swept after the handoff. The
40-fault samples for gm_surfaces and gm_view are previous measurements,
with the original K, vectors and compiler. The surface driver changed
in the merge. Its historical input hash includes the prior group.py
at 03cc742837. The new check reports that identifier separately.

```sh
kmutate gm_surface_slots.lsrk --root .. --jobs 1 --max 40 --seed 1 \
  --run 'export CARGO_TARGET_DIR="$KMUTATE_ROOT/work"; cd surfaces; ./check.sh slots-replay' \
  --out "$TMPDIR/slots-mutations.tsv"
```

The first sweep reported the following.

```
40 seeded, 37 refused, 0 timed out, 3 SURVIVED
83  < -> <=   requires log.count<=600 and log.head<600
83  and -> or   requires log.count<=600 and log.head<600
98  false -> true   if gm_surfaces_window(upgraded:,completed: false,failed: false)!=1: return false
```

The driver retains the raw TSV. The added native contract probe checks
zero, the last valid head and full length, head at 600, count at 601
and count at u32::MAX. A refusal must preserve the borrowed row. Both
weakened contracts failed this test in independent native builds.
The mutation log does not identify which of the three false literals
on line 98 changed. Replaying each position separately gave 8/9, 9/9
and 8/9 K tests. The second position is equivalent for both weak upgrade
outcomes because the request is incomplete. See mutation-survivors.tsv.
Thus 37 original refusals plus two targeted refusals and one equivalent
account for the entire sample. The full sample was not repeated after
adding the native probe. The check rebuilds the five targeted mutations.

## Window run after the shared handoff

All 12 compiled early returns failed their named tests. The full window
command then exited 1. The host lifecycle passed, as did live resize with
one skipped picture of 61. The weak pacing probes reported no retained
objects. The failures below include missing updates, rate mismatches
and the suspended teardown thread count. The earlier stock full run
passed under different load. These unpaired runs cannot establish the
cause of the difference. No test deadlines or limits were changed.

```
FAIL pacing: the windowed link delivered no update for frame 15
FAIL power: Metal layer is not paced; fix: call pace_metal_layer
FAIL events: resize away and back cycle 0: no update came
FAIL events: rate change cycle 1: updates at 20.0 Hz after setting 60
FAIL events: rate change cycle 5: updates at 30.0 Hz after setting 60
FAIL events: rate change cycle 6: updates at 15.0 Hz after setting 30
FAIL events: occlusion cycle 42: no update came
FAIL events: occlusion cycle 48: no update came
FAIL events: occlusion cycle 191: no update came
FAIL teardown: a layer that stays suspended: threads never came back to the first cycle's 5: 6 at the fewest over 30 s
pacing: 10 failures
```

The same joined pacing executable then passed `--ignored --only pacing`
and `--ignored --only power`. Both printed `pacing: 0 failures`. The
isolated link delivered 600 frames in 7.717 s at full cadence and in
9.983 s at half cadence. The idle probe observed zero updates in the next
second. No isolated result replaces the full window failure.

## Update 7 baseline before the action changes

The initial full run used compiler 3214567e49a7 and Exact3 fa6a2bcc0b30.
It passed 97 three-arm tests over 542 observations and private cases,
44 deliberate faults, the unchanged mutation records and their targeted
controls, 247 Metal tests and 60 painter tests. It approved 640 of
1,129 joined Lean sites with 216 ABI exports. All 25 named cases, the
snapshot probe, 12 early-return and three answer controls ran. The
unchanged live command exited 1. Its other teardown checks passed.

```text
cycles lost device: 200; threads 8 after the first, 22 at the end; device bytes 2768896, 2768896
FAIL events: lost device: 14 threads outlived their cycles
pacing: 1 failures
```

## Moving values and effects into K

The surface overlay now passes GmSurfacesSettings directly through
read, apply and rollback. K supplies six selectors and numeric operands
for a native exception scope. Device and colour-space references and
the CGSize argument stay live in that scope. Registration initializes
one GmSignal. Delivery checks the ticket before writing the submission,
drawable, time bits and failure flag into GmPresented. Both consumers
read the returned row. The SDK closure owns the dynamic ticket, and
the shared pacing deque still owns a failed SDK result. A K value loan
ends before that deque's other reader can access it.

Window removal consumes the installed bit in GmSurfacesWindow once.
K chooses inline or posted release, converter creation and both handle
diagnostic templates. The foreign raw-window-handle Debug and Display
implementations still produce their own strings. Host recovery lends
a single GmSurfacesReservations record to K, with counts wider than
32 bits. K renders the two three-word identities and the mismatch
dimensions as decimal bytes. Numeric output is sized before allocation.
The rollback and handle paths interleave K literals with untouched
native strings. No variable-length native error is cast to a u32.
The largest literal fits the fixed fragment buffer. No floating point
min or max is involved. Size equality uses the pinned equality predicate.
The reservation count is bounded by the number of live Rc allocations.
The suite does not establish behavior for unreachable fabricated
counts under all overflow-check settings.

During development the compiler diagnosed ``expected expression; found `out` `` in the link probe. Both the tests and the graph now use `dst`.
The first Rust text extraction also retained an extra closing delimiter
from the enclosing Err. The extraction now keeps just the format call.
The three reduced 4,096-input comparisons passed after the respective
changes, as did 6 surface tests, 9 window tests and 1 host test.
The first discarded-answer generator failed with
`AssertionError: surface.view_config`. The replacement for a free
helper borrowed a method's closing indentation and confused the method
scanner. Keeping the recipient indentation fixed the control.

A subsequent full check failed before the stock API probe ran. Cargo
had reused the scratch negative-control build script because copytree
restored an older timestamp. Its output included the following.

```text
error: failed to run custom build command for `exact-gpu-metal v0.1.0`
surface consumer refused host.attach_host_layer
RuntimeError: stock-api.log
```

Touching the copied stock build.rs after copying the workspace forced
Cargo to reload it. The next full run obtained all 68 stock observations.
The pinned source and tests were never edited.

## Update 7 checks after the action changes

The graphs approved 21/50 for surfaces, 32/61 for view, 234/300 for
slots and 273/361 for actions. Counts include overlapping imports.
The joined build approved 679/1,190, leaving 511 residual sites, with
228 exports, 37 production modules and 50 shared records. Node ran the
joined Wasm smoke probe with 17 thread products. The optimized,
ASan/UBSan and Pilot replays passed 105 tests. The 542 observations
are 470 fragment expressions, four selector traces and 68 public rows.

With seed 98c3ae29bb5e78b9 the optimized native driver compared
1,000,000 inputs. The pinned predicate returned equal 249,779 times.
Every floating parameter saw all 12 specified patterns including
both zeros, both infinities, quiet and signaling NaNs and signed
subnormals. The presentation comparison checks a u64 bit round trip
against the input. It does not simulate Metal scheduling. The other
comparisons use the two format expressions and the equality condition
from the pin. These are fragment differentials. They provide no
million-case claim for all entry points or the external window traits.

The 44 deliberate K refusals and the three survivors of the earlier
slot sample are cached from the baseline with their input hashes.
Positive Rust and K replays and the five native bounds loans still
run. The original 40-fault samples of surfaces, view and slots retain
their historical provenance. Only the new action module was swept
on this pass, using seed 1, two jobs and at most 40 mutations.

```sh
kmutate gm_surface_actions.lsrk --root .. --jobs 2 --max 40 --seed 1 \
  --fast 'source "$LANE_ROOT/lane-env.sh"; export CARGO_TARGET_DIR="$KMUTATE_ROOT/work"; cd surfaces; ./check.sh actions-replay' \
  --run 'source "$LANE_ROOT/lane-env.sh"; export CARGO_TARGET_DIR="$KMUTATE_ROOT/work"; cd surfaces; ./check.sh actions-quick' \
  --out "$TMPDIR/actions-mutations.tsv"
```

The unchanged copy passed in eight seconds. The fast stage refused
40/40, with no timeout and no survivor. Across all four samples there
are 157 initial refusals, two targeted refusals and one equivalent.
The separate deliberate faults are excluded from these totals.

The call inventory refused 45 direct stock substitutions. An added
Cargo preflight accepted the unchanged joined crate, then refused
48/48 discarded-answer substitutions with the expected method name
and the K calls intact. The three helpers use the enclosing stock
operation because they have no earlier method with the same signature.
The build guard checks reviewed source digests, so adapter edits need
review of the changed consumers. It can reject harmless changes too.
It runs before type checking the mutated body and supplies no runtime
claim about the 48 variants. Three incorrect post-call values were
also compiled and refused by their named tests. These independent
controls cover each of the three source files.

The joined suite passed 247 Metal tests with five ignored and 60
painter tests with seven ignored. The ignored conversion measurement
passed separately and is included in the 25 named in-scope cases.
All 12 early returns failed their named tests. The separate snapshot
publication probe passed. The repository gate
reported all seven categories within budget, 22/22 cap tests, issue
format success and 2,371 references in 66,393 files with no errors.

## Windowed run after the action changes

```text
host layer lifecycle: passed
live resize: 1/61 pictures skipped
cycles resize away and back: 200; threads 10 after the first, 9 at the end; device bytes 2768896, 2768896
cycles rate change: 200; threads 10 after the first, 9 at the end; device bytes 2768896, 2506752
cycles occlusion: 200; threads 10 after the first, 9 at the end; device bytes 2768896, 3031040
cycles suspension and return: 200; threads 10 after the first, 9 at the end; device bytes 3031040, 2768896
cycles lost device: 200; threads 8 after the first, 10 at the end; device bytes 2768896, 2768896
cycles seeded rate setter that sets nothing: 4; threads 11 after the first, 10 at the end; device bytes 3031040, 2768896
cycles seeded resize that skips every present: 4; threads 11 after the first, 8 at the end; device bytes 2211840, 1982464
cycles seed rate setter: refused: seeded rate setter that sets nothing cycle 0: updates at 120.0 Hz after setting 30
cycles seed resize: refused: seeded resize that skips every present cycle 0: drawableSize changed outside the executor; fix: disable automatic drawable resizing and reattach the layer
teardown first update after the stop: 200 cycles; threads back to the first cycle's 7 after 19.439541ms
teardown a layer that stays suspended: 200 cycles; threads back to the first cycle's 7 after 5.64083075s
teardown a device lost at once: 200 cycles; threads back to the first cycle's 5 after 5.582047958s
pacing: 0 failures
```

The joined run exited zero. The conditional stock retry was unnecessary. Earlier failures remain recorded. This run does not explain the difference.

The cycles test file rose from rung 0 to rung 3 on the unchanged live replay through the new settings, window ownership and reservation paths. Its Rust tests are unchanged.

The first scratch audit expected 25 cases in the ordinary test listing
and reported `AssertionError` at `len(g["surface_cases"])==25`. There
are 24 in that list. The measurement appears as ignored there and
`test window_change_tests::the_present_conversion_is_timed ... ok` in
conversion.log. Checking both logs against the four upstream test
inventories gave 1 host, 9 change, 9 window and 6 surface cases.
The coverage audit matched the eight pinned paths, their kinds,
3,749 lines, graph inputs and original test contents.

## Independent audit at 31a620780c

[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) maps the seven findings to
the code and current evidence. The reviewer found no wrong answer
on the direct Rust comparison. The following reproduced failures
explain why the older timing and coverage statements are historical.

```text
pacing_tests::stopping_joins_the_pacing_thread
metal/src/pacing_tests.rs:286
left: 1
right: 0
246 passed, 1 failed, 5 ignored
FAIL events: lost device: 4 threads outlived their cycles
FAIL teardown: a device lost at once: threads never came back to the first cycle's 5: 6 at the fewest over 30 s
pacing: 2 failures
```

The exact unit case passed on both copies with the original stop
deadline. In the first clean checkout I used one libtest worker.
That changed Rust's child test line prefix in the independent Metal
allocation measurement. Both stock and joined failed the following
outer assertion after the child finished successfully.

```text
test transient_contents_stay_in_the_pass ... FAILED
metal/tests/lifecycle.rs:287:18
called `Option::unwrap()` on a `None` value
test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

Both copies had 246 passes, one failure and five ignored overall.
I stopped that run after the comparison as painter started. The final
line was `KeyboardInterrupt`. The correction sets two test workers
on both builds, as also observed by resources. The test still searches
for the same output prefix. No tests are filtered from the main suite.
A second clean clone of 2783d68154 started with new caches and an
explicit Rust source path.

### Fixed and generated observations

The new fragment driver retains every previous expression including
duplicates. Its added multiset contains 120 extent, 256 attachment,
1,152 presentation and 60 acquisition cases. These are reproductions
of the audit's input families. The reviewer did not provide a file
for a bytewise comparison. Format names, ordering and discriminants
are checked against the pinned device declaration. Both widths and
heights are tested above 2^32 independently. The independent view
sample and the ten deliberate view faults have unchanged inputs.

The surface, slot and action implementation samples used the commands
below with an isolated target in each copy. The arguments to the
function are the implementation suffix, fast replay and fallback.

```sh
sweep_metal_surface() {
    kmutate "gm_$1.lsrk" --root .. --jobs 2 --seed 1 --max 40 \
      --fast 'source "$LANE_ROOT/lane-env.sh"; export CARGO_TARGET_DIR="$KMUTATE_ROOT/work"; cd surfaces; ./check.sh fast-'"$2" \
      --run 'source "$LANE_ROOT/lane-env.sh"; export CARGO_TARGET_DIR="$KMUTATE_ROOT/work"; cd surfaces; ./check.sh '"$3" \
      --out "$TMPDIR/$1.tsv"
}
sweep_metal_surface surfaces replay replay
sweep_metal_surface surface_slots slots slots-bounds
sweep_metal_surface surface_actions actions actions-quick
```

The three unchanged copies passed before seeding. Fast refusals were
40, 37 and 40. Only three slot candidates reached the second stage.
The invalid head loan failed there. The source guard and record-only
listening flag reached the survivor table. The new source-2 case
failed the tightened guard in a targeted replay. The listening change
passed all 12 tests, as expected from the tag dispatch. Earlier
line-98 equivalence notes refer to the old slot source. The same
statement is now at line 92. The older head and queue controls
remain covered. The raw TSV measures the original sample and the
added boundary case is accounted for separately. The current input
hash covers the added case and its targeted rerun. No historical
driver hash can replace a changed driver. The 34 lane-specific
surface changes used the same fixed Wasm replay through
`oracle.audit.seeded`, stopping on the first failed case for each.

### Allocations and Lean checks

Replacing a single-row arena with a direct projection removes the
only two allocation refusals in the group implementation. Neither
new path stores a reference across the executor lock. The slot
module now imports the shared key resolver without the arena read
or write. The reservation error texts moved to K. A workspace check
with a nonexistent Rust root built all four K modules.

With the current resource provider, rebuilding the earlier slot and
action consumers gave 289/373 and 328/434 approved sites. The new
consumers gave 142/226 and 183/289. The slot delta is 147 approved
sites removed with the arena import. The action delta includes two
new approved sites. Both residual counts stayed constant with the
same providers. The old provider accounts for the difference from
the earlier report. The merged graph includes 46 modules, 50 shared
records, 299 exports and 944 approved sites of 1,570 on both native
and Wasm. The repository gate passed all 22 budget tests, issue
format and 2,475 references across 74,411 files.

### Same Cargo artifact path in the first two-worker run

Both ordinary Metal and painter suites passed in the second clean
checkout. The two live commands both reported an event failure.
The first counted eight threads becoming thirteen and the second
counted nine becoming thirteen. Both recorded zero weak-probe failures.
Cargo put the same `pacing-2565d2649c1de9e7` executable on both command
lines. The second command reported a 0.29 second build without a Metal
compile. Inspecting the final executable with nm found zero K surface
definitions. The comparison is invalid and excluded from the counts.
A known joined executable from the prior pass had 50 definitions.

Commit 060965904f gives the stock workspace its own target directory.
The stock and joined detach and live probes each retain the symbols
found in the actual executable and its SHA-256. Identical live hashes
fail. A third clean checkout started with no prior build or K cache.

### Paired live check after correcting the test worker count

The joined run completed with zero failures. The stock control also finished with zero failures. The two deliberately faulty event cases were refused on both builds.

Stock ran at one-minute load averages of 76.0 at the start and 78.6 at the end.

```text
cycles lost device: 200; threads 9 after the first, 9 at the end; device bytes 2768896, 2768896
teardown a device lost at once: 200 cycles; threads back to the first cycle's 7 after 5.277636709s
pacing: 0 failures
```

Joined ran at one-minute load averages of 78.6 at the start and 102.9 at the end.

```text
cycles lost device: 200; threads 7 after the first, 9 at the end; device bytes 2768896, 2768896
teardown a device lost at once: 200 cycles; threads back to the first cycle's 5 after 5.255932583s
pacing: 0 failures
```

The stop request sequence still signals the link, enables the timeout,
waits up to STOP_WAIT and settles the reported state. The native owner
joins on a reported detach or a finished thread. The event test samples
the entire process with ps, including system workers. Its weak-object
probe observes a narrower set of resources. The two-second weak probe
can pass while total thread counts remain high. The runs were sequential
on a shared machine. They cannot identify the extra threads from the
audit or establish a load-independent fix.

The second clean run used two libtest workers on both sides.
The stock and joined held tests passed. Discarding the held result
after the K call failed with `held width differs`. The detached-link
unit test passed on both, including the original 20 iterations. The
ordinary joined suites passed 247 Metal cases with five ignored and
60 painter cases with seven ignored. The conversion measurement and
snapshot probe each passed separately. The source inventory rejected
45 direct substitutions. The build preflight rejected all 48 replaced
answers. All 12 early returns and three other wrong answers failed
their target cases.
