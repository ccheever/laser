# View port observations

The initial pixel trial uses the render fixtures plus saturation cases
and a seeded sample. Keep the product and half in f32, then widen to use
the available signed saturating conversion. The three arms agreed.
For the baseline compare the same pixel inputs in alternating paired
release runs, check equal sums and report process peak RSS. Timing
includes the generated binding. No shipping decision follows.

The baseline in bench.csv alternates two million conversions per
sample. Extract the exact closure in view.rs, substitute its scale
parameter and time with black_box. An earlier trial charged Rust
for a fresh View on each call and is excluded. The isolated formula
was faster in Rust. Peak RSS includes the process launcher and runtime.

The around cursor records an effect before yielding. Original Rust
Clock runs provide complete event traces, including refusal on either
hook, initial and mid-batch pause, and rollback inside the after hook.
The first replay failed 9 of 14 tests because the driver counted a
second same-tick rig request as a second step. It now distinguishes
request from effect. History supplies the pause-adjusted count.

Audit reads the unchanged game/store statistics helpers from the
World join. An isolated copy of the exact Rust method, taking a
synthetic column from the original store, tests 85 edges including
saturation. Three mutants in gc_camera_new survived a status-only
comparison. A destination sentinel now checks assignment and refusal.

The rig trial uses inline motion words for closed games, with typed
calls for the step and reframe projections. The camera trace compares
current, visible predecessor, motion and refusal at every command.
The replay keeps distinct attachment and presentation stamps and
checks the step clock across restore. The join keeps nested geometry, flags and tags together. Update 4
supports shared flat numeric records, including floats.

The immutable overlay path stages ordered declarations then departures
through the shared Looks provider. It reserves release capacity before
publishing. The K retry path drains rejected claims and then clears
prior rows. A failed Rust comparison can expose a partial overlay
until retry. The portable specialization instead keeps the last
committed rows until retry and never rolls back the camera that
finished before apply. Tests check the completed camera, one step,
post-retry rows and the report, not arbitrary mid-comparison visibility.

## Build and provider boundaries

On 335a4d45 the standalone library verified on native64 and wasm32
with 464 of 798 sites approved and 334 residual checks on each.
These include the provider closure. Native retains 175 overflow,
158 bounds and one slice-tail check at run time. The previous
9d7587d8 result was 440 of 767 sites with 327 remaining. At
74a884c05 the lead join had duplicate gc_twin_present declarations.
The merge through 549c1a092f resolves this. Both dense programs now
participate in the integrated library. The lead join checked 211
sources with zero diagnostics after adding the three Views files.

The standalone prelude selects
the frame record and decision from History's control.lsrk, the same
source the root includes. I removed the preliminary local copy of that
predicate. No new external vendoring was necessary. The shared join
supplies Data UTF-8 checking and World's vendor copy of Store statistics
and the owner files in Looks. Geometric data use the frozen float
records. There is no platform transcendental call or host math helper.

A closed rig stores its tag and motion inline. An anchor uses offsets
in two caller loans and a monotonically issued revision. No callback,
address or slice is retained. The geometry defaults, comparisons and
bit conversions are local K. A detached proof clone copies slots, holes
and the visible log through Looks. The proof fixture uses the Rust
game's dark setting to vary the declared token, then computes the
mismatch by comparing stores. It checks interruption, invocation counts
and committed serial. The full frame transaction with settings, pending
breaks, fault hooks and scope dependencies needs the combined providers.
Frames now implements turns, dependency banks and publication for
immutable tokens. Its scope record lacks the live LookRows and bake
loans carried by Sim. A proof preserving the producer's clone and
partial comparison semantics still needs that typed storage.

A generic Rig can hold an arbitrarily large graph. Its Any downcast,
custom clone, destructor and live game reads have no representation in
the inline specialization. Mutable Eq can observe side effects on the
producer, for example overlay_retry's shared step counter and panic.
The current Looks contract admits immutable retained tokens. Full
parity for those traits needs producer-specific K bodies and recovery
during comparison. The adapter retains the live generic storage, Rust
panics and original game invocation. The standalone replay represents
the interruption as explicit cancellation after the camera commits.
It checks the retried added count and two total steps. A case that
looks at partially applied rows inside a failing comparison is outside
this evidence.

## How to read the evidence

One vector can hold an entire ordered trace. The rig helpers in the
original tests run under both TAPED constants. In standalone replay they share a K
scheduler because a no-op hook always continues. In the Rust adapter
the taped path enters advance_around and the untaped path retains
the original advance_views and advance_body. Both use the K view
decisions. Other traces refuse
before or after a tick. The projection checks compare exact x bits and
motion, the visible predecessor and failure code. They do not compare
every pose component at every tick. The edited-world fixture skips the
first hundred zero-target motion updates, then exercises the state
transition to a new generation. Save equality and reused entity ids in
that probe are provider inputs. Integration exercises the real saves.
The Rust recorder inserts observations in copies of the original
rollback and Chase fixtures. The assertions remain. The adapter never
loads these instrumented copies.

The private rig and present modules run in the default Cargo tests.
The presentation cases all enter the K scheduler, while reset,
conflict, repacking and interrupted transaction effects stay with the
Rust provider. They have no independent standalone full-frame oracle.
In render, independent Chase and id inputs accompany the pixel rows.
The combined tests also exercise camera precedence in Orbit.
The integrated archive joins the unmodified Tree provider to cover
the pose propagation in the world-only render cases. A second driver
calls each original render body in its own process with observation
enabled. Only successful calls at the generated native boundary set
bits. The driver requires at least one per case. The receipt matches
its case names against Cargo's passed render tests.

## Generated inputs and guard coverage

The silent findings listed Pose in game/core. The Views join has no
unresolved calls, duplicate names, Slice[i64] or unguarded dynamic
byte comparisons. For save equality the lengths match before a byte loop.
Anchor lookup validates the table, total used, offset and remaining
range before comparing a dynamic name. One-bit changes, prefixes,
empty names, invalid UTF-8 and truncated inputs exercise the guards.
A seeded corpus also compares one million inputs per byte operation
with Rust, including maximum and short output loans. The wasm replay
and production library use the default stack.
Neither the replay nor the adapter imports platform transcendental
functions or uses a Rust serde implementation.

The original column replay now checks ordered findings as well as
scalar decisions. The adapter lends at most 256 columns at once and
keeps input order across loans. The portable batch form reserves two
possible results per column. The live cursor holds a pending result
when the same column yields both findings. The refusal probes cover incomplete rows and insufficient
output. The proof name formatter checks the schema name before copying,
or emits the sixteen hexadecimal digits with prefix. The view visit
machine skips ready preparation and orders the callback, finish and
apply under the original guard. The original host effects cannot be
fully replaced until Frames owns a live transaction and games supply
typed rig and look storage. See the two small probes in repro/.
The integrated transfer lends chunks of 65,536 bytes to K and checks
the unmatched tail. Anchor pages hold up to 256 rows and 65,536
bytes. A longer name is split at UTF-8 scalar boundaries. The query
is advanced over the same cuts and must finish at the final page.
This avoids narrowing the total input length and preserves insertion
order for duplicate names. A simulation using 513 ordinary rows,
duplicates and multi-page names checks the same exact locations in
both builds. A physical 4 GiB allocation was not tested.

The column recorder carries page rows, live rows, allocated pages and
row width as low and high words. The previous projection could alias
a 64-bit page count to 512 or live rows to zero. Five extra Rust rows
exercise these cases, including a product at the largest representable
multiple of four. K checks the high limbs and carry before multiplying.
Invalid storage takes priority over overflow and the overflow check
runs only where Rust consults occupancy. The two paths that skip it
each have a scalar and batched test.

The multi-error lens vectors compare fov before near and both before
the two shift fields. The sidecar traces simultaneously supply a
different view, a foreign source history and a future checkpoint.
Transfer also tests a stale configuration with unequal save bytes.
The Rust recorder now matches the complete public refusal messages.
The debug accessor gc_sim_presented now uses gc_frames_since on
a raw revision and a stale flag. The adapter probe requires a nonzero
revision and replay checks both stale states. The packed replay retains a
thirteen-word key fixture. The integrated comparison now takes the
generated key record and an Arc identity bit. Geometry, settings
and revision comparisons run in K.

The earlier seven alternating pairs on 335a4d45 measured
6.816 ms in Rust and 12.134 ms through the generated binding for
two million conversions at the median. Both median peak process
RSS readings were 12,288 KiB. Every paired checksum matched. The
machine was shared. This measures a pixel conversion through the
binding and provides no estimate of frame time.

## Failures found and addressed

* The first standalone Rust links reported E0463 for exact_game_core
  and a missing CARGO_PKG_NAME in derive expansion. The recorder now
  uses Cargo's dependency directories and sets the package environment.
* Two initial Cargo runs ended with `558 passed; 1 failed; 17 ignored`
  in suite. The registration check reported `Bun 1.3.14 is older than
  the pinned Bun 1.4.5`. The harness now checks BUN, the documented
  versioned installation and PATH in order, then validates the pin. No registration check or test was removed.
* The first full wasm replay build gave `wasm32 Lean certify gate
  failed (1294/1866 sites Lean-certified)` in overlay, resize and proof.
  Explicit loop counters passed the gate. Multi-parameter edit modes
  also required repeating edit for each writable slice.
* Adding the original wrong-view input found `118/120 passed` with
  failures boundary_0 and boundary_3. The fixture had changed only the
  outer view id, leaving the snapshot id from construction. Constructing
  a fresh view with the input id fixed both routes.
* Early K builds refused imported f32 fields. Update 4 supports
  flat numeric records. Views still joins nested tagged state.
  Editing a nested field directly is refused with LSR1003. The join
  and explicit copy, edit and commit pattern avoid both limits.

* Widening the column count exposed `wasm-ld-18: ... undefined symbol:
  __multi3` for the MAX divided by pages guard. Splitting the product
  into limbs restored the freestanding link. The initial local probe
  also rejected an elif spelling. The corrected branch uses an else.
* The first integrated check after merging Tree ended with
  `missing gc_tree_propagate` and exit 42 from the probe. The new
  provider calls that planner from within gc_tree_tick. Tracking the
  actual tick and break entry points now verifies both calls.

* The auditor's signed-zero vector first failed all three native arms.
  It passes with a strict positive extent test. A checked ordinal
  increment traps on the newly covered wrap. The overlay's mixed
  13-row case passed native parity but the initial wasm build reported
  `Lean cutpoint check failed` in `test_gc_views_overlay_runs`.
  Explicit counters restored the proof without removing a check.

## Mutation evidence and run layout

[The sample](oracle/sample.tsv) includes the twelve joined implementations and three native owners.
[The pin table](oracle/mutation-pins.tsv) records the source digest,
compiler and counts for each implementation. Retain the previous
sample when its source, K fixture and vectors are unchanged.
Set TMPDIR to an empty scratch directory and run the following in
Views. The advance run seeds all 149 possible faults. Other files use
up to 40 faults each. The command assembles the copy with the original
sibling providers and runs the corresponding replay against committed
data. Compiler refusals can count with kmutate.

```bash
source oracle/mutate.sh pixels.lsrk lens.lsrk audit.lsrk around.lsrk
source oracle/mutate.sh policy.lsrk view.lsrk rig.lsrk presentation.lsrk overlay.lsrk
source oracle/mutate.sh live.lsrk anchors.lsrk effects.lsrk
source oracle/mutate.sh layer.lsrk snapshot.lsrk scene.lsrk
```

The cursor tests observe the last flag on a refused hook, old flags at
initialization and reader and pause masks. The policy tests cover all
eight combinations of each attachment, display and predecessor decision.
The wider sample exposed missing single-field comparisons in the
quaternion and cache key. The updated tests change one field at a time
and check a cut, future restore clocks and the unchanged reframe result.
The overlay tests exercise out-of-order declarations and exact and short
loans. A refusal must preserve the order, serial and report. Passing the
original loans again must succeed.

The repeated sample found two more rig changes. Replacing the
shift disjunction by a conjunction missed a lone changed axis.
The comparison test now changes each shift independently, both
together and neither. Negating a decoded Boolean on both sides
preserved key equality. The live key test now observes all five
decoded settings directly. Six additional named faults check these
comparisons on all four execution paths.

The retained 9d7587d8 samples refused 435 of 439 changes without timeouts.
All 149 advance mutations and all 40 each in audit, lens, policy,
presentation, rig and view were refused. The four equivalent changes
are the integer conversion of signed zero, rejection with no space
for a channel header and two ways to copy zero log words.

The normal replay also generates single-fault copies of K functions
and the callers between each copy and an existing test. Each unaltered
test must pass and its altered copy must return false. A build error
or trap fails the check. The checked-add mutation is separately tested
because it traps at the maximum ordinal. See [the audit response](AUDIT-RESPONSE.md)
for the signed-zero reproduction and the integrated skip checks.

## Earlier clean checkout runs

The first successful isolated run used a clean archive at b6994af6f
and a fresh Cargo target without lane variables. All 157 checks passed
on optimized native, ASan/UBSan, Pilot and wasm32. The cache contained
only registry packages selected by the scratch workspace. Projecting
the workspace leaves unused workspace dependency warnings. The two
root manifests and the Cargo test sources remain byte-identical.
The archive's Views file hashes matched before and after the run.

A previous archive at 7b5ffab69 ran 104 regular checks and 57 named
faults. The shared ledger at 3b5476346 stopped at Delivery's compiler
pin after update 4. At 74a884c05 the ledger passed with individual
receipts. The lead join stopped separately on the World declaration
collision described above.

The latest recording has 829 Rust vectors, including 425 lens cases,
85 audit rows, five overflow cases, 26 rig traces and 13 safe extents.
The release workspace checks multiplication overflow. At the two
overflowing products the original Store and copy_audit produced
`attempt to multiply with overflow`. The control product at u64::MAX
returned normally. So did both cases where copy_audit skipped occupancy.
The three extent additions isolate the left-to-right f32 rounding order.
A separate generated suite compares one million inputs per byte
operation and checks stored anchor coordinates by NaN class or exact
bits as appropriate.

At f9a68d96a the isolated Core run passed 887 cases with 19 ignored
and Camera passed all 147. The registration check used the versioned
Bun installation with no override. The subsequent render driver
stopped with `KeyError: 'filenames'` on a Cargo compiler-message
for the unused Rust Scopes::since. Both library readers now select
compiler-artifact messages. Reusing the exact message stream and
libraries from the failed run produced 15 distinct render traces.
The following check started from a fresh archive with the fix.

The complete check at dc32b499e passed with BUN, LANE and LANE_ROOT
unset and a fresh Cargo target. All 108 ordinary checks and 64 named
faults passed on native, sanitized native, Pilot and wasm32. The
combined archive approved 1,965 of 3,431 sites with 1,466 remaining
runtime checks. The baseline recorded all 30 native locations.
All 27 whole-entry skips and five individual skips failed by behavior.
The original Rust tests passed 887 Core cases with 19 ignored and
147 Camera cases with none ignored. All 15 render cases returned
from K, three through Tree alone. The Views checkout hashes matched
before and after the check. The K-only joined source, library,
binding and wasm each matched the clean build byte for byte.
Later checks supersede that receipt.

## Compiler 335a4d45

Before editing, the merged clean build verified 440/767 sites per
target and 2,177/3,829 in the combined library. The four execution
paths passed 172 checks. The reference corpus matched. Integration
failed at probe.rs:266 with E0308, expected bool, found integer.
The Tree report parameter changed to a boolean. Supplying false for
the original zero kept both Tree checks and restored the 32 negative
probes in that build. The failed run continued after the compile
error because it had been invoked in a conditional subshell. It
then reported a missing probe and an evidence assertion. It produced
no receipt. Subsequent isolated checks run with fail-fast behavior.

The new compiler permits typed public records nested inside public
records, numeric row slices and edits at module boundaries. The
production join follows PLAN for private helpers and tagged types.
The separate import graph exercises the same anchor code with the
generated GcRect provider, an edited page, a row and a byte loan.
A record with boolean fields travels singly. Local numeric rows
also work as fixed arrays in the joined replay.

In view.rs, GcViewsTimeline now carries all three clocks and validity
bits, motion, pending cut and collapse. GcViewsKey and GcRigTick
replace the live Rust tuple and packed input arrays. The producer
receives a staged projection. A refused lens or a panic leaves the
committed key intact. K also controls page space, first-match lookup,
continued names and row payloads. Rust supplies backing allocations
and Arc identity. These choices do not close the open RigSlot or
the producer's equality, downcast and release operations.

In sim/presentation.rs, GcViewsColumn rows feed a K cursor that builds
each finding and retains a pending sparse payload across calls. K
controls proof selection, fault-bit extraction, storage checks, break
capture order and step decisions. The live typed clone, look rows,
pending breaks, callbacks and comparison remain with the provider.
Neither partial row was promoted. See [the requests](NOTES.md).

The new generated corpus compares eleven entries on one million cases
each. It calls the original Rust lens and pixel methods and the exact
private rig_tick method on a fixture with size and safe_area. Live
projection checks the retained values and action on a repeated tick.
The seeded stream injects both zero signs, infinities, NaNs, signed
subnormals and arbitrary words independently in each float position.
All non-NaN floats use bit equality. Anchor conversion canonicalizes
NaNs, compared by class under R4. Earlier fixed Rust vectors are
unchanged. No physical 4 GiB allocation or macOS arm64 run was made.

A first combined test build found LSR0102, duplicate function
test_gc_views_proof_sequence. The two isolated suites now have
distinct names. The isolated Rust geometry fixture initially lacked
the Rect import (E0422). One subsequent replay passed 185/186 tests.
The named deletion of the 65,536-byte guard caused checked subtraction
to trap before returning the wrong status. An occupied-page control
now checks that oversize has priority over rollover before exercising
the original empty-page cases. All existing cases and fault copies
remain. The independent replay passed 186/186 on all four paths.

The first anchor sample missed a deleted byte cap and an inclusive
cap. After adding exact and just-over size controls a second sample
exposed a strict row bound at 256. The final replay includes 255,
256 and 257 rows, exact and excessive name lengths and u32::MAX.
All 40 sampled changes in each of live, anchors and effects were
refused on 335a4d45 without timeouts. Including the nine retained
files, 555 of 559 were refused. The four equivalent survivors are
in [mutation-survivors.tsv](mutation-survivors.tsv). That file also
explains the independent A7 change outside the sample.

## Clean check on 335a4d45

A Git export of c50e24f9d9 ran the full check with a fresh Cargo
target and BUN, LANE and LANE_ROOT unset. Source hashes matched
before and after. The no-Rust build produced identical joined K,
native library, binding and wasm. The compiler and Lean checker
digests matched throughout. Separate negative runs refused a stale
inherited compiler revision and each substituted executable. The
combined library approved 2,429 of 4,306 sites with 1,877 residual.

[The receipt](evidence.json) covers the 829 Rust vectors, 119 regular
checks and 67 named faults on all four paths, the separate imported
anchor test and 11 million generated comparisons. All 30 call sites
returned from K. Both Rust extent substitutions, all 27 entry skips
and all five individual site skips were refused. Core passed 887
tests in ten suites with 19 ignored. Camera passed 147 tests in
fourteen suites with none ignored. All 15 render cases reached K,
three through Tree alone. The projected workspace warns about
unused dependencies. The overlay leaves the original Revision
import and Scopes::since unused.

The final edits after export add mutation records, documentation
and cross-references from replayed test rows. Regenerating the
receipt with that ledger and the isolated outputs matched byte
for byte. The 166-row shared ledger accepted the Views receipt
with --groups --newlines. The repository npm run check passed.

## Shared look providers on 3214567e

The integrated overlay previously delegated publication and report
construction to Looks::apply. A native GcViewsLayer now retains
slot births, scalar values, previous claims and order across calls.
The Rust index still projects the borrowed API and supplies stable
identities. Its epoch advances before preparing each view key.
Physical slot numbers alone would alias a newly inserted key after
removal. The imported replay exercises this by failing a clone,
retiring the old row and publishing a new key at a different birth.
A retained scalar is compared before replacement by gc_decl_prepare.
This calls gc_look_same and acquires the necessary claims, so a
second independent stage would leak a redundant claim.

The detached proof used to clone all the erased values in Rust. It
now lends occupied scalar boxes in storage order to GcViewsSnapshot.
The source projection owns one claim. gc_box_clone takes a second.
A failed clone still leaves its source on the K cleanup stack.
gc_box_clear retires each claim. If a destructor consumes a box and
then fails, the cursor moves past it. Trace exhaustion leaves the
box live. A retry can never release a consumed claim again.

The public-API game uses the same Token definition with both crates.
A 1,024-frame generated stream compares reports, serials, ordered
instance owners, current and previous values and present_all outcomes.
This is the closed u32 producer. Other Rust game types, including
private tuple types without projections, still use their own equality,
clone and drop bodies. Those calls, the open rig, the physical Rust
index, the typed frames and the log prevent either row from becoming
complete. See [the lead requests](NOTES.md).

A first import attempt used symlinks and failed with "expected a
unique sibling file for declaration.lsrk". The sibling tests now
stage unchanged providers in scratch. The owner builder projects
those same bodies with Core's shared.internal for the one-file ABI.
The proof fixture initially gave LSR0002 on the reserved names fail
and out. The first layer mutation sample missed three changes to the
guard for retaining a plan. The compiler also changed during the
sample. A successful declaration now saves the hint only after
handling the failure exits. The replay covers slot reuse explicitly.
A fresh layer sample refused all forty changes.

The first proof sample accepted seven changes. In particular it
did not detect a new acquisition after failed allocation, lost
cleanup state after a failed clone, or a stack pop on a full trace.
The revised tests check the initial latch without configuration,
try another acquisition after a failure, and retry retirement.
[Provider fault tests](oracle/snapshot_faults.py) build isolated
copies of the tested owner with constrained arenas or a bad lookup
result. They distinguish wrong claim counts from wrong look IDs.

On 3214567e the final owner samples each refused 40 of 40 mutations
without timeouts. Neither shared providers nor previously sampled K
implementations changed in this pass. The combined sample refused
635 of 639 mutations. [Four equivalent changes](mutation-survivors.tsv)
remain from the earlier samples. The separate A7 analysis is outside
this total.

The 229-source Core join checked with zero diagnostics. The standalone
build without Rust matched ten files from the clean run byte for byte,
including the two owner archives, their bindings and the projected
sources. The standalone library verified on native64 and wasm32 with
475 of 812 sites approved and 337 residual. The native integration
approved 2,500 of 4,448 sites with 1,948 residual.

The four-way check passed 186 tests, including 67 named faults, on
829 fixed vectors. Separate import graphs passed one anchor test,
four overlay tests and eight proof tests on all four execution
paths. The eleven generated operations each matched one million
Rust cases with the R4 NaN rule described above.

[The current baseline](bench.csv) on the shared machine measured
12.279 ms in Rust and 17.423 ms through K at the median of seven
pairs of two million pixel conversions. Both median peak process
RSS readings were 12,288 KiB. All checksums agreed. The range was
6.341–18.425 ms for Rust and 11.164–35.651 ms for K.

## Integrated check on 3214567e

The full check ran from a clean Git export of 6702669187 with a fresh
Cargo target and BUN, LANE and LANE_ROOT unset. Source hashes matched
before and after. The pinned compiler and Lean checker were unchanged.
After test-only changes at ddb76cd0dd, both owner graphs ran again
from a fresh export. Regenerating the receipt with those graph outputs
and the unchanged outputs of the full run changed only the two proof
test counts, from three to eight. No integrated source or provider
changed between the runs.

Core passed 887 cases across ten suites with 19 ignored. Camera
passed 147 across fourteen suites with none ignored. All 15 render
traces reached K. Three depended only on Tree. The projected workspace
warns about unused dependencies and Scopes::since. Both sides of the
generated game produced identical traces for 1,024 frames. All 34
native sites returned. The gate rejected 31 entry skips, five single
site skips, four corrupted results and two substitutions of Rust for
the safe extent expression. The 166-row Core ledger accepted the
individual receipt with --groups --newlines. npm run check passed.

## Instance keys, typed reads and callbacks through 03cc742837

The retained key table in [GcViewsLayer](layer.lsrk) is separate
from values and private to a view. An instance can declare more than
one look. gc_instance_intern retains identical bytes in a scope and
gc_instance_order sorts by scope then bytes. The table breaks ties
by look id. It reuses the birth on the second declaration and drops
the extra claim. Omission releases the old claim during finish.
Compaction changes byte offsets, so each projection resolves the
current cell. The public Rc owns a copy. Reading an ordered ordinal
uses gc_owner_ordered_ordinal over the resolved bytes. The channel,
length word and ordinal enter as a single canonical key. Entity
rows use the existing birth projection. Sorted insertion and removal
are linear in the directory size. The adapter still owns the original
Run writer, borrowed index, logs and public references.

The typed read uses gc_look_typed on the committed slots in the
same view. A previous value is visible only on a change in the
current serial. The tests distinguish type absence from an empty
committed box, which must fail even on a type miss. The live binding
can construct a concrete value for the Token and for the explicitly
bound resize Overlay. Other types can capture arbitrary state, so
the game still provides their clone, comparison and release.

The private Scene declares its type inside view_resize.rs. The
additional [probe](oracle/adapter/resize.rs) includes that file and
registers its constructor and word conversion with the real Sim.
This lets the probe call the original check(false) and check(true)
with the original arguments. The ordinary suite still runs the
original module separately without this explicit binding. The
registered game uses gc_calls_view and gc_calls_present under tag 4.
Only a successful resize publishes the numeric instance at key zero
and the identity camera. Three consecutive resizes also check the
height against 12.0 by f32 bits. The Scene present body has no world
declarations. Both live and detached present use its binding. A
general Calls table and the active Field state are still missing
from the Views boundary. See [the requests](NOTES.md).

### Findings during integration

* The first transitive key import needed GcPayload (LSR0203).
  Unused imports of GcQueuedArgs and gc_calls_new in the initial
  view-only graph gave LSR0202. Native code uses the lead's
  visibility projection once per dependency.
* The first key test passed all three native arms, then wasm reported
  a Lean cutpoint failure for the instance method. Explicit counters
  made the proof pass. The native Scene export rejected a record
  initialized by gc_resize_empty. A one-entry arena now stores the
  same record and tests cover refusal on a constrained arena.
* The joined native adapter initially reported LSR0102 for
  gd_describe. The new shared argument codec needs Game Data's
  wire reader. The combined build now calls the lead's
  base.wire_provider.source with the existing reader and codec.
* An exploratory Rust compile used the wrong dependency directory.
  Cargo's build messages identify the actual artifacts. The first
  tracking wrapper inserted the finish substitution in the following
  binding (E0425 on arg_report). The patcher now stops at the checked
  status return inside each method. The site bits for repeated
  calls are compact so they cannot collide with replacement bits.
* The initial key sweep missed a no-op drain, a stale claim leak
  and a successful return on failed order allocation. The added
  tests drain an empty owner, inspect the pool after compaction and
  constrain the retained order. The first Scene sample missed two
  allocation status changes and three changes to the empty present
  configuration. Both callback methods now use one tag and the
  failed allocation test requires status 4 and unmodified output.

The final Scene sample rejected 37 of 40 changes. The other three
change the game limit, the row arena capacity or the seen arena
capacity. Tag 4 has zero rows and never touches those capacities.
The [survivor table](mutation-survivors.tsv) records the affected
lines and preconditions. These results cover the explicitly registered
game. No equivalence is inferred for the Field game or an open game.

The revised layer sample rejected 40 of 40 mutations. Neither
sweep timed out. The current [per-file samples](oracle/sample.tsv)
replace the earlier layer rows, add Scene and retain every other
implementation unchanged. Of 679 seeded mutations, 672 were refused
and seven are equivalent under the documented contracts. The separate
A7 explanation is outside the seeded sample. The per-file source
hashes, counts and all seven survivor records were checked.

The first view-only integration passed 887 Core tests with 19
ignored and 147 Camera tests with none ignored. Its receipt generator
detected that the adapter contract had since grown from 35 to 36
entries. The entry-list assertion failed as intended. Running the
generator from the matching 6db46aa685 export on those same results
succeeded. The final check uses a fresh export and target for all
steps. The earlier outputs contribute no counts to that check.

The K-only build with RUST_TREE unset matched all thirteen artifacts
of the clean build at 98adbbd1a2. These comprise the flat K source,
native library, Rust binding, wasm binary and each of the three
owner sources, libraries and bindings. The 243-source aggregate at
03cc742837 with the Views changes checked with zero diagnostics.
The repository npm run check also passed.

## Clean check at 98adbbd1a2

The isolated Git export passed with the compiler and Lean checker
pinned at 3214567e. The source hashes matched before and after.
The 166-row Core ledger accepted the individual receipt with
--groups --newlines. Only documentation and mutation records
changed after export, before copying the generated evidence.

The flat library retained 475 of 812 approvals on each target.
The native integrated library approved 2,598 of 4,603 sites with
2,005 residual. All 829 vectors, 186 tests on each execution path,
the separate 1/7/8/3 anchor, layer, proof and Scene tests and
eleven million generated comparisons passed. The 1,024 generated
frames matched byte for byte. All 39 sites returned. The refusal
probes caught 36 entry skips, five individual site skips, nine
corrupted results and both Rust extent substitutions.

The clean run passed 887 Core cases in ten suites with 19 ignored
and 147 Camera cases in fourteen suites with none ignored. All 15
render cases reached K, three through Tree alone. The projected
workspace still warns about unused dependencies and Scopes::since.
The K-only build and these tests establish the operations listed
in coverage.csv. Neither partial source is promoted.

## Audit follow-up on 3214567e

The [review response](AUDIT-RESPONSE.md) covers F1 and G1 through
G3. The first new long advance case exposed a replay budget issue.
An admitted step can leave the clock unchanged and produce neither
a tick nor an after-hook event. Allowing one more cursor transition
lets replay reach Done while preserving the original event checks.
After that correction M16 still failed two groups and the clean
cursor passed all fifteen. The named test also runs on wasm32.

For the retained mutation results I reconstructed each unmutated
test program from the revision committing its sample. I checked
the implementation digest and every sample row against the current
pin and sample tables. The reconstruction used the prelude in that
revision's mutate.sh, then the assembly stages in mutant.sh through
test.lsrk and the local sibling copies. The three owner fixtures
carry all their inputs in the programs. Their separate vector input
is empty. Reassembling the new advance run in the same way yielded
the exact 58,315 bytes of the direct control. See the [input
hashes](oracle/mutation-inputs.tsv). The retained rows describe
historical inputs. Only the advance sweep ran again.

### Negative controls

In an auxiliary run with the direct decision assertions removed,
four zero defaults still passed. The small scene had no findings,
resetting an interrupted overlay was unnecessary on ordinary calls,
and both default tree requests meant Done. The probe now changes
only registered native calls and confines direct assertions to the
baseline. I forced an overflow refusal in the audit cursor, reset
on every recovery and an invalid operation in each Tree request.
The second control for every entry changes its result after the
native operation, retaining owner or cursor edits. A separate
process for each fault must observe a behavioral failure. The
normal test suites have the fault switches disabled.

I rebuilt the exact review pixel seed through the adapter path
before automating it. The old check reached the expected error
`RuntimeError: ('gc_views_pixels', 0, ...)`. The built-in fault
now requires a successful instrumented probe at mask zero followed
by `accepted skip gc_views_pixels`. No incidental failure counts.
See [discard.py](oracle/adapter/discard.py).

### Boundaries

The stock Cargo workspace explicitly enables overflow checks in
release and uses checked development arithmetic. The copy-audit
occupancy refusal follows those settings, including the short
circuit when no occupancy is required. Neither profile uses
wrapping occupancy multiplication. The ordinal increment wraps
explicitly in both. The wasm Lens comparison varies debug assertions
while keeping overflow checks enabled. Rust supplies the target
panic payload for a reason selected in K.

The 64 KiB anchor and save loans avoid aggregate u32 narrowing.
The newer layer owner has a separate bound. Its generated r#instance
binding rejects a single input or output over i32::MAX bytes and
the shared pool addresses at most u32::MAX bytes in total. I found
this in the generated binding and provider source. No physical
multi-GiB test was run. The [provider request](NOTES.md) describes
why separate chunk identities would violate owner order. The
slot and detached-scope probes still fail at line 4 and at LSR0106
on line 16 respectively. Both source rows remain partial.

## Final clean check at 2c0d7d4765

On compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 the final
Git export and the earlier ba91203d83 export both finished with
identical before and after source hashes within each checkout.
The final [receipt](evidence.json) comes from the stronger controls.
I compared the multiset of case names and dispositions between
runs. There were no differences. Core passed 887 cases across ten
suites with 19 ignored. Camera passed 147 across fourteen suites
with none ignored. All 15 render bodies matched their traces,
including three using only Tree. The unused workspace dependencies
and unused Scopes::since generated warnings.

* The same 835 vectors, 120 regular checks and 68 named faults
  passed on native, ASan/UBSan, Pilot and wasm32. The import
  tests passed 1, 7, 8 and 3 cases for anchors, layer, snapshot
  and Scene respectively on all paths. The original Rust and
  adapted validators agreed on all eight lenses in both wasm modes.
* Each of twelve operations passed one million generated inputs.
  The original and integrated game traces matched for 1,024 frames.
  All 39 sites returned. The baseline, 36 entry skips, five
  single-site skips and 36 post-return changes passed their gates.
  I applied the external pixel substitution again to an export
  of 2167e2b7bb. The regular adapter run observed all 39 sites and
  exited 1 with `accepted skip gc_views_pixels`, even with the
  automated seed enabled.
* Lean approved 475 of 812 sites on each standalone target and
  2,598 of 4,603 in the combined library. The 337 and 2,005
  remaining checks stayed in place. The build with no Rust tree
  supplied matched thirteen artifacts byte for byte. The full
  243-source join checked with no diagnostics. The 166-row ledger
  accepted the individual group receipt with --groups --newlines.
  The repository's npm run check passed.
* Seven alternating pairs of two million pixel conversions had
  identical checksums. The medians in [bench.csv](bench.csv) were
  6.302 ms in Rust and 10.487 ms through the native K binding,
  with median peak RSS of 12,288 KiB each.

## Detached presentation from aa4e82d684

The [scope provider](../shared/proof.lsrk) is imported directly
by [snapshot.lsrk](snapshot.lsrk). The native owner is built with
the lead's visibility projection. The combined join also uses
with_meter to share the published Store counter layout with World.
No local proof layout or copy of the provider was added.

### Lifetime and publication

Before the live run, the adapter traverses the actual physical
Indexed values in clone order, retaining the native sparse map,
key index and holes. A registered one-word Token projects its
current value and any previous box, even when the previous change
is hidden. A slot in the loan carries the actual look ID, birth,
change serial and K claims. The shared snapshot pins those claims.
An unregistered row remains in the typed projection and lends
no word claim. A previous token failure rolls back the current
claim and all earlier snapshot pins. The containing guard releases
the root before clearing the source and cloned boxes on normal
return, mismatch or unwind.

[The argument conversion](oracle/adapter/scopes.rs) lends clocks,
sequence and restart flags, per-group and per-scope state, own
column words and all dependency variants. It preserves outside
and staged outside reads separately. GcProofSnapshot retains those
four-word records and the exact ordered pending entities. Only
the active branch consumes the old world's notification vector.
The proof reads its own cursor in pages of 256 records. The last
page returns the pinned values, notifications, absent settings and
cleared faults. The open driver still needs typed group directories,
staging and game-specific lifetimes. See [NOTES.md](NOTES.md).

### First difference

[The comparison](difference.lsrk) calls gc_looks_first_unlike in
sorted pair order, then in log order, then on the two stores'
metadata. It checks owner bytes, look identity and change serial
before requesting a comparison. The adapter lends the actual u32
for registered scalars and invokes same for open values. K tests
previous visibility independently at the two serials. It requests
the previous words only if both are visible and current values
match. A hidden word never invokes the game's comparison. A key
or value difference keeps the left key, with the right key used
for a right-only tail. The original live PresentReport survives
a successful proof.

During development a test at serial zero exposed a comparison of
the previous word during the current phase. The code now enables
the previous field only in its own comparison phase. The generated
differential checks the owner and previous-value rules over arbitrary
byte tails. Passing a whole Debug report across profiles initially
differed at the development-only outside_read field. It was None
on every frame. The trace now compares all seven common fields
and independently asserts that outside_read is absent.

### Control fixes

The first tracker rejected snapshot_acquire because the method
and receiver were on separate lines. Tracking now identifies the
method token. Changing the temporary acquisition word also became
ineffective once the proof read its retained copy. The post-return
fault now changes the returned claim used to pin the bank.

The first sample accepted two snapshot changes. The initial test
had already attempted a failed pin before its first valid capture.
It also drained the cursor before testing retirement. A separate
test now captures directly into a fresh root and interrupts the
live branch before the first read. The original comparison sample
missed replacing an OR by AND on the minimum record length. Row
width validation masked the change. The new cases supply a short
log entry on each side independently.

The second sweep refused 40/40 changes in each implementation
with zero timeouts. The unchanged historical rows keep their own
pins. Across the sixteen files the sample now totals 719 changes,
712 refusals and seven documented equivalents. No other K file
was swept again.

The shared scratch volume filled during testing. The preliminary
run at 4c42fe7c21 had passed the 189 regular and fault checks when
I stopped that older run to switch to the new fixtures. Its graph
log recorded a clang output failure. The first attempt to export
8c1b440064 also reported no space left. I restarted from a new
Git export. To rule out disk-related false refusals I independently
replayed the early edits overlapping the storage issue. The two
unchanged controls passed. Twenty-three changed programs failed
assertions, including the fresh-capture test. One more removed
the capture call and failed with LSR0202 for an unused import.
The replay included both locations of a repeated comparison.

### Clean verification of 8c1b440064

The clean Git export passed check.sh on Linux x86-64 with compiler
3214567e. The source hashes were unchanged. The [receipt](evidence.json)
records 835 matching vectors and 189 checks on each of optimized
native, ASan/UBSan, Pilot and wasm32. The imported graphs added one
anchor, seven layer, ten snapshot and three Scene cases per path.
All thirteen generated operations matched a million inputs each.
The 1,024 frames matched the original crate byte for byte.

All 42 registered sites returned. The harness rejected 39 entry
skips, five individual site skips and 39 changed results. The
discarded pixel result was caught in a separate build. The stock
substitutions for all 39 entries were checked before compilation.
Core passed 887 cases across ten suites with 19 ignored. Camera
passed 147 across fourteen suites with none ignored. All 15 render
traces reached K. Three reached Tree alone. The 166-row Core ledger
accepted the individual Views receipt.

The standalone build with RUST_TREE unset reproduced all thirteen
artifacts. The 275-source Core join checked with zero diagnostics.
The repository checks passed. The two remaining partial sources
and the scope of the registered games are detailed in [NOTES.md](NOTES.md).

## Held look rows and pending presentation breaks at 9103dc16d5

### View read scope

[The directory](directory.lsrk) uses the lead's held.lsrk with
the Data module staged by oracle/base/shape.py. A loan receives
the registered Style's actual u32. The storage token distinguishes
concrete types even when they name the same authored row. K checks
the listing flag, searches the directory and validates the token.
A failed lookup returns no value. A successful lookup can return all
ones in its low 32 bits. No Data decode runs on this path. Search
work is reported as a delta for the current loan, including a failed
type check. Open values have a typed host index. Their conversion
requires the actual game's Clone operation.

The source of the session is the host's immutable LookRows. A first
reader installs the projection. A view keeps its loan through the
call. The proof and live drivers access the same owner. The native
row input is still used by Frames for invalidation. Static baked
rows have encoded bytes and hashes but no spelling. Reading them
without a session directory still uses the game's codec. The provider
requests in [NOTES.md](NOTES.md) explain both remaining boundaries.

### Ordered breaks

[The owner](pending.lsrk) imports the shared break directory and
the lead's break_ops projection. It combines the old Epochs index
and World list in a single session. The first occurrence chooses
the place. A later generation replaces the entity in that place.
Tree still owns the queue before hierarchy filtering. The test
that deliberately writes past the index can append a duplicate.
The scratch adapter leaves both publication sites and the target
reader calling their original world interface. A preview is an
independent Entity loan and makes no edit to the pending count.
The live take drains once. An interrupted or proof pass does not
consume extra entries. Full transfer size remains subject to the
native owner ABI's i32::MAX element limit.

The first directory sweep admitted one change. On a failed first
root allocation the owner could report success. The new isolated
one-byte root test required refusal and checked the following read.
The revised sweep rejected all 40 sampled edits.

The shared wasm test runner reserves the name pending for input
events. The first six break tests passed before the runner reported
`k.laser_gc_pending_trace is not a function`. The stage now names
this module views_pending. The first site tracker also mistook
Looks' internal self.pending.push for a standalone binding call.
The caller scan now distinguishes method receivers from fields.

The initial break sweep rejected 40/40 changes. A further test with
room for only two live rows found a real error on the next page.
A failed third push left a completed page linked. The owner lost
the provider's updated page count and reused the address after a
drain. The original owner passed 6/7 on native, sanitized native
and Pilot. The same test returned zero on wasm. The corrected owner
publishes the updated allocation counts even on refusal. All seven
tests then passed, including replacement at indices 256 and 512
after the failed allocation. I stopped the initial clean run of
6d8f4a83d3 during adapter compilation and started a fresh export
of d550c21a5e with this fix.

The second pending sweep rejected all 40 edits. Neither final
sweep timed out. The two new samples bring the retained history
to 792 refusals and seven documented equivalents in 799 changes.
Only these two new K implementations were swept. The mutation
receipts include the lead's generated provider inputs.

The separate game session in the frame comparison installs, replaces
and reuses held Style loans, teleports entities repeatedly across
unpresented ticks, alternates live and proof calls, then reads a
view. Its output includes the two Style words, the live changed
and rerun counts and the ordered break list.

### Receipt and release comparison

The first run with the retry correction completed every test. Its
last step failed an assertion in oracle/evidence.py. The writer
still expected the input module name pending in the wasm log.
The corrected writer requires the exact views_pending module name
and its passing count. Reprocessing the unchanged logs produced
an individual receipt accepted by the Core ledger.

I also built the integrated crate in release mode and ran the same
two-session trace with the debug-only outside_read assertion omitted.
The 1,024 lines matched the unmodified crate byte for byte. Of these
frames, 256 carried no notifications, 256 carried one and 512 carried
two. The real game test of headless propagation covers generation
reuse. The imported owner tests include u32::MAX in both fields.
Neither case requires allocating a dense table at that index.

### Clean verification through 31a620780c

The second merge brought no Core source changes. The complete
check.sh passed from a Git export of 2e205f7494 and wrote the same
[evidence](evidence.json) byte for byte. The export retained all its
source hashes. The 310-source Core join and npm run check passed.
With RUST_TREE unset, all twenty compared artifacts matched.

The check matched 835 vectors, 189 checks per execution path and
one million generated inputs each for thirteen operations. The
imported graphs added 31 tests per path, including three directory
and seven pending cases. All 47 native sites returned. The harness
rejected 44 skips, five individual site skips, 44 replacements and
the separately built discard. The stock substitutions are source
checks. Core passed 887 cases with 19 ignored across ten suites,
Camera 147 across fourteen suites with none ignored. All 15 render
traces reached K. Fourteen reached the break insertion call and
eight reached the transfer. The 166-row Core ledger accepted the
individual receipt. Both assigned source rows remain partial.

## Shared View and presentation providers through 6af607bf61

The two source rows remain partial at rung 3. The registered games
exercise the new bindings. The original Core and Camera tests still
run unchanged. All new code for the integration lives under Views.
The owner builds use the lead's source projection. The ordinary
exports in shared.tsv come directly from the shared join.

### View

* GcAnchorRevision replaces the Arc comparison. The paged writer
  obtains a fresh token before staging fragments and installs the
  revision only with the completed name. The issuer persists across
  views, copies and restores. A receiving View keeps its own anchor
  even if a restored rig has exactly the same id and geometry.
* The separate Motion probe uses the original Counter and two InsetRig
  definitions. It registers their concrete field projections and clone
  observer. GcRigSlot handles install, edits, step, reframe, copy, cut
  and release. A reused ViewId with different anchor coordinates and
  an intentionally stale reframe distinguish the producers. Private
  Rust test definitions have distinct type identities. Their original
  callbacks and any unregistered game type still run through Rust.
* The scratch Owner conversion holds one GcKeyHead per captured
  sequence, plus immutable page storage. Live and logged clones
  acquire and release the same header. gc_pieces_compare follows the
  absolute cursor, even for adjacent inputs using 4,095 and 4,096
  byte pages. The public probe sorts and redeclares two keys longer
  than 128 KiB differing at the last character. Proof comparison
  uses the same key operations without joining the byte streams.
  The borrowed index still searches a Rust collection. The current
  adapter finds an old instance in declaration order before handing
  its stable claim handle to the layer. This can take quadratic
  work in the number of declarations.
* The renderer session publishes camera words on the same ticket
  as the immutable overlay rows. A restart enumerates the index.
  Incremental reads use gc_overlay_event and gc_change_notice.
  gc_overlay_read returns current and visible prior words for the
  registered scalar types. Open types use a borrowed slot. The
  adapter returns the projection before finishing the ticket and
  retiring the claims. A guard cancels interrupted reads.
* The private ticket has no external renderer identity. The
  renderer's GcInstanceKey and the ordinal reader still require
  contiguous key slices. Reading's generated transfer binding
  rejects a length above i32::MAX. No physical GiB run was made.

### Presentation

Each detached projection converts four record streams into bounded
loans before calling K. The widths in words are 10 for physical rows,
4 for dependency records, 1 for breaks and 2 for group turns. Every
page can supply up to 64 records of each kind. K owns the counts,
revision, seal, active page prefixes and retained scalar claims,
including previous values. The thirteen-word stream header passes
between page owners without an independent Rust cursor. The converter
zeros each loan after append. Only a sealed read repopulates it. A
137-row game changes and reuses the same keys across three pages.
The shared provider tests also exercise independent stream lengths,
cancellation and reverse retirement. The existing single-page owner
entry remains covered for compatibility. The integrated path never
recaptures a flattened stream.

The complete producer still needs typed scope lists, sparse staging
and index mappings, LookRows and bake, open value operations and game
callbacks for both passes. See [the requests for the lead](NOTES.md).
The original View slot repro still fails at line 4 on the stored
operation. The Frames repro still fails at line 16 with LSR0106 on
the missing look_rows field.

### Failures observed while integrating

The first overlay build reported LSR0202 for an unused change-value
import. Removing that import exposed the empty test entry during
assembly. The completed graph contains explicit lifetime and first
read tests. In the first frame comparison, the ninth frame rejected
a removal. Rust records RowAt::NONE on removal. The K transfer needs
the original nonzero birth even if a removed value will never be
returned. The converter now captures the birth before deleting the
row. An early scratch Core test linked the prior snapshot binding
against the new archive and failed with an undefined clear symbol.
Rebuilding the matching pair fixed the link. A subsequent integrated
run passed 887 Core cases with 19 ignored. The scratch source patch
also had to insert the closed rig methods after locating the original
KeptView implementation to keep its match unique.

### Mutation sweeps and release comparison

Only reading.lsrk and snapshot.lsrk changed among implementation
files. The overlay sweep first refused 34 of 40 faults. New checks
read the initial valid ticket directly, inspect real claim counts
after rejecting an insertion and exercise both a short output and
the first index past the end. The second sweep refused 38 and the
last refused 39. The equivalent early return on line 82 still
executes release on the just-acquired key. The failed transfer
cannot publish a row or event. Releasing restores pool.used and
leaves the root unchanged. Both paths return zero.

The first snapshot sweep refused 33 of 40 faults. The added cases
check a second begin, an oversized close header, an invalid prior
token, mixed single-bank and paged capture in both directions,
and untouched output for an absent predecessor. They restore the
injected stale token before releasing the real claim. All 40 final
faults were refused. Neither final sweep had a timeout.

Across the 19 files, the pinned samples contain 839 changes with
831 refusals and eight equivalent changes. The independent audit
case in audit.lsrk is listed separately in mutation-survivors.tsv.
The sample commits for reading and snapshot are 2d9c458b39 and
e5e26aa78f. Each hash includes all 16 staged provider files.

I also ran the integrated game in release mode. The full debug
driver could not compile against the optimized library. The missing
methods were kv::presented and LookRows::work. The standalone
generated_turns driver used the identical game and frame stream,
omitting its debug-only outside_read assertion. All 1,024 lines
matched both the unmodified Rust run and the clean export. The
normal debug gate retains its assertions and both API checks.

### Clean verification of 659697b50e

The final check ran in a clean Git export. All source hashes stayed
unchanged. The reference replay matched 835 vectors, 121 regular
tests and 68 named faults per path. The import graphs added 48 tests
per path, including 13 snapshot and two reading tests. The execution
paths were native optimized, ASan/UBSan, Pilot and wasm32. The five
new provider traces matched 1,660 Rust observations on wasm32. The
generated comparison matched one million inputs each for thirteen
operations. The native driver matched all 1,024 frames. The release
and debug lens harnesses each agreed on two valid and six invalid inputs.

The 70 contracted entries returned at all 73 sites. The driver
refused 70 skips, five individual site skips, 70 replacements and
the separately compiled discarded pixel result. The 70 stock
substitutions are preflight checks. Core passed 887 cases across ten
suites with 19 ignored. Camera passed 147 across fourteen suites
with none ignored. The assigned modules account for 118 cases.
All 15 render traces reached K. Four used the new read owner and
segmented key capture. The closed slot and detached page methods
were observed in the separate probe.

Lean approved 503 of 842 sites with 339 residual on each standalone
target and 4,717 of 8,559 with 3,842 residual in the combined library.
The 383-source join had zero diagnostics. All 22 compared artifacts
matched a separate build with RUST_TREE unset. npm run check passed.
The 166-row ledger recognized the individual Views receipt and all
14 path and newline counts matched. No row was promoted.
