# Planar physics study

## Scope and method

The first workload measures 200,000 validations of the convex square in
tests/topology.rs, with vertex storage allocated outside each loop.
Compare Rust and K durations in nanoseconds within alternating pairs after
one warmup. A repeated Rust run is the noise control. Both check every
result. Neither timed loop allocates. Record the combined high water mark
of the executable. This does not isolate per-arm stack cost. A standalone
comparison cannot qualify the engine for replacement.

The snapshot in vendor/game contains unmodified implementation K sources
of core, math, data, collide, spatial, physics/core and physics/sources. oracle/join.py
selects transitive declarations because the vector and quaternion types
have floating fields and cannot use the integer-only import protocol.
The initial validation slice predated the physics/sources snapshot.
LLP 0041.004 motivates fixed-width indices and charges. The binary32
operations follow examples/game via the published game/math port.
Do not infer the correctness of ABI conversion or behavior from Lean
site counts.

## Sealing

The public Rust harness links the stock release library. The shape
vectors compare the first refusal and signed binary32 input words.
The polygon cross product can overflow even with finite components.
A degenerate edge does not override an earlier nonfinite coordinate.
K validates one record at a time. Rust owns allocator, table order,
sharing and persistence. The adapters are experimental.

All 75 cases passed native optimized, sanitizer, Pilot and Wasm. The
three seeded faults changed 3, 6 and 3 answers. Lean approved 15 sites
and left 16 checked on each target. [Samples](oracle/bench.txt) show
large noise and no basis for a speed claim. The initial linker invocation
failed with "posix_spawn failed: No such file or directory" until clang
could locate the versioned wasm-ld. The benchmark needed CARGO_PKG_NAME
for the components macro.

## Body and solver

The body oracle uses the six spin rates from tumble.rs and four extra
values. The row probes import the block diagonal from tests/unit/relax.rs,
probe the four active sets and the singular fallback, and vary restitution,
softness, joint mode and closing gaps. Private probes are appended in
scratch to the stock declarations, with no replacements in those builds.
The adapter replaces method bodies in a separate copy. Inputs cross the
ABI as records. Mutation checks compile independent renamed clones and
require an observable disagreement with at least one selected Rust answer.
An isolated debug probe initially failed with missing QueryWork and
unknown field counts, because the dependencies were release-mode.
Disabling debug assertions for the private probe matches those libraries.

The first 19-seed run left the sign of the two-point bias undetected.
A soft face still unloaded its first point, so the changed impulse was
clamped to the same zero. The second run left this and the closing-gap
assignment undetected (28/30). Reversing spin with a deeper first point,
and adding a positive gap inside the swept slop, produced different
answers. The next run rejected 30/30 with 437 vectors on three arms and
Wasm. The ABI checks compiled with 325 approved sites and 64 residual.
The private-method comparison is weaker than complete world replay.
The stock earlier_rows assertion fails at line 48 on reserved flags,
which Body::read explicitly rejects.

## Contact generation

The first stock adapter run exercises the methods in the initial 61-call
library. The later contact build additionally moves support selection,
box and general separating-plane scans for ordinary patches, capsule
clipping, segment sweeps and obstacle corner naming into K. Both builds
draw their definitions from the same K files. The latter ABI exposes
point, reach, feature and core separately, including the default second
point. Its support projection compares ordered float bits after zero
normalization. The public shape constructor still owns table allocation
in Rust. Geometry in the test bridge is flattened into temporary words,
so a successful comparison would not establish equal allocation counts.

The first four-fault samples detected missing boundary probes for
subnormal area, zero-angle nonunit input, overflow during prediction and
impulse reuse, pack padding, the second contact gap and the seed of a
single active point. The first expanded hand-seed set missed a clamp and
a motion bit (72/74). The clamp did not saturate on an invalid impulse
and the first two motion cases did not distinguish the boolean operators.
Keep those failures in the history when assessing the vector set.

The local coordinator merge at 9a723f226 added the sources window port
and new core groups. The sources snapshot still delegates registration,
contact-world hooks, receipts and candidates to Rust. The core World
specialization handles Transform and selected resources. Arbitrary
registered saved columns and hierarchy dispatch still require Rust.
The snapshot is vendored unchanged. This crate uses no local substitute
for a missing producer implementation. The two ordinals for a segment
come directly from its receipt. RG_FACE comes from the collide port.

## Scheduling, read and validation results

The K scheduler borrows the body's dynamic flags and a compact twelve-word
description of each row, joins the dynamic endpoints of contacts and
flights, and flattens the island forest. A dense bucket range and enough
credit permit counting. Otherwise the row descriptors merge in comparison
order. Joint identity and the original row index break ties. The grouped
pass calls the unchanged physics-core K colour implementation. A joint
can be emitted before a pending partial pack. Each new batch closes the
pack. The 96 scheduling cases compare every root, every ordered index,
all group words, the scratch charge and the visit counter. The full adapter
still allocates the transport and iterates and scatters in Rust. Direct
unit calls of the old order helper can still execute Rust.

The column probe takes the nested reserved-byte inputs from the earlier
shared fixture and compiles the original validation span with world
lookups replaced by parameters. It also exercises missing and parented
transforms, nonfinite values, invalid kinds, inactive and moving targets,
NO_SLEEP and zero mass. K now agrees on the invalid reserved byte pair
even at the failing earlier-tree assertion. The adapter preserves the
stock error and does not change the archived row.

The earlier differential across 67 operations has 1,545 answers. Each
matched in native optimized, forced-check sanitizer, Pilot and Wasm.
Lean approved 836 of 1,062 sites per target. The remaining 226 retain
checks. Rust's reach scaling uses platform log2. The differential uses
libm::log2f and the corresponding game/math implementation. Of 262
finite positive inputs, 5 platform results differed by one ULP on the
recorded Linux host. The powers of two used by mass scaling are exact.
The private snippets for pair flags, observations, cardinality, impulse
transfer and anchors model expressions taken from the production loops.
These have less independence than the direct Rust method probes. None
of these vectors covers a complete, persistent World transaction.

All 92 hand-seeded changes gave different observable results. The
independent kmutate sample uses seed 1 with at most four changes per
file. It is a sample. In particular, ccd.lsrk contains no operator that
the tool selects. Explicit carrier and displacement seeds still exercise
that file. An additional near-horizontal endpoint witness at the cone
tolerance caught the strict inequality mutation in sweep.lsrk. An idle
lane, an unpaired row with a nonzero cross term and an independent second
gap caught three solver mutations. The equal-time assignment is explained
in mutation-survivors.tsv. The samples leave many failure combinations
unaudited.

## Measured scope

The first run's median durations for 200,000 calls were 16.574 ms Rust,
18.287 ms K and 17.184 ms Rust repeat. Peak RSS was 12,120 KiB combined.
In the second run the respective medians were 8.589,
9.094 and 8.591 ms with peak RSS 12,088 KiB. Both use nine pairs. See
[the initial run](oracle/bench-initial.txt) for the earlier raw samples.
Host load varied significantly. Only shape validation is timed and the
measurement excludes the adapter's short-lived arrays. No whole-step
performance or memory conclusion follows.

## Integration and failure interpretation

The default stock physics suite gave 305 passes, one failure and 119
ignored. The 20 dependent Wharf cases passed. The initial 61-operation
bridge had the same case names, outcomes and normalized assertion text.
The additional 46-case runs used K contact construction and then also K
scheduling. They included ignored cases. Each had 45 passes and the same
failure as the reference. A later run of seven integration files used all
67 operations, with 50 passes, the original earlier_rows failure and one
ignored fixture printer. Counts overlap across these runs.

- earlier_rows.rs line 48 gets Invalid("reserved_body_flags") for the
  first [0, 1] row. The fixture begins 857c737db5c9ef56. The stock pin
  rejects both nonzero reserved bytes in Body::read.
- tests/unit/corpus/scenes.rs line 466 expects a panic for three
  iterations and a limit of two. The helper computes 2 * 1 + 1 and
  accepts three. The ignored control fails without calling the tier.

Both raw failures are retained in evidence.json. Only process IDs and
scratch path prefixes are normalized in the comparisons. No tests or
fixtures were changed. The stock failure and missing generic world and
source ownership preclude a whole-crate rung 3 claim.

## Combined adapter and per-case observations

With all 67 operations linked, the default physics run again gave 305
passes, one failure and 119 ignored across 22 binaries including doc
tests. All 20 Wharf cases passed across eight binaries. The case lists,
results and assertion text matched the reference on both suites. Cargo
used the original test sources. The scratch copy bypassed only the
production operations identified in the ledger.

A separate build marked the first successful return through each planar
binding per thread. Rust captures worker output with the test that
launched the worker. Reading those capture blocks also counts the
unnamed workers in the continuation tests. The ordinary Cargo builds
have no such instrumentation. Among 279 cases in the diagnostic, 249
called K. Of 67 exports, the diagnostic observed 64. It did not see
standalone calls of speed, apply or wide_bytes. Each has differential
vectors and a hand fault. The 279 cases overlap the default and extra
runs. A failed case can still appear in the call log.

The generator-only rolling disc omission case in swept_rest.rs has no
K call. Its nine sibling cases reached K, as did all nine cases in the
separate shared module. The saved-layout controls and several producer
controls similarly run without any planar call. They receive no file
credit. For the long stacks and shared sequence suites the
ledger uses the native results and source call paths. They are outside
the diagnostic. Only the direct cases of each file count for that row.

## Sweeps and additional controls

The bare ignored library run on each arm had 91 successes and seven
failures. The clamp test above accounts for one. The other six unwrap
SWEEP_CASES without a default, which produced NotPresent. Other cases
returned successfully without running their generated inputs. An initial
attempt to set one selection for all families (0..8192) exceeded three
domains. The incident product indexed 8184 of 8184, parallel corridors
indexed 3 of 3 speeds and successive carriers indexed 2 of 2 spins.

The corrected runner reads physics/core/tests/sweep/families.csv from
the pin. It selects the full index range per family and checks the ten
seeded family sizes against tests/unit/tunnels.rs. It runs the 1,087
grid IDs with both 1 and 64 divisions. The 47,192 product, 23 cross
and 8,720 seeded IDs run at one division. This is 57,022 family and ID
pairs and 58,109 runs before capture repeats. Both binaries passed all
66 invocations. The normalized test logs matched. None emitted product-law
lines. The first and last cases of each of the ten tunnel families were
also captured. All 20 geometry files and 20 binary flight traces have
equal SHA-256 on both arms. This compares Rust test results and sampled
trajectories. It does not rerun the separate C++ sweep adjudicator.

Ten ignored cases in durable_save, save_layout, source_ground, sweep and
swept_rest all passed. Of four additional drawn tests, the saved cases
reader and seed zero passed. Two awaited controls failed identically.
Rust physics/awaited.toml documents both. The chain-end crossing in
physics/core/tests/drawn/kept.rs line 670 finds no verdict. The speed in
the warm start control at line 449 rises from 0.0000000105355866253376
to 284057.25. The drawn, ignored unit and default failure outputs are in
evidence.json. Unmodified release allocation and timing tests had nine
passes per arm. Their counts overlap the default suite.


## Compiler 2f0700f0 and shared code

The repeated audit found no planar entry in SILENT-FINDINGS. The joined
library uses u32 vertex and row words, typed constants, a single u64
accumulator slot and no arena or byte matcher. The compiler now rejects
a missing helper. This caught a new centroid mutation whose replacement
introduced a reference outside the isolated declaration set. Using the
centroid itself as the invalid basis keeps the seed executable. No error
or trap earns mutation credit for the explicit seeds.

The imported math declarations still require a join because GMV2,
GMQuat, and GMPose contain floating-point fields. The snapshots under
vendor/game are copied without changes. Base snapshot 006 now supplies
base_log2f, replacing the earlier game/math path. The platform comparison
uses the same Rust reach inputs separately. No shape-table decoding or
serialization is claimed. The saved field derives on the unchanged Rust
side still belong to Rust.

The assembly walk carries its first pose failure in a P2Path until a
contributing solid or owning root requests it. The compound pass sorts
entity indices with pc_merge_rows before accumulating binary32 moments.
The cast gate precedes geometry lookup. Vertex replies contain a binary64
position and a continuation index. The planar point has zero z by
construction. A borrowed slice is passed with the index on every call.

P2Constraint contains the scalar row, its scheduling key, locator and
history. A transition borrows two endpoint values, then returns replacement
state and velocities. In the first mutation sample 17 of 40 changes escaped
the existing cases. The next sample left a signed-zero comparison and a
friction coupling branch. With cross term 0.75 and tangent speed 2.75,
fixing point two at its limit changes the new impulse at point one. A
separate negative-zero input with nonzero second impulse prevented the
early exit and exposed a positive-zero floor in the Rust single-coordinate
solve. The correction is local to that operation. The harness now includes
these inputs and applies an independent skipped-call control to every
ABI entry.

On the new pin the 74 operations account for 2,091 vectors, including 266
scalar row transitions. All passed the three K builds and wasm. The
native ABI comparison rejected all 74 skipped entries, and the three
builds rejected 101 isolated faults. Both targets have 885 Lean approvals
and 264 residual checks. Five of the 262 platform log2 inputs differed
from libm by one ULP on this host. No generated parser or byte decoder
is part of this claim.

The [new paired samples](oracle/bench.txt) for the same square workload
give medians of 8.308 ms Rust, 8.803 ms K and 8.275 ms Rust repeat. The
combined high water mark is 11,968 KiB. The measurement covers shape
validation only. Other workloads were active on this shared machine.

## Counted hierarchy reads

The first full run with the path cursor failed the author's probe bounds.
The spawn workload used 242 probes with a limit of 241 and replace used
151 with a limit of 145. The unmodified shared authoring test at line 374
reported all four paths, “spawn at 8 exceeds its count bound”, “replace at
8 exceeds its count bound”, “spawn at 64 exceeds its count bound”, and
“replace at 64 exceeds its count bound”. The adapter was fetching columns
whose values K would discard. The adapter now reads rigid membership
before asking for a parent and fetches a pose only along a traversed
edge. The cursor still chooses the result, continuation and error. No
probe counter, test or limit changed.

The rerun at 8 and 64 retained roots measured 236 probes for spawn
and 145 for replace in the isolated unmodified cost test. Both limits
held. The default adapter run returned to the same 305 passes, one
failure and 119 ignored cases as the stock planar suite. All 20 Wharf
cases passed. An intermediate driver failed before the isolated runs
with UnboundLocalError for exercise. Renaming the stage runner separated
it from the local single-test import.

After the next integration merge, the 308 game files in vendor include
additional specialized storage and source interfaces. The declarations
selected for the full build did not change. Core/world now selects
registered columns but retains generic storage and callback execution in
Rust. The Drift fixture pages store four numbers per body. The missing
planar owner spans stored body columns, derived proxy state, retained joint
and manifold maps and atomic publication. Source hooks can now select
requests in K. The provider's spatial callback, world loans and proxy
buffers still live outside it.

## Final mutation pass

Adding row identity and the zero correction changed the mutation sites
drawn with seed 1. Another 80 Rust vectors exercise joint rest length,
one-point slop with a dormant second point, the first point exactly on
the contact plane, the full load predicate and the sign of a zero bias.
The updated set has 2,171 Rust vectors including 294 row transitions.
All three native test arms, wasm and the generated native ABI agree.
The independent native ABI test also checks four malformed scheduler
descriptors, accounted for separately. A one-bin scratch input uses
the same Rust single-island ordering, empty group list and charge.
It detects a mutant that demands a bin per body unnecessarily.

For solver/row.rs the public computational entry points and the complete
value representation are in K. The Rust caller still owns its scratch
array. Its mirror of Row maps IDs to borrowed body values, forwards inputs
and writes returned fields. The shared arithmetic expression p2_rhs is in
solver/lanes.lsrk. The 40-change sample on solver/row.lsrk refused 38.
The two remaining edits cannot affect the value passed out of the row,
including zero signs. See mutation-survivors.tsv. For the second argument,
gm_v2_dot starts at positive zero, with each product rounded before the
addition. An exact cancellation is positive zero, and the difference of
two distinct finite binary32 numbers is at least the smallest subnormal.
No negative-zero speed reaches the addition involving that bias.

## Integrated results on the refreshed pin

The check ran in stages with a fresh scratch tree. The independent stock
run used `./check.sh reference`. The other stages were `./check.sh latest`,
`./check.sh extra`, `./check.sh differential`, `./oracle/sample.sh`,
`./check.sh isolated` and `./check.sh report`. The report verifies the
combined source hash, staged K contents, trace and Rust vector hash.
The adapter and stock results match in each of its 16 groups, including
the failing assertions. The final report exited 1.

The latest integrated run passed 305 planar cases and all 20 Wharf cases.
It failed the reserved flags fixture, and the default planar suite ignored
119 cases. The isolated contacts and scheduling runs each had 45 passes
and the same clamp-control failure. The admission tests gave 50 passes,
the reserved flags failure and one ignored case. The separate tracing run
saw K in 249 of 279 cases and recorded 65 of 74 ABI entries. Some helpers
are called internally by p2_update and p2_query_vertex. The trace observes
entry through a binding only. Counts from these overlapping runs must
not be added to the default test totals.

The ignored unit run gave 91 passes and seven failures in both builds.
Six are the unconfigured sweep tests described above. The configured
runner passed all 66 invocations on each side and reproduced the 40
captured files exactly. The other failure is the expected-panic control.
The ten ignored scene tests passed. The four additional drawn cases gave
two passes and the same two failures on each side. All nine release
checks and all three profile checks, including the missing-row control,
passed in each build.

The full drawn test ran the recorded 200,000 within-domain and 20,000
outside-domain scenes in each build. The unmodified checks passed with
zero cause-count differences from the record. The within-domain
summaries contained 793 scenes flagged by stock and 795 by the adapter.
The only differences after removing elapsed durations were that total
and the Slow count and seed list. Stock had seven over-threshold scenes,
the adapter nine. No outside-domain scenes were flagged. The reference
excludes an ordinary one-second timing finding from awaited counts and
includes a stopped worker. See physics/core/tests/drawn/awaited.rs.
The full difference remains in evidence.json. These results do not
establish equal runtime or a causal attribution of the timing difference.

Across 19 implementation files kmutate selected 108 changes, refused
105 and left the three documented equivalents. The default 40-change
sample was used on solver/row.lsrk. Most other files have four or fewer.
The hand-seeded tests and samples cannot rule out untested behavior.

The first repository check exceeded its 60-second budget. The four
component checks passed separately. After merging the coordinator,
`npm run check` passed in 37.68 seconds, including 22 caps tests and
271 LLP documents. The crate remains partial. Cross-target validation
covers the numerical library, not a self-contained engine or the full
architecture digest.

## Independent audit on 9d7587d8

This section supersedes the earlier scalar completion claim and the
numbers above. The [audit response](AUDIT-RESPONSE.md) describes the
regressions, branch changes and reproduction steps. The live row and
body arrays, endpoint selection, velocity scatter and count conversion
for the standalone refresh helper remain in Rust. No implementation
file has a complete claim.

The first solver regression run compared 2,262 Rust cases and four
transport cases through the native ABI and failed on 20 answers. The
generated cross product exposed 4,036 differences, comprising 3,650
normal solves, 168 captures and 218 state transitions. After fixing
the floor, minimum, warm start and response predicates, another case
with a NaN position showed that the order of a maximum matters.
Bounding each length separately preserves the finite operand. The
result now agrees on all 51,350 generated inputs. The Rust code
computes the expected answer for each invocation. This compares the
actual scalar row methods in a scratch module, with no shared result
table or K-generated answers.

A fresh 40-change sample found two additional equality and state
preservation gaps. A rounded equality and two mid-step refreshes
now expose them. The repeated sample refused all 40 changes.
The deterministic sample is limited and can miss other behaviors.

The Rust-free build used a relocated archive with the checked-in
planar sources, sibling game dependencies and base snapshot. With
RUST_TREE empty the resulting joined program was byte-identical to
the one used for integration. The live snapshot check also compares
all vendored game sources, including declarations outside the joined
dependency closure. There is no local replacement for those files.

The trace builds an additional instrumented copy in scratch. It hooks
successful returns in generated C and successful status checks in the
Rust bindings separately. The first observation of an operation on
each thread is sufficient. The case's captured output includes its
worker threads. Rust called 65 entries directly and K reached another
nine internally. The trace reached all 74 across 249 of 279 cases.
Thirty cases have no observation. An operation returning a successful
ABI status may still report a domain refusal as its value.

Nine optimized triples on 200,000 square validations gave median
times of 5.760 ms for Rust, 6.594 ms for K and 5.756 ms for the
second Rust run. The combined peak was 12,136 KiB on Linux. The
[raw timings](oracle/bench.txt) include both orders in each triple.

## Post-merge verification

I ran the full driver in stages. The compiler and reference identities
were read from the environment and rustc at run time. The post-merge
dependency refresh from 74a884c05 changed two files and added four,
bringing the vendored game count to 321. The joined K used by every
integrated build was unchanged. A second full differential after the
refresh agreed with the relocated run on every result. Only commands
and the game snapshot changed. All four base files match 006.

Lean approved 888 sites on each target and left 263 checked at run
time. The final 2,269 Rust cases passed on three test builds, wasm and
the native ABI. Four malformed buffer descriptors were checked
separately. The skipped-entry control rejected all 74 bypasses.
All 117 named changes produced a different result. The final kmutate
samples covered 19 files, 107 refusals, one equivalent change and no
timeouts. The scalar file used 40 mutations. The other files used up
to four each. No fault was available in ccd.lsrk.

All 16 stock and adapted comparisons matched on cases, statuses and
assertion details. The default planar result was 305 passes, one failure
and 119 ignored on both sides. Wharf passed 20 cases on each. The
configured sweeps passed all 66 invocations and agreed on all 40
captured files. The drawn reports matched after elapsed times were
removed. Among 200,000 in-domain scenes the reference itself reported
793 law violations, including seven slow scenes. For 20,000 outside
the domain the report recorded zero. Both builds matched the reference
record. The 220,000 inputs check adjudication and do not establish a
violation-free simulation.

The [full evidence](evidence.json) retains the saved-world, expected
panic, missing sweep environment and two drawn failures. The report
exited 1. All four repository checks passed individually after the
combined command timed out in ref-check. The three small dependency
probes also passed on all three builds. The shape and visitor probes
still diagnose LSR1001 and LSR0005.

## Second review and compiler 91ed8193

The environment had advanced to update 5. The source tree at the
integration merge matched the compiler crates at that pin. I ran the
full check in stages with a separate scratch tree. The second reviewer
reproduced the earlier numerical and mutation results on 9d7587d8.
See the [response](AUDIT-RESPONSE.md) for the two new findings.

The earlier game snapshot compared the vendored files to unrelated
moving implementations at each invocation. The new manifest pins a
publication and authenticates every copied file. An archive containing
only this crate and the base libm snapshot reproduced the differential
without P2_GAME or an explicit RUST_TREE override after the environment
was loaded. I changed a byte sequence, removed a file and introduced an
extra source in scratch. Each substitution was refused. I restored
the copy and all 324 hashes passed. The build with RUST_TREE empty
produced the identical joined K. Every base file matches 006.

### Scalar row ownership

The ownership boundary follows the Rust declarations. SolverScratch
declares the bodies and rows vectors in src/solver.rs. Their lifetime,
growth, order of passes and scheduling are still the caller's. The
465 lines in src/solver/row.rs define the values Axis and Row and the
operations on them. Those values, decisions and writes now have K
implementations. The adapter mirrors caller-owned values across the
ABI. The row needs two cells regardless of the index distance.

| Rust surface | K implementation |
|---|---|
| Axis construction, speed, product and normal | p2_axis, p2_speed, p2_product, p2_normal |
| Row fields and optional coefficients | P2Constraint, P2RowKey, P2Row, P2Impulses and P2Axis |
| width and bears_load | p2_width and p2_bears_load |
| refresh_contact_axes and refresh | p2_refresh with the actual count, p2_update phase 0 |
| capture_point_2d and capture | p2_capture and p2_record_contact, phase 1 |
| warm and solve_inner | p2_warm and p2_solve, phases 2 and 3 |
| bounce_point_2d and bounce | p2_bounce and p2_response, phase 4 |
| apply | p2_apply, phase 5 and inside warm and solve |
| Body borrowing and write order | p2_targets, p2_window and two local P2Cell slots |

Indices follow the same u32 domain as the scheduler and body handles.
The two contact coordinates are the bound in the Rust row itself.
The transport never scans the body vector. The array caller copies
the requested values into slots ordered by body index. The K operation
maps slots to row order and carries out both writes, preserving the
second write on a repeated index. The adapter copies the result back
to the two requested positions. The generated record is transient.
No K or Rust allocation is required in this scalar bridge.

The first sparse probes recorded 2 mismatches on 376 update cases
before the changes. When both indices refer to one body a warm start
applies two sequential kicks, but bounce stages two temporaries. The
new cases use both index orders, nonadjacent slots and a repeated
index. All have direct update and window comparisons. The no-read
tests exercise short-circuiting under the original Rust implementation.
The 60 empty-slice calls and four transport order cases check the body
selection function. The native trace observed the body window in
146 separate cases. This is execution evidence for the scalar path.
The packed driver remains partial.

### Differential and mutation results

The final set contains 2,415 Rust vectors, including 394 update and
24 window calls. The native ABI, optimized binary, sanitizer build,
Pilot and wasm all agree. The supplementary native matrix passed
51,350 cases. Four malformed buffer descriptors were checked separately.
All 76 skipped-entry controls and all 131 explicit faults were detected.
Both Lean targets approved 907 sites with 263 residual checks. Five of
262 platform log2 inputs differed from libm, each by one ULP.

Across 20 implementation files kmutate sampled 130 changes. It refused
127 without a timeout. The [three remaining edits](mutation-survivors.tsv)
are equivalent. The first solver sample exposed two real gaps around
the upper contact bias clamp and the zero-impulse return. Fourteen
new inputs made the dropped guards fail on three and four answers.
Repeating all 40 solver samples left only the equivalent comparison
at zero. The body window sample included 22 guard edits. One edit
swaps equal unsigned indices and all others failed. The explicit
bounce seed initially observed the final cell write, which masked
an earlier difference. The seed now checks the direct row update
before scatter and the window checks the resulting body array.

The paired 200,000-square validation benchmark produced medians
of 10.438 ms for Rust, 11.432 ms for K and 10.449 ms for Rust again.
The combined high water mark was 12,188 KiB on Linux. The small
World, resource and terrain dependency probes passed on all three
builds. The shape and visitor examples still report LSR1001 and
LSR0005. These probes describe remaining integration boundaries.

### Integration, bypass control and remaining failures

I built a separate scratch adapter that left the Rust bodies of
apply, refresh, capture, warm, solve_inner and bounce intact. I ran
the trace against the same Cargo dependencies. The assertion for
missing K returns rejected record_contact, response, solve, targets,
update, warm and window. The ordinary diagnostic build reached
all 76 operations across 249 of 279 cases. Of those operations, 66
were observed directly through Rust bindings and ten only within K.

The report exited 1. All 16 paired groups agreed on case results
and failure details. The reserved-body fixture, expected clamp panic
and two drawn controls still fail on both sides. The six generators
that require SWEEP_CASES failed without it and all 66 configured
invocations passed. The 40 captured files matched. Both builds
passed the nine release and three profiling cases and 20 Wharf cases.

The generated run covered 200,000 in-domain scenes and 20,000 outside
per build. Both passed the recorded adjudication. Completed slow
scenes are excluded by the upstream counted predicate. Seed 111831
crossed the one-second threshold only on the adapted side in this
run. This accounts for the change from seven to eight slow scenes and
from 793 to 794 reported in-domain law violations. Both reports show
zero outside the domain. The diff is retained in evidence.json.

I ran each release test executable three more times with
DRAWN_SEED=111831 and the arguments `--ignored --exact drawn::one
--show-output --test-threads=1`. All six returned success. After removing
the run timer, judge timer and libtest timer, the six outputs matched,
including the reported tick positions, velocities, refusals and clamps.

| Trial | Rust seconds for three runs | Adapter seconds for three runs |
|---|---:|---:|
| 1 | 5.1365 | 7.6852 |
| 2 | 4.4700 | 7.1145 |
| 3 | 4.4451 | 8.5350 |

The initial repository check timed out in ref-check at 60 seconds.
The four constituent checks passed separately and the combined retry
passed in 16.31 seconds with 22 caps tests and 310 LLP documents.

## Update 6 baseline before changing the solver

On 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 I rebuilt both Lean targets,
ran the stock, adapted, differential, isolated and benchmark stages and
regenerated the report. All 2,415 vectors matched on the three arms and
wasm. The native matrix matched on 51,350 inputs. The trace reached 249
cases. All 16 comparisons agreed on assertions and case outcomes including
the shared failures. The saved-world failure still prevents rung 3.
The baseline evidence records the previous compiler for each of the
20 unchanged mutation samples. The next run replaces only edited samples.

## Shared solver storage on 335a4d45

I started with solver.rs and solver/lanes.rs, the two largest unfinished
files. Each still crosses the retained World and contact boundary inside
a substep. Neither qualifies for promotion. The complete scalar row
keeps its previous status.

The generated library has a separate fields.lsrk module with six public
records. The source join preserves those definitions and imports them
into the root. The tests use the same fields as local declarations for
FixedArray. No Rust declaration defines the layout used by K. The Rust
bridge converts into the compiler's binding types and copies the outputs.

| Operation | Fixed vectors | Additional generated inputs | Rust reference |
|---|---:|---:|---|
| p2_arrange | 56 | 2,048 | Root compression, order_rows, arrange and Batches work |
| p2_pass | 32 | 4,438 | Scalar run_solve_pass, repeated as requested |
| p2_sleep | 31 | 4,186 | Inline sleep block of SolverScratch::solve |
| p2_batch | 30 | 2,696 | Pack::warm, singleton warm and wide run_solve_pass |

The sleep block has no independent entry point. A private method in
scratch includes its original text from the minimum buffer binding to
the sleep profiling boundary. The other probes call the private methods
in the reference module. The original sources and Cargo tests stay
unchanged. The generated pass probes vary individual float fields,
including signed zero, infinities, a NaN and a subnormal, then use seeded
mixtures. The packed probe targets both points. Float comparison keeps
all bits except that any two NaNs compare equal per R4.

The small scheduler uses fixed buffers for a one-pack plan. It keeps
the same counting budget, including the 4,096-bucket limit. The arena
path performs stable permutation by bucket and then island, or stable
merging by the reference tuple. It also colors rows and emits pack
indices, occupancy and work. An attempted u32 arena slice produced
LSR0107. Using indexed arenas for the larger inputs removed the need
for the Rust key, counter, color and temporary-order buffers.

The scalar loop retains velocity, impulse and rolling work in K between
iterations. Sleep tracks one minimum per island and examines prescribed
endpoints before publishing quiet counts. The first samples exposed
missing cases for hard joints, bad row endpoints, roots and edges.
A missing first-entity comparison survived the initial scheduler sample.
Eight reversed keys now exercise individual tie breaks. Changing a strict
minimum to an inclusive minimum only reassigns an equal u32.

The first packed comparison differed on 754 of 2,072 inputs. Pack::warm
masks padded slots too. The fix applies the mask to four slots and
scatters velocities only for live lanes. Later probes identified 12
differences in 2,726 comparisons. Unordered tangent diagonals and gaps
need the SIMD positive predicate. Negating the opposite comparison
wrongly accepts a NaN. Six directed examples were frozen. Extracting
one group into p2_group_solve also resolved the Lean loop check.

The wasm suite grew memory during replay, detaching the original result
view. Node first reported undefined where the harness expected zero.
The status and the value in the new view were both zero. The harness
now initializes and checks guard words on either side as well.

### Detecting a return to the Rust solver

For a negative control I copied the implementation, check.sh and oracle
to scratch with vendor linked read-only. I left the four new exports in
the library and changed only the two files below in that copy, taking
their contents from the baseline commit 13dd71d931.

* oracle/adapter/solver.py
* oracle/adapter/schedule.rs

I ran ./check.sh trace with P2_STOCK_TARGET pointing at the original
Cargo test build, P2_SNAPSHOTS at the published snapshots, and a separate
P2_SCRATCH. The same 279 case names and results as the baseline were
observed. The final assertion in oracle/calls.py refused the run with
`AssertionError: ['arrange', 'batch', 'pass', 'sleep']`. Empty-result
injection is also checked separately for each of the 80 exports.
Building with RUST_TREE empty produced byte-identical p2.lsrk, both
graph sources, abi/p2.c and abi/p2.rs.

### Dependencies after the merge

The 549c1a092f merge published snapshot 007. All four vendored base
files already matched its bytes. The final differential run verifies
against that publication. The independent game manifest remains at
513a16a27, the same pin used for the baseline. Later sibling changes to
physics/core include duplicate batch handling and signed-zero selection.
The reported library, probes and vectors use only the recorded copy.

The newer core/world directory can retain column ids and writers.
It still excludes engine writers from the game staging lookup and
limits ordinary fixed columns to widths 1, 4 and 8. The additional
fixed.lsrk test shows both refusals for a 16-byte Velocity2D along
with an accepted eight-byte control. The other probes test retained
resource payloads, producer slot selection and callback selection.
The current physics/sources slot index and terrain operations still
require an owner for the underlying proxy geometry and World loans.

### Update 6 measurements

Lean certified 1,028 sites on each target with 455 residual checks.
The generated ABI matched 2,564 Rust vectors, 29 separately recorded
malformed buffer cases and 64,718 additional generated inputs. All 2,564
Rust vectors passed on the three test arms and wasm. The check rejected
171 named changes. I re-sampled the six edited executable files on
335a4d45 and retained the results of 18 unchanged files on 91ed8193.
The 182 samples produced 178 refusals, no timeouts and four equivalent
changes listed in mutation-survivors.tsv. Types-only files have no
executable mutations.

The instrumented build reached all 80 operations across 249 of 279
cases. Of those operations 69 had calls from Rust and 11 were nested
only. The new entry points arrange, pass, batch and sleep ran in 219,
171, 139 and 215 cases respectively. The other 30 cases include tests
of Rust layout, generator failures and retained state before admission.
No new test file reached all its cases.

For 200,000 square validations the nine-run medians in milliseconds
were 12.758 Rust, 13.176 K and 11.998 Rust repeat. Peak RSS for the
combined process was 12,188 KiB. This measures topology validation.
The full adapter currently converts the entire row and body sets at
solver phase boundaries. The ignored unit run took 874 seconds here,
compared with 454 seconds on stock. These are single runs on a shared
machine. They include the four-worker resting-stack test.

### Final comparison

All 16 groups matched on names, results and assertions. Default
physics had 305 passes, one failure and 119 ignored on each side.
Wharf passed all 20. Both isolated contact runs had 45 passes and one
failure. The admission run had 50 passes, one failure and one ignored.
The six absent sweep selections in the bare ignored run passed with
their configured inputs. All 66 configured tests and 40 captured files
agreed. Both builds passed nine release and three profiling tests.

The full report exits 1. The earlier_rows reserved flags, ignored
clamp panic and two drawn controls failed in both builds. The wide
adjudication passed for 200,000 in-domain and 20,000 outside-domain
scenes on each side. The report diff is confined to the slow category,
its example and the resulting total. There were 794 in-domain findings
for stock and 798 for the adapter, with eight and twelve slow scenes
respectively. Neither reported outside-domain findings.

The printed slow lists show at most eight seeds per build. I ran all
11 distinct printed seeds in both release binaries with DRAWN_SEED
and `--ignored --exact drawn::one --show-output --test-threads=1`.
All 22 tests passed. The paired outputs matched byte for byte after
removing the three run, judge and libtest elapsed values. Times below
are seconds for the three runs, measured on the shared host.

| Seed | Rust | Adapter |
|---:|---:|---:|
| 4863 | 7.090 | 6.857 |
| 12048 | 15.309 | 23.807 |
| 17538 | 7.081 | 9.132 |
| 28465 | 7.120 | 9.165 |
| 109678 | 13.856 | 19.284 |
| 111831 | 6.172 | 9.432 |
| 123234 | 3.722 | 4.363 |
| 123643 | 13.315 | 19.293 |
| 140338 | 11.297 | 16.105 |
| 152324 | 7.835 | 11.357 |
| 177602 | 15.162 | 18.775 |

## Third review on 3214567e

The [audit response](AUDIT-RESPONSE.md) lists the wrong bit, the
rolling boundary, the dependency refresh and the direct-call bypass.
The current [evidence](evidence.json) replaces the Update 6 counts.
I used the Update 7 tools on Linux x86-64 and the unmodified Exact3
fa6a2bcc reference. The game snapshot is 03cc742837, with all four
base files matching publication 007.

I ran the check in stages. The reference and latest builds used
separate target directories. Contacts, schedule-tests and body-tests
used the stock artifacts reported by Cargo. Trace ran in a clean
copy with a separate scratch workspace. I reran differential after
adding the operation 6 boundary, sampled the three edited K files and
kept the earlier 108 trials with their original pins. Bench and
report used these outputs. The two generated test suites require
successful processes and complete test entries under Update 7.

### What changed

The target flag is an input to the K library. Its signed-zero minimum
works with both native Rust conventions on one host. The x86-64
fixture for approach -0 and vn +0 returns +0. Its arm64 counterpart
returns -0. Both are observed as bits, including when the two body
indices alias. The additional cases with gap and depth both -0 in the
soft solve still agree. The scalar row stays partial at rung 1 pending
native macOS arm64 validation. There are 14 other partial source
files at rung 2, 31 replayed tests at rung 1 and 36 entries at rung 0.

Earlier traces counted a successful call inside K as evidence of
reachability. That remains useful for private work reached through
another export, but cannot prove that a Rust caller used its own
binding. Without the capture_point_2d replacement the packed test
still calls K capture through the row. The new direct check fails at
that exact case. In the restored run the per-case operation log was
byte-identical to the previous publication.

### Measurements

The final differential passed 2,586 native Rust vectors and 15
alternate zero ties on the three builds and wasm, 64,718 generated
inputs, 30 separate ABI cases, 80 bypass controls and 174 fault
seeds. The two Lean targets each approved 1,028 sites and retained
458 checks. Both approval counts held. The previous compiler had
455 residual checks. For log2f the platform differed from the libm
reference on five of 262 inputs, by at most one ulp.

All 16 groups matched on cases, outcomes and assertions. The report
still exits 1. Default planar had 305 passes, 119 ignored cases and
the reserved flag failure. Wharf passed 20 cases. Both intermediate
contact comparisons had 45 passes and the clamp control failure.
Body admission had 50 passes, one ignored and the reserved flag
failure. Bare ignored units had 91 passes and seven failures,
including six missing sweep selections. With the configured ranges,
all 66 sweep invocations passed and 40 captured files agreed. Both
builds passed nine release and three profiling tests. Two ignored
drawn controls failed in both.

For nine paired samples of 200,000 square validations the medians
were 5.985 ms Rust, 6.922 ms K and 5.818 ms Rust repeat. The combined
process reached 12,216 KiB. The bare ignored unit run took 406.19 s
for Rust and 571.66 s for the adapter. The shared machine and the
cost of moving solver state through the adapter limit what these
times say about a future K engine.

Wide adjudication agreed with the recorded causes over 200,000
in-domain and 20,000 outside-domain scenes per build. The full
report diff contains the slow counts and examples and the resulting
total. Stock recorded eight slow scenes among 794 findings. The
adapter recorded ten among 796. Neither reported outside-domain
findings.

The two reports printed ten distinct slow seeds between them. I
replayed each in both release binaries with DRAWN_SEED and
`--ignored --exact drawn::one --show-output --test-threads=1`.
All 20 passed. The paired outputs agreed byte for byte after removing
the three-run, judge and libtest elapsed values. The adapter took
longer in each pair. Times below are seconds for the three runs.

| Seed | Rust | Adapter |
|---:|---:|---:|
| 12048 | 12.561 | 20.912 |
| 17538 | 4.993 | 7.131 |
| 28465 | 7.169 | 7.642 |
| 109678 | 12.079 | 16.143 |
| 111831 | 5.175 | 5.778 |
| 123234 | 3.965 | 4.283 |
| 123643 | 9.712 | 12.739 |
| 140338 | 10.328 | 13.492 |
| 152324 | 7.335 | 11.134 |
| 177602 | 11.202 | 18.799 |

## Fourth review on 3214567e

The independent rerun at 31a620780c confirmed the previous scalar row
on native macOS arm64, with 2,601 replays passing on all three arms
and wasm. I promoted that file to partial at rung 2. Persistent
solver storage stays in Rust. This leaves 15 partial implementation
files at rung 2, 31 replayed tests at rung 1 and 36 entries at rung 0.
The following additions ran on Linux x86-64 after that review.

### Segment cover and clearance search

The first lower projection can be unordered even when the opposite
one is negative. A direct call with x and radius both positive
infinity showed that the old early return inverted the wrong
predicate. This is a helper input, outside the finite shape contract.
The inclusive tests now reject unordered projections in either
position. The original zero endpoint case is a separate check gap
on ordinary finite inputs. See [R4-1](AUDIT-RESPONSE.md).

In the CCD clearance search, Hull::separating_axis used to loop in
Rust and call K to find support points and the nearest edge points.
K now owns both loops, the initial candidate, sign, normalization,
projection, and strict improvement rule. It walks the first hull and
then the second. The axis with the largest gap wins. On a tie the
previous direction survives. The new trace expects a direct search
call and the nested support and closest calls in the same case.
Twenty traced cases reached the search and three reached cover.
The Rust caller still owns the vertex tables and the binary64
support-plane calculation for a sampled body.

### Tests and fault controls

Both Lean targets approved 1,051 sites with 458 residual checks. The
native differential matched 2,844 Rust vectors, 15 alternate zero
fixtures, 30 ABI boundary cases and 64,718 generated inputs. Three
K builds and wasm each passed 2,859 replays. The optimized minimum
and maximum probe matched all eight results. Platform log2f differed
from libm by one ulp on five of 262 inputs. The Rust-free source
build produced identical modules, joined K and C and Rust bindings.

All 180 named faults, 82 missing ABI calls and 82 substitutions
of a recorded Rust answer were rejected. The latter are negative
Rust tests and the test process deliberately returns 101. The driver
requires every expected test name and the changed-answer assertion
for each failure. Both independently compiled variants call K. The
ordinary variant must pass first. The [runtime trace](oracle/calls.jsonl)
and installed module checks separately cover the actual scratch
adapter. Reverting bounce_point_2d in a copy failed the module check.

The old quick audit passed m3 on 2,631 inputs. After the changes
the quick audit passed 2,889 inputs on unmodified K. Reintroducing
each reviewer mutation separately produced the following counts.

| Change | m1 | m2 | m3 | m4 | m5 | m6 | m7 | D | n2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Differences | 1 | 2 | 18 | 247 | 43 | 1 | 25 | 2 | 8 |

The old samples lacked input identities. I ran all 24 files again
on the current pin. Fast comparison selects the operations reaching
each file and joins their K dependencies. It stops on the first
difference. Every survivor then runs the full native comparison.
The total was 179 refused and three equivalent out of 182. I used
one job for hull and two for the remaining files. The new manifest
also covers source files that contain no mutation candidates.
No timed-out result can be reused.

### Allocation and timing

The initial allocation probe did no heap work because the ordinary
inputs fit the 1,024-byte inline arenas. I added 300 unused bodies
or identical sort keys per probe to cross that threshold. The
instrumented copy of the emitted runtime acquired 320 blocks in
256 calls. It had two simultaneously live blocks at peak and zero
outstanding after each group. This measures native K scratch only.

The medians over nine runs of 200,000 topology validations were
6.442 ms Rust, 7.643 ms K and 6.473 ms Rust repeat. Combined peak
RSS was 12,256 KiB. The bare ignored unit runs took 539.27 seconds
stock and 580.52 seconds adapted. These measurements include shared
host contention and adapter copies.

### Final comparison

I ran the full check in stages on Linux. The reference and latest
Cargo targets were separate. I used differential, audit, the mutation
driver, trace, the three intermediate adapters, extra, bench and report.
I also ran the standalone build without a Rust tree and repro/run.py.
The five dependency tests passed and the three diagnostics reproduced.
A fresh scratch directory restored all 24 sample records from the new
evidence after validating their hashes.

All 16 paired groups matched test names, results and assertion text.
The combined report exited 0 for parity. Rung 3 remains false. Both
default planar runs had 305 passes, one earlier_rows failure and 119
ignored tests. Wharf passed 20 tests on each side. Both isolated
contact runs had 45 passes and the ignored clamp control failure.
Admission had 50 passes, the same saved flags failure and one ignored
test. The bare ignored unit runs had 91 passes and seven failures.
Six were generators without SWEEP_CASES. All 66 configured invocations
passed and all 40 captured files agreed. The two ignored drawn controls
for warm-start energy and the chain-end crossing still failed on both
sides. All nine release tests and three profile tests passed per build.

Wide adjudication matched the record on 200,000 in-domain and 20,000
outside-domain scenes per build. Both reported 793 in-domain findings,
including seven slow scenes, and zero outside-domain findings. The
reports were identical after removing elapsed times. I ran each slow
seed in the two release binaries using DRAWN_SEED and
`--ignored --exact drawn::one --show-output --test-threads=1`.
All 14 replays passed. The output for each pair agreed after removing
the three-run, judge and libtest timers. The following times are
seconds for three runs.

| Seed | Rust | Adapter |
|---:|---:|---:|
| 12048 | 11.610 | 12.934 |
| 28465 | 7.389 | 7.451 |
| 109678 | 10.807 | 11.083 |
| 123643 | 10.138 | 13.497 |
| 140338 | 9.358 | 12.116 |
| 152324 | 7.916 | 8.331 |
| 177602 | 12.568 | 13.627 |
