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
synthetic column from the original store, tests 80 edges including
saturation. Three mutants in gc_camera_new survived a status-only
comparison. A destination sentinel now checks assignment and refusal.

The rig trial uses inline motion words for closed games, with typed
calls for the step and reframe projections. The camera trace compares
current, visible predecessor, motion and refusal at every command.
The replay keeps distinct attachment and presentation stamps and
checks the step clock across restore. Native record imports cannot
carry the nested floats, flags or tags, so the join is still required.

The immutable overlay path stages ordered declarations then departures
through the shared Looks provider. It reserves release capacity before
publishing. The K retry path drains rejected claims and then clears
prior rows. A failed Rust comparison can expose a partial overlay
until retry. The portable specialization instead keeps the last
committed rows until retry and never rolls back the camera that
finished before apply. Tests check the completed camera, one step,
post-retry rows and the report, not arbitrary mid-comparison visibility.

## Build and provider boundaries

On compiler 2f0700f0 the standalone library verified on native64 and
wasm32 with 335 of 602 sites approved and 267 residual checks on each.
These include the provider closure. The shared assembly of 141 files
passed laser check with zero diagnostics. The standalone prelude selects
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
Frames currently exposes target selection. Independent decisions here
cannot replace that transaction.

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
original tests run under both TAPED constants. The variants share a K
scheduler because a no-op hook always continues. Other traces refuse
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

## Recheck on the updated compiler

The silent findings listed Pose in game/core. The Views join has no
unresolved calls, duplicate names, Slice[i64] or unguarded dynamic
byte comparisons. For save equality the lengths match before eq_at.
Anchor lookup validates the table, total used, offset and remaining
range before comparing a dynamic name. One-bit changes, prefixes,
empty names, invalid UTF-8 and truncated inputs exercise the guards.
A seeded corpus also compares one million inputs per byte operation
with Rust, including maximum and short output loans. The wasm replay
uses an explicit 2 MiB stack. The production library uses the default.
Neither the replay nor the adapter imports platform transcendental
functions or uses a Rust serde implementation.

The original column replay now checks ordered findings as well as
scalar decisions. The adapter lends at most 256 columns at once and
keeps input order across loans. K reserves two possible results per
column. The refusal probes cover incomplete rows and insufficient
output. The proof name formatter checks the schema name before copying,
or emits the sixteen hexadecimal digits with prefix. The view visit
machine skips ready preparation and orders the callback, finish and
apply under the original guard. The original host effects cannot be
fully replaced until Frames owns a live transaction and games supply
typed rig and look storage. See the two small probes in repro/.
The byte interface remains limited to u32 loan lengths.

The benchmark in bench.csv on this pin gives median 7.145 ms for
Rust and 16.400 ms for the generated K call, each with median 12,288
KiB process peak RSS. The host was shared and these samples include scheduling noise. The checksum matched on every pair. No whole-frame
performance inference follows from a single conversion loop.

## Failures found and addressed

* The first standalone Rust links reported E0463 for exact_game_core
  and a missing CARGO_PKG_NAME in derive expansion. The recorder now
  uses Cargo's dependency directories and sets the package environment.
* Two initial Cargo runs ended with `558 passed; 1 failed; 17 ignored`
  in suite. The registration check reported `Bun 1.3.14 is older than
  the pinned Bun 1.4.5`. The harness selects the installed pinned
  binary. No registration check or test was removed.
* The first full wasm replay build gave `wasm32 Lean certify gate
  failed (1294/1866 sites Lean-certified)` in overlay, resize and proof.
  Explicit loop counters passed the gate. Multi-parameter edit modes
  also required repeating edit for each writable slice.
* Adding the original wrong-view input found `118/120 passed` with
  failures boundary_0 and boundary_3. The fixture had changed only the
  outer view id, leaving the snapshot id from construction. Constructing
  a fresh view with the input id fixed both routes.
* K record imports still refuse f32 fields and nested tagged state.
  Editing a nested field directly is refused with LSR1003. The join
  and explicit copy, edit and commit pattern avoid both limits.

## Mutation evidence and run layout

[The sample](oracle/sample.tsv) covers all nine production files on
the current pin. Run `source oracle/around_mutate.sh` in an empty
scratch TMPDIR for the complete advance file. This seeds all 149
possible faults. The first run let 11 through. Checks now observe
each cursor word during progress, including the last flag on a
refused hook, old flags at initialization and the reader and duplicate
pause masks. All 149 were refused on the rerun.

Use `source oracle/mutate.sh pixels.lsrk lens.lsrk audit.lsrk policy.lsrk view.lsrk rig.lsrk presentation.lsrk overlay.lsrk`
for the other eight files. The sampler uses up to 40 faults per
scalar file and 10 per stateful file. A compiler rejection can count
in this tool. Two view changes initially survived. One suppressed
the success result of enabling a linear scene. One rejected an empty
anchor starting at the end of the used range. Both now fail the
default behavioral gate and the rerun of the sample. In total the
tools refused 288 of 289 with zero timeouts. The sole
[equivalent](mutation-survivors.tsv) chooses a different arm for
signed zero in the pixel conversion. Either arm returns integer zero.

The regular gate generates single-fault copies of K functions and
the callers between each copy and an existing test. Each unaltered test
must pass and its altered copy must return false. A build error or
trap fails the check. The 95 positive and refusal tests and 43 named
faults passed on native optimized, ASan/UBSan, Pilot and wasm32 using
799 Rust vectors. A separate generated suite ran a million inputs per
byte entry. The integrated baseline reached 23 Views entries and Tree
propagation. Skipping any one of these 24 entries failed its probe.

The full check ran on the pinned compiler and Rust toolchain. During
the integration run the two additional view mutations were added.
The final receipt uses the strengthened replay and that integration
run. The standalone K sources, binding, production archive, wasm,
generated byte archive and Rust vectors were compared byte for byte
before combining logs. The independent render witness ran against
the same suite artifacts. All 15 render cases reached K, including
three that reached Tree alone. The receipt gives the actual calls.
The integrated archive has 1,918 approved and 1,420 residual sites.
The standalone library has 380 approved and 273 residual on each
target. The shared 141-file join checked with no diagnostics.

The integrated core run passed 887 cases with 19 ignored by default.
The aggregate build and individual tests are independent checks.
No claim of a combined all-groups adapter follows from the join check.
The dependent exact-game-camera passed all 147 cases. The root
ledger check with --groups stopped at Delivery before reaching Views.

```text
AssertionError: ('delivery', '378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe')
```

The previous combined receipt has dc92ac9b and the current toolchain
has 2f0700f0. With only the Views assignment in a scratch GROUPS.tsv,
the unchanged ledger script accepted all 14 rows. The aggregate needs
a matching Delivery receipt from its owner.
