# Tree observations

The first projection uses the 30-node Forest from tests/hier/main.rs, two
moves from breaks.rs and Roll from the list checks to mix directions.
The Rust program links the original crate. Each vector carries the input
ends, adjacent link, yielded handle and both remaining ends. All 261
agreed in the three arms. Reversing the exhausted test, keeping the
front and failing to reverse the returned pair were each detected.
The list test as a whole also observes despawns, history and refusal.
This projection alone does not cover those behaviors.

The ABI passes plain records back by value. Joined functions depend on
record calls and nested pose values, so imports at dc92ac9b do not
remove the join. No code was copied from Directory or LayoutGraph.
Their explicit no-link value and reserve-before-publication convention
also work with finite caller loans on Wasm.

## Saved relations

The harness imports the seven forged constructors from history.rs and
adds seven forests including the empty forest and an unlisted child.
All 14 loads agreed on rule, entity and dead handle in three arms.
A private probe checked run expansion and short capacity before writing.
Twelve edits across cursor and load checks were refused. The checks
compare the resolved links using sorted dense rows. Lookup takes at
most 32 binary decisions for a u32 index. The checked counter counts
logical row observations as in Rust, without counting binary decisions.
The adapter supplies store observations and Data decoding under the
save's wire schema. A failed load never publishes a world.

## Placement, root finding and pose values

The tree join uses game/data/index.lsrk unchanged for stable sort and the
sparse AVL ancestor memo. The vendored types snapshot includes GDSip,
already declared by the base join, so only its exact GDTree declaration
appears in index_types.lsrk. The base provides GD_NONE. Root search
returns a request for the next observed ancestor or a larger path loan
before charging that step. No logical root or borrow survives cancellation.
Memory grows with the ancestors visited. Tree's high-index fault charges
dense touches without actually retaining a dense array.

The World specialization uses the landed generation, break and Transform
operations. The first pose join supplied quaternion and vector helpers
and root admission. A temporary affine.lsrk supplied the remaining value operations
locally pending the pose join. The adapter also replaces Frame arithmetic.
The full hierarchy filter passed 88 tests including five hourly cases
with those calls routed through K. Other groups still own store access,
query hazards, observation recording, poison handling and presentation.

The samples include a Rust ABI call per K cursor
operation and the real Rust Store on both arms. With optimized builds
and 200,000 mixed-direction cursors, the separate medians were 68.47 ms
for Rust and 101.95 ms for K at 378c10b8. The earlier baseline at
dc92ac9b measured 30.71 ms and 46.72 ms respectively. Each median process peak was 2,304 KiB.
The matching checksums cover iterator order. RSS includes the process
and the forest. The extra row read at cursor convergence, record conversion,
link and machine contention confound a comparison of the cursor alone.
No parity claim follows from seven pairs.

## Live float boundary

The first whole-core experiment with the frame replacement passed the
hierarchy filter but failed three cases in the full suite. Diagnostics
from the failing run follow.

```
error: Bun 1.3.14 is older than the pinned Bun 1.4.5
assertion `left == right` failed: infinity in t.x
  left: [2143289344, 2143289344, 2143289344, 1042844295, 1045605674, 1046526132, 1064336059, 1065353216, 1065353216, 1065353216]
 right: [4290772992, 4290772992, 4290772992, 1042844295, 1045605674, 1046526132, 1064336059, 1065353216, 1065353216, 1065353216]
pose_now differs: ["infinity in t.x", "infinity in t.y", "infinity in t.z"]
test result: FAILED. 556 passed; 3 failed; 17 ignored; 0 measured; 0 filtered out; finished in 43.50s
```

The runner uses the workspace packageManager version of Bun if available
in its standard home directory. The identity-parent and pose_now tests
compare raw IEEE results. Returning f32 directly in an output slice keeps
the sign of the arithmetic NaN. Packed storage still uses the canonical
conversion. A direct negative-NaN round trip through f32_to_bits lost the
sign in all three arms. See the reproducer in the lane blockers.

## Joining landed providers

After the merge at e1c90be60 the pose group supplies affine and frame
operations. Tree dropped its interim affine.lsrk. The bridge now converts
the compact 23-word row to GcPoseFrame. Keep-world asks the pose owner
for both matrices, checks inversion and finite values and publishes only
after success. Pose owns the specialized game/math code. The step uses
mask bits in the original HierFault order.

Links is five required Option<Entity> fields in tag order 0 through 4.
The game data reader in delivery supplies Boolean and little-endian reads.
Tree checks the supplied wire tags, distinguishes absence from a forged
dead id, and emits the same logical row and allocation charges. The
private wire probe covers reordered fields, truncated handles, invalid
booleans, unknown and missing fields. The store has already admitted the
column and its schema before the second pass. Formatting uses gd_decimal
and gd_copy from the base join. All ten diagnostic strings are taken
from Rust Display and compared as bytes.

One mutation experiment failed to compile because the seeded edit used
a u32 as a u64. The diagnostic was `[LSR0105] type mismatch: expected
u64, found u32`. Giving the faulty value the right width let the test
reject it at run time. The mutation driver requires a named failing
test for each variant and refuses build failures.

## Interface change in Pose

The lead reproduced a failure in the joined tree at d45a2a5d3.

```
LSR0105 type mismatch: expected `u64`, found `GcPoseCount`
```

The previous call returned a scalar. The updated call reports overflow
and count. In the batch, an overflow stops before publishing that row.
The bridge starts its charge at zero each time. The shared data files
now enter through base/data.join, once in each production library.

## Additional test inputs

The two internal tests and the whole hierarchy suite are run on the
reference and in the overlay. The scripts compare passing case names
against [cases.txt](oracle/cases.txt). This includes 15 compose cases
owned by Pose. Their results are excluded from Tree coverage totals.
Tests that use a generic store also exercise Rust behavior. In
particular, borrow refusal tests first build and step two trees via K,
then the Rust query owner enforces exclusions.

Four breaks cases pass interpolation callbacks rather than changing a
tree. The oracle invokes the original checks with observers passing
the same two poses, phase and break flag into the selected Rust math
function. K replays 31 calls through gm_between and its two seeded
variants. The test join selects their dependencies from unchanged
game/math snapshots in vendor/game/math. All ten output words must
match. There is no platform transcendental call in the Tree algorithms.
Two registration failures in follow.rs occur before World creation.
The registration probe captures the original list ids, duplicate
position and outcome. The K check calls the shared schema registry.

Two reads cases inspect Rust source directly. The recorder keeps the
Rust source parser and captures its ordered allowlist and signatures
just before comparing them. The original, extra-function and missing-key
inputs produced 18, 19 and 18 functions respectively. K compares names,
World arguments and EngineKey requirements. The three K results matched
the original success and the two different Rust refusal categories.
The Rust test runner still checks exact diagnostic phrases.

## Scope of the differential

The vectors cover the cursor, forged saves, diagnostics, two 30-edit
streams, registration, signatures and interpolation. The seeded streams
start with eight live Transform slots. Each transition checks parent,
children, depth-first order, break count and serials for all eight
entities and local, world and optional matrix words for one observed
entity. Private tests check short loans and retry, work accounting,
queue and epoch limits, memo reuse, release, masked faults and publication.
Large randomized worlds, drops, query conflicts and presentation effects
are exercised in the integrated Rust tests. They are not fully transcribed
into standalone Pilot vectors. The case manifest verifies that both
runners execute the same cases. It cannot certify every path that a
particular Rust test takes through the overlay.

## Mutation sweep

The initial [sample](oracle/sample.tsv) took eight edits per implementation
file with kmutate seed 1. Of 72 attempts, 42 were refused, 29 survived
and one timed out. The first seven files used a 90 second timeout.
The sweep finished with error.lsrk and the updated batch.lsrk at 180
seconds. The earlier batch trial was superseded by the Pose count change.

```
validate.lsrk 56 < <= timeout 90 while lo<hi:
```

With a missing smaller id and equal bounds, mid equals hi. Reassigning
hi to mid cannot make progress under the changed condition. The timeout
is excluded from the refusal count. The other results include two
[equivalent edits](mutation-survivors.tsv). One replaces true with
itself and one falls through to a zero-iteration walk on a missing root.

The remaining 27 changes are now repeated by the normal check. New
private probes cover the dependency masks, reciprocal climbs, memo
capacity, placement cursor progress, frame transport, fault flags,
empty loans, invalid diagnostics and the root-only break. For the last
case a single remaining report slot must suffice and the child's epoch
must stay unchanged. These checks complement the 55 targeted edits.
Each variant gets its own copy of the changed function and its
transitive callers. A successful rejection requires a named failing
test in the completed three-arm report. This sample leaves untested
mutations possible, especially across the generic store boundary.

## Earlier harness failures

Initial standalone rustc attempts reported `error[E0463]: can't find
crate for exact_game_core` and `environment variable CARGO_PKG_NAME
not defined at compile time`. The driver now uses Cargo's dependency
directories and supplies the package and manifest environment.
An exploratory run of a combined test driver produced the following
diagnostic.

```
laser: run.lsrk: Lean certify gate failed on `program` (1061 residual site(s)): function 419 failed Lean cutpoint check, function 449 failed Lean cutpoint check, function 450 failed Lean cutpoint check, function 451 failed Lean cutpoint check
```

The checked join for Lean is the production library on both targets.
The test drivers are exercised by laser test. No certification of the
test drivers is claimed.

## Provenance and verification

The game/data index and types match ee08d0ae8 byte for byte. The later
comparator merge adds a separate operation that Tree does not use.
The six game/math snapshots match 57ddbe47c. The upstream blank last
line of game/math/types.lsrk is preserved, so an integration-branch
diff with whitespace checks reports that line.

At 57ddbe47c with the Tree edits, the production build verified on
native64 and wasm32 with 1,559 approved and 1,165 residual sites on
each target. The combined 118-source core join also built on each
target, with 4,301 approved and 3,714 residual sites. Node replayed
261 cases against the Wasm export. All 51 K tests passed under
optimized native, sanitizers with forced checks and Pilot.

The latest replay and integration ran separately to allow the expanded
private tests to proceed during the Rust suites. The entry points were
`./check.sh replay` and `python3 oracle/adapter/run.py` in a separate
production build directory. The receipt writer compares the production
source, generated bindings and static library byte for byte, checks the
vector and test digests and requires matching case counts. The default
`./check.sh` runs both phases in one directory.

The unmodified reference supplied 90 passing case names. Replay
matched 261 cursor steps, 14 saved relations, ten messages, 31
interpolations, two registrations, three source inspections and 60
state transitions. In the seeded run 116 test variants failed across
82 distinct changes. The other 310 tests in that run passed. Every
unmodified test passed and every changed implementation caused at
least one named failure. This includes all 27 non-equivalent survivors.

The overlay passed 887 core tests with 19 ignored and 147 camera
tests with none ignored. The separate hierarchy suite passed 88 of
88 with ignored cases enabled. It overlaps the core suite. Both
internal tests passed and the ordered comparison of sorted case names
matched all 90 reference entries. Camera exercises reparenting in
tests/bounds.rs. The byte comparison between the two builds passed.

## Compiler update 3

The merged base at 9a723f226 has the compiler at 2f0700f0. The join
scan found no duplicate definitions or missing project calls. The
Tree implementation uses no eq_at, Slice[i64] or arena_new. Its two
decimal f32 literals are assignments of the matrix discriminator.
The largest Tree local is the 256-byte diagnostic buffer. The shared
World digest has a separate 14,640-word local. It fits the Wasm frame
check and is outside the tree call graph. Production and test joins
pass the compiler's missing-name check. The dependency table for the
math callbacks selects only reachable names.

Update 3 supports imported record arguments and results. The shared
pose and frame types still require nested floating-point fields.
The core build contract also requires the group manifest join.
No duplication of frozen declarations was introduced.

### Reader progress

The [generator](oracle/generate.rs) takes the original Links declaration
and relation body from the reference. The reference derives its own Data
implementation. The candidate is the same relation adapter installed in
the overlay. It calls K to parse runs, flags and entity words. No Rust
derive supplies answers for the candidate decoder. The comparison also
checks reader position on errors and the original work counter.

The first malformed single-row input produced the following discrepancy.

```
trial 0 entry 0 tags [0, 1, 2, 3, 4]
expected Err(Invalid { at: 14, what: "a bool" }) at 15 work 0
got Err(Invalid { at: 14, what: "a bool" }) at 12 work 0
```

The adapter now consumes the K progress before returning an error.
K reads the two u32s of a handle separately, clears presence on
replacement of a duplicate field, and preserves the offset of a
partially read run header. The generator permutes tags, adds unknown
or repeated tags, removes required fields, cuts runs and row payloads,
varies presence bytes across all 256 values and uses high-index runs.
The upstream store still enforces legal ordering and nonoverflowing
live ranges before relation decoding. The generator keeps allocation
counts small and uses a separate loan test for the u32 limit.

| Input family | Accepted | Refused |
|---|---:|---:|
| Single-row decode | 590,363 | 409,637 |
| Relation | 413,166 | 586,834 |

### Driver coverage

The generic caller now resumes K operations for word selection,
placement, presence lookup, propagation, break publication, frame
folding, scratch growth, changed subtrees and all three rebuilds.
The typed effects still need the store, including the column revision
iterator and the presentation queue. These remain external owners.
The Rust fixture runner never changes a test file.

The first instrumented build reported `error[E0425]: cannot find
function tree_skip in this scope` and the same for tree_hit. The
generated functions are in the ffi module. The scratch instrumentation
now calls the helpers in its parent. The first wide suite reached 44
entries. The probe additionally exercises current poses and marked
presence. Its first scratch version assumed detaching a child alone
would yield a removal and failed on the reference.

```
assertion failed: changes.iter().any(|(_, present)| !*present)
```

Transform fallback keeps the pose present. The probe retains that
detachment and also removes a Transform and despawns a different leaf.
It compares the entire ordered output and keeps both assertions.

### Mutation sample

The second sweep took eight edits per implementation on compiler
2f0700f0. It refused 62 and accepted ten, with no timeouts. Two were
the same equivalent edits as before. Eight new regressions test the
high run endpoint, two distinct roots, excess sort space, an exhausted
union input, unchanged membership, both missing-matrix branches and the
last exact doubling. The ordinary replay now exercises 102 distinct
seeded changes, including 35 non-equivalent survivors across both
samples. There were 150 named test failures across 526 variants.
All 61 original tests passed in all three arms. Both targets passed
verification and release builds with 1,604 approved and 1,182 residual
sites. The combined 140-source join had 4,893 approved and 4,107 residual
sites per target.

### Testing the adapter boundary

The first instrumented run passed the three suites but then the call
coverage assertion failed.

```
AssertionError: ['gc_read_poses_marked', 'gc_tree_presence']
```

The public-read program now compares the original and adapted game
on a forest and on a parentless CopyParentless fault, including the
derived bytes written. It uses the same pinned fixture declarations.
The positive run needs a successful call to every name in
[entries.txt](oracle/adapter/entries.txt). An early return cannot emit a
success marker. The scratch wrapper records the marker only after the
generated ABI status check. Negative runs have separate directories.

The first choice of witnesses exposed 30 of 47 skipped entries in the
observed behavior. Choosing more specific tests, including the internal
read-routing case, exposed 45. The two remaining calls are reset and
resume. Their correct results already have all fields zero. Returning
a default record is observationally identical and only the missing
successful invocation distinguishes it. The receipt gives the exact
case and detector for each entry. Each positive test runs again before
the bypass is attempted. A skipped case, a compilation error, a crash
of the suite process or a timeout cannot substitute for a named test
failure.

The earlier root-only break, sparse merge, pose and load comparisons
still run. Negative malformed loans and the upper index boundary are
private K tests. A smoke invocation of the bypass runner from a scratch
directory without its integrated workspace reported
`FileNotFoundError: [Errno 2] No such file or directory`. The runner
requires the scratch game directory and executables from the positive
run. The default check supplies them.

### Updated benchmark

The [seven raw pairs](oracle/bench.csv) on compiler 2f0700f0 measure
200,000 mixed cursors on the same Forest(1000). The Rust median was
83.46 ms. K took 98.02 ms, about 17 percent longer. Both median peak
resident sizes were 2,304 KiB. Every paired checksum matched. The
samples are noisy, so this measures one shared-machine run and the
per-call ABI cost is included. A trial measuring child resource use
directly with Python wait4 reported an identical 23,040 KiB in all
14 runs. This included the Python launcher's high-water mark. The
final check uses the system time executable in both arms and converts
its peak memory units to KiB.

The final integrated check with the read probe passed all 88 hierarchy
cases with ignored tests enabled, both internal cases, 887 default core
tests with 19 ignored and 147 camera tests. The hierarchy cases overlap
the default run. All 90 names matched the reference. The probe matched
26 lines from stock Rust. All 47 expected ABI entries produced a call
record. The final bypass stage ran against the same compiled test
executables and rejected all 47 independent early returns.

The ledger uses wc -l and counts 1,390 source lines assigned to Tree.
The 3,480 test lines are replay coverage. Three Rust files include
cases that do not exercise a Tree body in the integrated program.
The separate three-arm callback, registration and source-inspection
vectors remain their highest whole-file evidence.

## Clean checkout audit

The original brief counted the terminal empty string of each file.
Counting newlines with `wc -l` removes one line per row. The maintained
Tree ledger has 15 rows and 4,870 lines. The lead generates the parent
aggregate from the group ledgers.

### A forged handle changes the first refusal

Load validates owners in entity order. Row zero may inspect row one
before row one checks the liveness of its own links. The packed value
for an absent link is also the bit representation of a forged handle
with both halves set to the maximum. The decoder retained this
distinction. The neighbor check lost it. On three new saves the
old native library against unmodified Rust printed

```text
Rust entity 1 rule 1 vs K entity 0 rule 4
Rust entity 0 rule 3 vs K entity 1 rule 1
Rust entity 0 rule 3 vs K entity 1 rule 1
```

The first save gives a later parent a dead first link. Rust sees a
nonempty list and then reports the dead link. The other saves give the
first child a dead predecessor or the last child a dead successor. Rust
reports a bad end at the parent first. The K check now reads the dead
mask alongside each neighbor field. All 17 load vectors run through
both the three-arm replay and the integrated save and load probe.

The private check also tests conflicting parent refusals, cumulative
run overflow, the last representable count, and a missing saved owner
ahead of a dead link. A normal load cannot pass a missing owner through
Store admission. The K check still returns that invariant violation
and the adapter restores the Rust panic message.

### Mutation sweep after the fix

The [audit sweep](oracle/audit.tsv) used seed 1 and eight changes per
implementation file. The unchanged programs had to pass before the
mutations ran. The final samples refused 70 changes and accepted two,
with no timeouts. The two equivalent batch edits have explanations in
[mutation-survivors.tsv](mutation-survivors.tsv).

I repeated the validator and root samples after adding these tests.

* Forcing the dense loan guard false accepted a misaligned row or
  short mark array. Both cases now require rule 6 before reading.
* Forcing the query fault true changed the work charge on an ordinary
  load. A dead-link test checks both totals, 11 and 20.
* A sort length test covered excess space. The sampled line contains
  two instances of `or`. Replacing the second one with `and` escaped
  the original replay. An incomplete pair or short scratch must leave
  the first pair untouched. The test checks a sentinel before and after.

The early archive runs were stopped as I corrected the neighbor check,
added the missing-owner invariant and covered the two validator faults.
Their results are excluded from the runtime totals. The separate
Rust-free build of the final production join passed for both targets
with 1,613 of 2,806 sites approved each. The combined 170-file join
passed native64 and wasm32 with 5,947 of 10,813 sites approved each.

### Archive replay and timing

The [seven new pairs](oracle/bench-audit.csv) came from the archived
check script. All checksums matched. On this shared Linux x86-64 host
Rust took 63.72 ms and K took 75.04 ms at the median, 17.8 percent
longer. Both median peak resident sizes were 2,304 KiB.

After extending the sort tests, the clean archive replay passed 66
tests in the three arms. It refused 110 seeded changes. Each change
had a named failure, with 175 failing cases in the aggregate mutant
run and no failures among the original tests. Node checked 261
cursor inputs on Wasm. Both million-input decoder comparisons
reproduced the exact acceptance and refusal counts above. Across
the 30,193 archived files, SHA-256 manifests before and after the
replay were identical.

### Integrated archive check

The full command ran in a git archive of 6df119d02. It passed the
88-case hierarchy suite with ignored cases enabled, 887 default core
tests with 19 ignored and 147 camera tests. Both internal cases passed.
All 90 hierarchy names matched the reference. The hierarchy cases
overlap the default run. The public probe matched 43 lines including
the additional load checks. The SHA-256 manifest of all 30,193 files
in the archive was unchanged.

That run refused 109 seeded changes. The expanded replay from an archive
of d9865c723 added the second sort disjunction and refused all 110. I
used `python3 oracle/evidence.py REPLAY INTEGRATED` with the two printed
work directories. It required byte-identical K joins, generated Rust
bindings and native libraries, verified fixture and replay hashes, and
repeated the 47 bypasses against the same executables. The integrated
results matched the full run exactly. Of 47 skipped calls, 45 changed
observable results. The reset and resume checks detected the missing
call as described above. The receipt is written in INTEGRATED and
copied here after the check. The current default command includes
the expanded sort test. This run used Linux x86-64. macOS arm64 was
unavailable for execution.

## Audit fix round on 335a4d45

Two independent audits, at `513a16a27` and `f871cbfb9`, each reported the
same two wrong answers. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) lists each
finding with its change and the check that now covers it. This section
records what the round taught about the port.

[observed] **Vec growth is behaviour.** Rust charges the capacity of a
`Vec` collected from a query with no size hint. The capacity is 0 for no
rows, and otherwise the larger of four and the next power of two (std
1.100.1, recorded by `oracle/forged.rs` for 84 sizes). K had modelled
the capacity as the row count, padded only below four, so every count
of five or more that is not a power of two was short. No vector and no
mutant caught it, because each recorded load had at most four rows or a
power of two. Rust-recorded `q` and `k` vectors now pin the charge and
the capacity, and with the old formula restored 8 of the 14 `q` sizes
fail.

[observed] **A sentinel on the ABI was a correctness bug.** It was not
only a matter of style. Presence encoded as `u64::MAX` let a forged
`Entity(u32::MAX, u32::MAX)` read as `None`. The audits found this in
three reads. A Rust-over-K probe of every live relation operation
showed it also in `set_parent`, the splice patches, the root walk and
`despawn`. With the old reads restored, 62 of 74 Rust-recorded forged
scenes fail. Each ABI record and argument now carries a presence mask.
K's own World keeps the sentinel because it never stores a forged
handle. BLOCKERS.md records the friction: an `Option<u64>` cannot
cross `@export_abi`.

[observed] **The u32 slice ABI is a limit that Rust does not have.** The
reference grows `Epochs::at` to the largest index it touches, which for
a forged u32::MAX descendant means 2^32 entries. The adapter could not
lend that vector to K. K now writes one lent slot and returns a
"start over" decision that the owner applies as `Vec::clear`. On these
inputs the reference itself allocates 16 GiB, so the probe leaves those
140 cases out on both sides and records why.

[observed] **Replay without Rust.** `oracle/replay.py` joins the K with
the committed vectors and runs `laser test` with no Rust tree. That
makes kmutate possible from any checkout.

[observed] **What the replay alone missed.** With seed 1 and 30 faults per
file, the replay accepted 68 of 300 faults. The integrated check runs
the unmodified Rust tests over K, and I believe it would refuse many of
them [inferred]. The replay is what an auditor can run without a Rust
tree, so each fault needed its own vector or test there. The accepted
faults clustered in four places:
- the step drivers (restore, feed, tick), which only the integrated run
  exercised end to end;
- length guards on loans the adapter never shortens;
- the World specialization's paths for bare (Transform-free) ancestors;
- the vendored AVL index, whose shape sets the memo charge.

44 now fail a new Rust-recorded vector or K test. 24 are the same
program, each with its reason in `mutation-survivors.tsv`. 12 of those
are in vendored functions the tree never reaches. Two faults showed
gaps in Rust-observable behaviour, not only in K's own protocol:
- a first child claimed by another parent;
- a sibling list that stops before its declared last child.
Stock Rust recorded both as load refusals (`NotInItsParentsList` for the
child and `NotAnEnd` for the parent).

[observed] **Replaying a sample needs columns.** kmutate's TSV names a
line, not a column. The check applied each sample row at its first
textual match. A row `or` to `and` on the guard of `gc_tree_keep` would
have rewritten the `or` inside `world`, and two rows of one line would
have seeded the same fault. A line that prefixes another in its
function (`if r.at<roots:`) stopped the check outright.
`oracle/exact.py` rebuilds kmutate's selection from the seed and gives
exact offsets. `oracle/mutate.py` now matches word operators whole,
takes the k-th occurrence for the k-th row of a line, and adds preceding
lines until the edit is unique in its function.

[inferred] Each wrong answer in this group came from a fact about Rust
that no test exercised: how std sizes an allocation, and what an
invalid handle's bits look like. Recording such facts as vectors
(capacity, forged reads) is cheaper than finding them by review.

## Third audit round on 3214567e

The third audit (`549c1a09`, VERIFIED WITH GAPS) found no wrong answer.
It found two gaps in the evidence, an adapter-side choice, and three
mutants of its own that the replay accepted. The responses are in
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md). This section records what the
round taught.

[observed] **A specialization can hide the state it does not keep.** K's
own World stores five handle words a row and derives presence from the
sentinel, which is sound for the handles it stores. Every presence bit
that only the Rust adapter keeps was therefore invisible to the Rung 2
replay. The audit's mutant that dropped the new prev's bit on attach
passed all 168 replay tests, and 11 of 88 Rust tests failed on it. The
replay now runs a shadow table beside the World: the adapter's splice,
patch for patch, keeping presence. The shadow must equal the World after
every recorded edit. The same mutant now fails both Rust-recorded traces.

[observed] **Equivalent integrated, distinct in the kernel.** The audit
judged b3 equivalent by reading: a forged front never has a row, so
Rust's `links(F).next` is `None`. The K kernel is given `next` as data,
though, and its contract is `Children::next` on any input. A K-level
vector now holds that contract, and the integrated reading stays true.

[observed] **Inserting code renumbers the sample.** kmutate names faults
by line. Two new functions placed mid-file moved a sampled line whose
text occurs twice, and the check could no longer place it. Appending
new functions keeps earlier samples exact. The sweep of the edited file
was rerun on its committed layout.

[observed] **An added test may pick the wrong boundary.** My first
epoch-slot test used index 2 of a table of 3, where `index+1` equals the
length. So it could not tell growth from keeping the length, and kmutate
showed it.

[observed] **`laser test` reports are data.** Update 7 runs every named
file and reports entry errors with `failed` left at 0. The check now
reads the JSON report: one complete entry, every test run, and exit
status and `ok` that agree. A mutant that hangs is refused once its
entry is `invalidated` (shown with a two-minute native timeout).

[observed] **K writes the saved bytes of Links.** `gc_tree_encode`
replaces the derive's encode. The derive stays on a private mirror with
the same name and fields for decode, skip, shape and about. The decode
runs the data crate's `Cursor` plan over the save header
(`game/data/src/slots.rs`), which belongs to another crate's port. K
already reads the planned fields for validation (`gc_tree_decode`), but
the plan that orders them stays in Rust. Seventy-five Rust-recorded
rows (every distinct row of the forged scenes) pin the bytes, and every
save in Rung 3 and the probe now runs through K.

[inferred] Each gap this round was in what a stage could observe, not
in what K computed. Each stage's observable state should be listed
against the decisions it is meant to guard.

## Shared game/data types round on 3214567e

The lead published the game/data graph, reader, writer and texts in
`shared/` (records, shapes, values, diagnostics). Tree imports them
through `oracle/shared.py internal()` and declares none of them again.
`gc_tree_encode` is deleted from hier.lsrk.

[observed] **K owns Data for Links and the debug WorldMatrix.**
`tree/codec.lsrk` has seven entries:
- `gc_tree_codec_declare` declares Links, its `Option<Entity>` field
  and WorldMatrix with `gds_shape_declare`, asking the owner for room
  in totals.
- `gc_tree_codec_write` writes with `gds_write_*`.
- `gc_tree_codec_read` reads in place with `gds_read_next`.
- `gc_tree_links_planned` reads Links saved with other fields. It
  takes the tags in save order plus the encoded retired shapes.
- `gc_tree_codec_shape` gives the wire form, names and type names.
- `gc_tree_codec_about` gives About as rows.
- `gc_tree_codec_what` gives the Invalid texts.

The adapter (`oracle/adapter/codec.rs`) holds no codec logic. It lends
the graph memory, takes the bytes K read and converts K's answers into
DecodeError, Shape and About. Both `#[derive(Data)]` are removed from
hier.rs, and the overlay asserts that no derive remains.

[observed] **Evidence.**
- 2,872 Rust-recorded decodes are replayed in three arms (whole, every
  prefix, and each byte flipped by 0x01 and 0xff, or 0x80 for
  matrices). They cover 16 Links rows, 4 matrices with NaN payloads,
  -0 and the infinities, and 14 saved-field plans:
  - reordered, cut short and empty;
  - an unknown tag, and a repeated tag;
  - retired U8, String, `Option<u32>`, Entity and `Vec<u16>` fields.
- The 75 Links encodings and 4 matrix encodings, both shapes and both
  abouts are replayed too. The first full check passed 296 tests; with
  the six tests added after the sweep, the final one passed 302.
- The generator compares the adapter's `codec.rs`, unchanged, against
  the original derives on 1,000,000 Links cases (625,801 accepted) and
  1,000,000 matrices (803,111). It compares the value or the refusal,
  the reader's position, skip and re-encoding.
- The probe adds 84 lines on stock and Rust over K:
  - the authoring description;
  - WorldMatrix's shape, about and every cut;
  - forged saves that reorder or rotate Links' fields (loaded through
    K's plan), drop a field (MissingField), and carry an invalid flag in
    place and in a plan (K's text).
- All seven entries fail the check when skipped.

[observed] **Two places where the published reader is not Rust's.**
- A retired field is stepped over by `Shape::skip`, which weighs a
  sequence count by the least width of its items (`skip_many`: End after
  the count). `gds_read_next` refuses the same count as `Reader::count`
  does (Invalid at the count). The recorded plans with a retired
  `Vec<u16>` showed it. Tree now steps over retired fields with base's
  published `gd_skip_value` on the node words `gds_shape_read` reports.
- `Reader::bool` takes a bad flag byte before refusing it, while the
  cursor stays before it. The probe's WorldMatrix cuts showed the
  position difference; Tree reports `at+1` for code 2.

Both requests are in NOTES.md under For the lead.

[observed] **What a game can reach.** Links declares no retired tags,
so `Shape::evolved` refuses any unknown saved tag before a decode. A
load reaches K's plan only when Links' fields are reordered or missing.
The probe reaches both through forged saves. The retired-field path is
reached only by the recorded and generated vectors.

[observed] **Why hier.rs stays partial.** The published Capture and
Column providers borrow K arenas, and `internal()` refuses
`@export_abi` there. So the Rust crate at rung 3 cannot hold its
Links, WorldPose, WorldMatrix or InHierarchy rows in them. hier.rs
still reads and writes those rows in game/store's Rust columns as
effects of K's decisions.

[observed] **The sweep of codec.lsrk (seed 1).** 30 faults: 25 refused
and 5 accepted, all in argument guards of the shape and about entries.
Two added tests refuse three of them. The other two are the same
program because each shape's names precede its types; a test asserts
that layout, and mutation-survivors.tsv gives the reasons.

[observed] **The sweep of hier.lsrk (seed 1) after the encode left.**
30 faults: 24 refused and 6 accepted, none in changed code. Deleting a
function changed the fault list, so the seed drew branches that only
the integrated suites had driven: unparented membership, the
DespawnLeavesChildren order, the epoch requests of a break report, and
a chain read while an entity is current. Four branch tests refuse five
of them. The sixth passes `children: true` to `gc_tree_rebuild` under
`parented`, where children is never read. oracle/sample7.tsv holds both
sweeps, and the check repeats all 96 accepted faults.

[inferred] Shape and About keep `&'static str` names and `fn` pointers.
So a K answer must be leaked once per type, and the adapter maps each
Items depth to a fixed function. That costs nothing per call, but it is
one table per type. A host builder from GdsAbout rows would remove the
table for every group.

[observed] **Cost of the codec (raw output in
[oracle/bench-codec.txt](oracle/bench-codec.txt)).** `./check.sh bench`
was named before measuring. It runs three workloads on the same
optimized build flags:
- `bench_rows`: Links' Data alone in one process. The original derive
  and the adapter's codec.rs over K each run 1,000 rows (every presence
  mask) 1,000 times, in seven alternating pairs with equal checksums.
  Median per row: encode 16.4 ns in Rust against 942 ns in K; decode
  124.6 ns against 934 ns.
- `bench_codec`: the integrated path. A Forest(1000) (1,000 Links rows)
  is saved and loaded 200 times, in seven alternating process pairs.
  Median 370.5 ms in Rust against 764.4 ms in K, and K was slower in
  all seven pairs. Peak resident size was 3,072 KiB on both.
- The unchanged cursor workload serves as a noise control. It was
  inconclusive in the same run (median 61.4 ms against 55.8 ms, with
  pairs on both sides), and an earlier run that day gave 37.8 against
  48.0. The host was shared.

About 2 µs per row (encode and decode) over 200,000 rows each way is
about 0.4 s. That accounts for essentially all of the save and load
gap, so the codec is the cost, not the rest of the load.

[inferred] The binding passes pointers and copies nothing, so the
boundary is small. The time is in the published reader and writer,
which interpret the shape graph on every value and check the graph at
every begin. A derive compiles one straight-line codec per type. Two
options for the separate optimization pass:
- validate the graph once and pass a checked handle;
- specialize a writer and reader per declared shape (a K compile-time
  form of the derive).

By the measurement rule this is a loss: K is about twice as slow on
the save path, so shipping Rust would keep the derive. The port
continues as the brief directs, and the cost is reported to the lead
with the gaps.
