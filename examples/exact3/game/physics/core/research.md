# Physics core observations

See [the latest verification](#joint-reads-and-final-verification) for the current compiler, timings and limitations. The earlier sections record successive experiments.

The baseline is 500,000 scratch charges with the same bounded counts,
successes and capacity refusals. Alternate order for eight pairs and
compare elapsed nanoseconds after round zero, including conversion of
the return value to status and size. Both functions use one scalar
result slot and allocate no heap. Process peak RSS includes both loops
and startup. This comparison cannot establish shipping parity.

The reference harness extracts the overflow test from the pinned source.
An explicit division guard in K gives overflow priority over capacity.
After that guard the product and addition fit. This also avoids a missing
Wasm wide multiplication helper. See the lane blocker log. Lean retains
runtime checks. The vectors check the refusal slot as well as the code.

The first timing run gave 806,542 ns median Rust and 1,107,042 ns K
over seven measured pairs. Peak process RSS was 1,998,848 bytes.
The call boundary and conversion are part of the K time.

## Arithmetic

The harness redirects calls made by the pinned arithmetic tests to
recording functions over the unmodified crate. It preserves the panic
assertions and encodes panic as status 8. Additional rotation, tangent,
joint, gravity and support cases check full result words. The adapter
converts the same argument and result fields. The host supplies two
black-box operands for the subnormal environment probe. No allocator is
needed. LLP 0041.001's named constants led to native promotion in this
expression. Locals restored agreement without relaxing a bit check.
The first Wasm suite also failed the Lean cutpoint check at pc_vector.
Naming the loop bounds before the loops fixed it.

Vendor files are unchanged copies of game/{math,core,data,collide,spatial}
at Laser 310118cac0. The join selects only reachable math functions.
The current record import cannot express the private floating point
records or function signatures across this join. No alternate math types
are defined. No host arithmetic fallback is used.

## Admission and integration

All 16 Limits fields and 12 PhysicsConfig fields cross as words. K checks
each in the same order, including the nonfinite coefficient case and
overflow before a capacity charge. The vectors observe the field, the
inclusive frequency bound, counts and limits. Rust retains derived reflection,
enum declarations and label formatting. Both codecs now run in K. The initial integration
failed with E0463 in tests/state.rs until the generated bridge directory
was added to the dependency search path. Core passed 37 tests, including
the negative compilation case. The two physics-sources cases exercise
slots and a negative import. Neither proves a full simulation.

## Four-lane arithmetic

The full special-value table and all numeric second operands reach K,
including the seeded choices that retain a NaN. Comparing raw words
also checks the selected zero sign. The adapter obtains closure results
in lane order. Its arrays and trait methods are still Rust declarations.
No heap is used. 1,121 vectors passed in total and 23 mutations were
rejected. The architecture harness samples each tick immediately after
step, including each altered-frequency run. All 600 hashes per dimension
matched. These traces only replace the adapted operations.

The additional 2D Rust suite reported a pinned fixture disagreement
in raw_worlds_continue_as_the_earlier_tree_stepped_them. Both the stock
build and the adapter returned Invalid("reserved_body_flags") for
resting reserved [0, 1] where the file starts with 857c737db5c9ef56.

## Batches

K sets scratch size, colours rows, reuses next as the fill cursor and
counts each traversal. The adapter owns allocation of the backing vectors
and a native-width projection of the permutation for borrowed slices.
The K capacity record tracks growth of the four logical Rust arrays.
The reported held size excludes additional adapter storage for conversion
and scratch. Actual memory use can therefore be higher. Recolouring the same storage twice matched
each of 10 normal and reversed workloads including empty input. The
test flag requests an extra traversal in K. The stock 2D run
finished with 305 passed, one failed and 119 ignored.

## Wide arithmetic

The K record ABI carries points, support axes and anchors to Rust.
K owns the eight-corner search, ties, signed zero handling and rotation
normalization. No heap is needed. 112 additional comparisons cover
identity and nonidentity frames, underflow, coarse grids and signed
lower bounds. The first dot-product mutation accidentally changed a
vendored expression instead. Restricting the search to the crate body
rejected the intended change. The native traces still match.

## Pairs and impacts

The stock sort tests supply the seeded generators, the sparse and dense
sizes and the overflow key. The K merge is stable over the complete
lexicographic key. It uses an additional linear buffer and skips the
Rust density optimization. The separate counting pass preserves equal
keys. The adapter projects keys before sorting, so it cannot reproduce
side effects of arbitrary key callbacks. Canonical impact validation
precedes sorting, including negative zero checks on decode. The order
test distinguishes 16777216 from 16777218 after coalescing. Contact
reconciliation consumes ordered snapshots in full. The Rust PagedMap
skips shared pages and thus retains a cost advantage. These paths
increase allocation and do not establish cost parity. The 36 additional
vectors and eight mutations passed, including 3,000 pairs in Pilot.

### Convex geometry
K builds a five-word hull header, xyz triples, edge pairs and oriented faces.
The host supplies the vertex list and storage. Nine hull fixtures exercise
rounded, planar, spatial, degenerate and solid features. Across 360
nearest/sweep comparisons the hit flags, travel, witness coordinates,
normals and debug feature counts matched. Five targeted changes were caught.

### Query requests
Ninety request comparisons cover all six variants, malformed coordinates
and distances, planar flattening, boxes of dimension 0 through 3, bounds
and final hits. Thirty-five list operations cover budgets including zero,
signed zeros and tied hits. Mutating the slack initially touched an
unrelated equal literal. The final mutation anchors the expression.

### Edit debts and sessions
The vendored game/data reader, count checks and canonical writer are
joined by dependency. The K preflight records exactly how much the
Rust reader consumed, including its cursor on failure. Truncated counts
and partial u32s differ. One empty checkpoint costs zero even though
retained() includes the supplied native header. Owed vectors cover 77
valid or malformed prefixes and trailing data. Session counters use
exclusive K record updates across the optional debug callback. Boundary
actions remain dependent on World and the tier's mark reader.

### Dependency refresh at a4758abd
Vendored the updated data, spatial, collide and game/core implementation
groups unchanged. Adopted base order from snapshot 003 for permutations.
Its scalar comparator cannot replace compound rows or counting passes.
Game/core has paged *declaration* validation and staging utilities now,
but no K interface for typed world access, marks or retained map traversal.
The record import change at dc92ac9b covers public integer fields only.
The shared geometry and settings functions still need a join.

### Included tier modules
The archived private Rust functions are compiled verbatim from the pin
for small comparisons, with Vec3 body projections for straight paths.
The adapter replaces bodies in the copies included by both tiers. Both
library suites run unmodified, including the 64-body pile. The inactive
plane transfer sign change survived 250 final-answer tests. A vector
taken from Rust's inner transfer now checks both the first release and
the surviving impulse, killing this mutation and a reversed minimum.
The 301 comparisons also cover near-parallel planes, the full positive
binary32 inverse-mass range, support states, clocks and closing faces.
Projection uses dense scratch sized for all planes, which can require
more memory than Rust's incremental active set. No performance parity
is claimed. The final vectors also exercise query filter and leaf choices.

### Saved rows and authoring
Thirty-three layouts use raw scalar leaf words in declaration order.
Options retain fixed slots internally and omit absent payloads on wire.
Rust supplies Named and Data metadata and retains the actual typed store.
The adapter for indexed rows currently serializes them to project leaves.
It allocates and does not establish the original steady-state allocation
contract. Pose comparison uses numeric equality and canonical signs. The
primitive collider stand-in follows collide's sphere, capsule and half-box
variants and defaults (layer 1, touches all). The vendored collide K has
placement math and filters but no typed Collider constructor. The shared
identical-write tests execute in both tiers. The following section describes the profile, manifests and cold traversal.

### Registration, profiles and cold traversal
K emits and validates the shared, dimension and rolling list commands
using game/core's page-declaration checks. Rust supplies typed list
constructors. Profiles use sorted phase rows and a text buffer. A pair of
u64s keeps Rust's u128 nanoseconds. The deterministic clock vectors and
a separate Instant smoke test exercise accounting and printed partitions.
The cold rebuild cursor requests low lookup, candidate lookup, subshape
seek and a terminal low check through explicit actions. Every attempt
consumes one quota slot, including empty ranges. 108 cursor comparisons
cover pending, exhausted, resumed and empty scans. The adapter drives
the original world callbacks. ColdNeighbors still retains its host Vec.

The additional 3D durable_save check failed on the original too. Both
sides printed byte-for-byte identical left and right arrays, respectively,
in the failure at shared/durable_save.rs:132. This comparison is recorded
as a failure on each side in evidence.json. The default check compares
outcomes without counting either as passing. Extended runs return Cargo's
failing status and preserve all paired assertions.

### Held contacts and rounding
The initial binary32 impulse, the fallback projection, opposite incident
planes and the loaded contact walk now run in K. One pass builds row
adjacency in reverse visitation order. A breadth-first walk stops at
fixed bodies, which may occur in more than one component. A 64-body
loaded column exercises this through the unmodified tier tests.
The projection compares all output bits on 250 direct cases. The
temporary held graph uses separate host allocations on entry. A caller
still supplies carrier speeds, body properties and the live loaded flag.

K controls the 64 turning intervals, bisection, the last adjacent pair
of clocks and prescribed endpoint walk. World lookups, support geometry
and dimension-specific placement remain in Rust. The first probe of
terminal work reported 33 failures out of 50 cases because the harness
compiled a private test-only increment out of its Rust capture. The
collector now retains that increment. The K comparisons and count
expectations stayed in place. Time and operation-count results agree.

### What the evidence covers
The original source is immutable. The Rust collector links the original
crate for public items. For private functions included in the dependent
tiers, the collector extracts function bodies or decisions from the pin.
A scripted clock, supplied support values and minimal projected bodies
let these computations run independently. The scripts live in oracle.
The tier tests and step traces are the checks with the actual solver,
world and shape data. They test a mixed system. They cannot establish
a Rust-free world, steady-state allocation bounds, or tick-by-tick
agreement on every host. The native machine and Node Wasm replay are
the only platform executions here.

The first 159 game files were copied at e1c90be60. Base order
snapshot 004 supplies the mover permutation. K owns compound-key sorting,
total ordering, checked arithmetic, packed cursor actions, dense binding
storage layout and a sorted profile directory. The original stable
mappings and typed resource identities require game/core. Some host
types and collections persist between calls, so their rows stay partial.
This earlier K implementation had 3,450 lines excluding vendor
and replay scaffolding. The adapter and collector sizes are in README.

### Dependency refresh at e1c90be60

The second refresh brought 159 game dependency files, including the
updated game/data about implementation. The optional GDOrder index
cursor is outside the fixed-row codec join. Base snapshot 004 has the
same order implementation. The refreshed production join has exactly
the same SHA-256 as the one verified on compiler 378c10b8. The record
import limits still require a join. All vendor files are byte copies.
One upstream file, game/core/tree/index_types.lsrk, has an extra blank
line at EOF reported by git diff --check. The copy preserves it.

Game/core now offers an unsigned 64-bit numeric key and u32 values in
pages/map.lsrk. A contact pair needs 128 key bits and a manifold needs
192. Replacing the key with a truncated word or a digest would change
total order and identity. World boundary exposes tick frequency and
duration. Typed marks, typed registration and the retained compound
map remain outstanding. Game/collide offers a contact validator and
sorter. Physics computes the ordered difference of two sets before
publication. Its own Pair constructor accepts a different error and
writes both endpoints. The typed Collider constructors and defaults
are still host entries in the collide interface.

### First independent mutation pass

The main collector yielded 2,535 comparisons and the gate rejected 107
hand-selected changes. A second pass used kmutate seed 1, four faults
per implementation file with candidates. The shared types file had
none. The [first sample](oracle/audit-first.json) rejected 64 of 96. The 32 survivors included
missing ABI refusal cases, inactive release counters, the cold seek at
the end of a subshape row, an exact zero gap between crossing edges,
the witness for an initial overlap, and the angle between opposite
representations of one quaternion. One fast clamp test had also been
selected for a different module. Its actual owner is held.lsrk.

The original second pass used the same 96 file, line and substitution triples.
Adding 15 private-state and boundary tests and selecting the fast
clamp vectors for held.lsrk caused all 96 to be rejected. The per-file
audit uses laser run. The 15 tests themselves passed the three native
arms and Node Wasm. The sample is finite. It gives no assurance about
faults outside its scope. No equivalent survivors were waived.

On compiler 378c10b8, Lean approved 1,049 of 1,623 sites for each
target. The other 574 remain checked. The earlier alternating benchmark
recorded 656,625 ns for Rust and 1,937,958 ns for K after warm-up,
both medians of seven. Peak RSS for the combined process was 1,998,848
bytes. Raw [samples](oracle/bench.txt) show the spread under shared
machine load. This is the 500,000-charge workload only. Full steps
also allocate at the FFI boundary. For example the first 3D optimized
allocation suite took 125.04 seconds with the adapter and 10.28 seconds
in Rust. These are single test-suite durations, with no load control.

## Runtime join on 2f0700f0 with Rust 1.100.1

I refreshed the five game dependencies at 9a723f226. The 222 game
files are unmodified copies. The extra page hook and turn code still
takes a numeric sort word and a slot. It cannot represent the full
physics keys. Base 004 supplies order and text. The full concatenation
also carries the self-contained number file from base 002. Its
base_digits function is identical to 004. Version 004 of the number
module uses a project import, which cannot occur in this single file.
The smaller runtime join uses neither the number parser nor the
optional text and placement helpers.

After the complete run on 378c10b8, the shared pin changed to
2f0700f0. The earlier receipts are in commit a465be3f2. The stack
option now uses the checked single argument. Typed f32 locals are
still valid and both the runtime and full join have the same site
counts as before. The new typed page hooks still request keys from
the store. Neither private tier supplies the missing placement,
query or solver operations. The planar port has input validation and
vector operations. The spatial port has a shared schema.

The original module inventory could not resolve gm_lerp, gm_sqrt and
gm_sin_cos in unused vector helpers. I supplied the upstream definitions
and closed the extra dependencies of unselected data and collision
functions. A direct concatenation now verifies for both targets with
2,047 of 2,950 sites approved. The three manifest tests cover vector
interpolation, length, rotation, decimal formatting, UTF-8 rejection,
substring matches and component bounds. The runtime join checks for
duplicate declarations. It contains no variable-needle equality,
signed 64-bit slices or portable arena allocations in the physics code.
Binary32 coefficients use typed locals in arithmetic. The Wasm replay
has an explicit 1 MiB stack. Large dynamic storage uses borrowed slices.

### Runtime ownership

The closure protocol separates a snapshot and its completion. WorkCell
publishes only a returned update, so a panic cannot overwrite a nested
write. K requests lane callbacks in order. The Batches owner publishes
order, spans, retained sizes and visits. The profile requests backing
storage and times, orders output and identifies the first failing
phase. Only clock acquisition and output formatting need the host.

K computes the requested shape slot and hull storage before it consumes
a completed shape. The hit permutation tells the caller which rows to
retain. The registration table generates the constant Rust declarations
and K separately issues the runtime registration commands. The
settings adapter uses a tagged status for bounds and frequency failures.
The game/data derives supply metadata in a private namespace. Every
public fixed layout reaches the K encoder and decoder in the overlay.
The first run stopped in the adapter with
`FileNotFoundError: [Errno 2] No such file or directory: 'schema.lsrk'`.
The generator now locates the schema relative to its own source.

For generics the host executes opaque Default and comparison calls.
The K heap cursor requests comparisons and swaps one at a time.
Fifteen cases compare the sequence of Rust comparator calls as well
as the resulting order. The specialized counting pass still projects
keys ahead of time. The tier resource probe stops at the first missing
row. K selects checkpoint, restore, load and invalidate actions.
All nine Indexed implementations compare projected rows in K. The
world and the private solver still hold the actual objects.

K selects initial velocity, motion resets and rolling admission.
A kinematic step requests push capture, execution, then drain even on
refusal. A query chooses between the retained scan and fresh reads,
charges work and orders visits. Swept refusal distinguishes direct
prescriptions from a carrier or a fixed root. The clamp requests a
carried sample before testing for a stationary clamped body. The tier
still computes the actual sample and applies velocity changes.

### Measurement

In the updated [benchmark](oracle/bench.txt), the median after warm-up
was 661,459 ns for Rust and 1,108,167 ns for K. Peak RSS was 1,998,848
bytes for the combined process. The eight checksums agreed. Substantial
variation between rounds precludes a reliable speed comparison.
Both targets approved 1,082 of 1,695 runtime sites with 613 residual
checks. All 2,599 captured vectors passed the three native arms and
Node Wasm. The gate rejected 107 manually seeded changes.

### Which tests enter the K library

An extra build records a test thread's first successful return from
each generated binding. This leaves the normal test executables and
allocation checks uninstrumented. The first census failed the runtime
condition for physics-sources even though its two Rust tests passed.
It had no call to K. The slots case stores manifold keys. K already
had the canonical codec for that row, but derived Rust code was still
writing those bytes. The overlay now routes all six fields through
pc_row_encode and pc_row_decode, including the reader's error position.
The same unmodified case now records both calls. Its negative import
doctest remains a compile-time check.

The core run showed 31 test threads crossing into K. The page-copy
test reaches pc_row_encode. Two page sizing tests stay in Rust,
two sibling tests exercise other packages,
one case checks the collide-owned Contacts codec and one doctest
expects compilation to fail. None of these six is counted as runtime
proof. A file with even one Rust-only case stays uncredited. In the
shared query oracle, two spatial-only tests return immediately in 2D.
The 3D run supplies the actual inputs for both.

The profile initially returned a single boolean on failure. That lost
the phase needed by the negative solver tests. K now distinguishes
the manifold and point totals, then selects the failing phase in
substep-major order. The Rust collector captures this order on the
pinned implementation with a scripted clock. Rust still obtains
Instant readings, supplies backing storage and formats the messages.

### Downstream failures at the Rust pin

Both final full commands exited 101 on both builds. All 425 planar
outcomes and 626 spatial outcomes matched, including every sorted test
name and the complete assertion text. Extended mode deliberately
returns this failure. The two stock suites had the same failures before
introducing the ManifoldKey binding. No fixture was rewritten.

| Package | Passed | Failed | Ignored | Failed case and output |
|---|---:|---:|---:|---|
| 2D | 305 | 1 | 119 | earlier_rows.rs:48, raw_worlds_continue_as_the_earlier_tree_stepped_them. The first differing text at offset 24 is Invalid("reserved_body_flags") for resting reserved [0, 1]. The fixture expects 857c737db5c9ef56. |
| 3D | 459 | 2 | 165 | shared/durable_save.rs:132, the_earlier_builds_hull_save_continues_each_tick. The left and right arrays contain 5,318 and 5,733 bytes. First difference at offset 1,788. |
| 3D | | | | observe.rs:553, saved_worlds_continue_with_the_pinned_observations. The generated-4 loaded boundary arrays contain 5,143 and 5,544 bytes. First difference at offset 882. |

Offsets are zero-based. The [paired logs](oracle/extended.json) preserve
the complete assertion strings. The extra query and layout targets ran
12 and one ignored case respectively per tier. Neither this comparison
nor the sampled tick hashes establishes cross-platform determinism for
a full native or Wasm game. The host here is Apple silicon. Wasm ran
the vector suite and the private tests in Node.

The separate [kept-scene run](oracle/drawn.json) enabled the ignored
tests in drawn/kept.rs. It returned 101 for each package. Stock and
adapter matched for all 26 tests per tier. In 2D, 24 passed and
two failed. In 3D, 25 passed and one failed. The planar chain-end
judge returned `[]` at kept.rs:670. The warm-start assertion at
kept.rs:449 returned `284057.25 after 0.0000000105355866253376`
in 2D and `384018.8125 after 0.000000018655555322766304` in 3D.
These are additional known failures outside the default Rust run.
The full wide draw, service loop, and sweep-product matrix have no
coverage claim.

### Mutation audit after expanding ownership

The audit before the independent review rebuilt all 26 implementation
modules in separate kmutate copies. Each unchanged copy had to pass
before seeding. The command joins the K sources and replays the
relevant committed answers and private checks with laser run. Seed 1
tries up to 40 edits per module named by a complete source row, and
up to four in each remaining module. The shared types file has no
eligible edits.

An invalid registration group and insufficient command space had
always been tested together. The mutation changing the first
disjunction to a conjunction survived. Six slots now isolate group
validation and a sentinel checks that failure leaves the destination
alone. Other additions cover partial entity keys on encode, default
and missing rows, rejected projection scratch, inactive movers,
carried displacement, and the relative order of heap comparisons.

The earlier run refused 507 changes out of 519. All twelve surviving
changes have [specific equivalence arguments](mutation-survivors.tsv).
There were no timeouts. That file also retains explanations from
earlier samples. A sampled mutation pass leaves untested alternatives.

### Remaining costs and coverage

The release allocation checks passed seven cases per tier on each
build. The harness timings in seconds on this host were as follows.

| Compiler | Planar stock | Planar adapter | Spatial stock | Spatial adapter |
|---|---:|---:|---:|---:|
| 378c10b8 | 2.72 | 25.91 | 12.30 | 159.37 |
| 2f0700f0 | 1.92 | 20.43 | 9.75 | 125.07 |

These single runs include solver and temporary projection work. The
shared machine had variable load. These measurements do not identify
the cost of individual bindings. Repeated row serialization and dense
scratch remain candidates for further measurement.

The [ledger](coverage.csv) retains separate credit for each of 87 files.
Twelve source files have complete implementations. Ten have integrated
K operations with remaining Rust ownership. The two const interfaces
need a constant-capable binding. The state and boundary files need
persistent ordered pairs, manifolds and typed marks. The capability
reset needs the live tier cache. The five tier includes still require
private body transactions, prescription integration, proxy traversal,
placed supports and carried flight samples. None of these mixed rows
establishes a complete Rust-free solver.

The earlier call trace recorded at least one successful K return in
31 core cases, the runtime physics-sources case, 149 of 154 selected
planar cases and 151 of 154 selected spatial cases. The remaining
five planar cases include two spatial-only checks that returned early.
The [trace](oracle/observed.json) supports 36 replayed test files and
leaves 29 uncredited. Both builds agreed on all 1,051 default outcomes
and 52 kept-scene outcomes. Extended mode returned 101 for the stock
assertions listed above.

## Clean checkout audit

The ledger now uses newline counts from the pinned files. Across 87
paths there are 27,186 lines. The 12 complete source rows account
for 2,387 and the ten mixed rows for 3,450. The 36 replayed test files
have 11,569 lines. The 29 test files without full replay have 9,780.
The count in the original assignment included an empty segment after
each final newline. No path was removed.

The first checkout audit archive stopped with `AssertionError: if lo>=budget:`.
Widening the hit budget had changed the spelling of the comparison.
The seeded mutation now changes the same inclusive guard using the
widened operand. A separate K-only experiment omitted every previous
receipt and exposed a missing-file error in scratch cleanup. After the
fix, the archive containing only the listed K sources, manifest and
four scripts built both targets with both Rust root variables unset.

A saved impact list needs two kinds of checks. Each record can fail
while being read, but ordering and sign checks on the complete list
must wait until the last field has been read. K now reads the count,
requests space for complete records, reports a truncated field or a
negative-zero impulse at the original byte position, then validates
the complete list. A malformed count cannot inflate the request past
the bytes present. The generic writer, map roots and collection storage
remain in Rust. The adapter uses no serde derives.

The seeded comparison ran one million cases on each of 33 fixed
layouts, then another million each for saved edit records and impact
lists. For impact lists the counts were 300,449 successes, 320,474
truncations, 169,375 count errors, 35,167 invalid impulses and 174,535
ordering or canonicality errors. It matched the stock reader on all
five outcomes, offsets, consumed lengths and accepted values. The
arithmetic replay allows different NaN payloads. Serialized bits and
signed zeros stay exact.

The runtime probe intercepts the generated safe entry before it calls
K. In the ordinary observation run each successful return is associated
with its libtest thread. In a separate process per entry a selected
test repeats with that entry forced to return a contract error. A
fault counts only if it leaves a marker naming the skipped function
and the corresponding test fails. This keeps compile failures and
empty test filters from masquerading as detected faults. The normal
library, allocation checks and state hashes use plain bindings.

An initial probe looked up the fault name in the process environment
on every solver call. That made the workload tests much slower.
Caching the selected name comparison per entry in each short-lived
process removes that repeated host work. Extra public calls exercise
empty batches, out-of-range access, ordered arithmetic panics, segment
distance, manifold keys and impact reads on both versions. A separate
test drives the same terminal clock adapter as the tier through the
stock clock loop with controlled gap samples. Its claim remains at
the differential rung.

The current benchmark covers 500,000 scratch charges. Excluding round
zero, median times were 848,000 ns for Rust and 1,158,208 ns for K.
All paired checksums agreed. Peak RSS of the combined child was
2,015,232 bytes. The driver uses the child resource counters, converting
Linux KiB to bytes. These measurements are from macOS arm64.


The expanded sample exposed a heap cursor mutation that stopped
making progress on an empty heap. The private test now checks the first
comparison of a six-element heap before running the empty case. A
second finding concerned two less-than comparisons on a single line
of contact reconciliation. Comparing the low handles inclusively can
invert the event order for a shared low handle. A test checks both
events in that order. Comparing the high handles inclusively is
equivalent because an identical pair has already continued. Separate
lines now give those mutations distinct identities in the audit.

The aa1a78cb3 merge refreshed the game/core snapshot. All 250 game
sources and three base files match their source snapshots. The runtime
manifest still uses game/core page registration. The additional files
do not supply the missing tier-specific transactions or map keys.

### Verified default gate

Two independent archives of 4e2e3db63 produced identical runtime
source digests, decoder outcomes, vector counts, architecture hashes,
mutation verdicts and bypass exit codes on macOS arm64. The default
gate exited zero and preserved all 30,253 archived entries checked by
the inventory. The checker can also start with no prior receipts.

The runtime join approved 1,087 of 1,704 Lean sites on each target.
The full manifest plus its tests approved 2,062 of 2,972. All 2,599
vectors, 25 private checks and three manifest tests passed the native
arms and Wasm. Both production-tier traces agreed with Rust at all
1,200 post-step hashes. The Wasm comparisons use the K vectors.
The full production simulation runs on the host.

The [audit](oracle/audit.json) evaluated all 26 local modules at seed
one with a maximum of 40 faults each. The shared types file had no
candidates. Of 951 faults, 932 were refused and 19 matched documented
equivalences. No mutant timed out. The 107 targeted changes were all
refused. This is a sample of the possible faults.

All 171 separately bypassed runtime entries caused failures. The
static call graph from those entries includes every local K function
except the filter constant and the separately replayed shape-source
constructor. Reachability alone cannot establish that every branch
executed. The [per-test log](oracle/observed.json) records direct
returns. The row ledger separately records which operations and tests
have integrated coverage.

### Extended checkout comparison

The extended run preserved all 30,253 archived entries. Stock and
adapter produced identical results for all 1,051 default outcomes,
the additional queries and layouts, 22 supplemental cases per tier,
the prescribed families, scene recorders, retained allocation tests,
profile negative controls and 52 kept-scene outcomes. Exit 101
preserves the three stock default and three kept-scene failures
listed above. The reference failures and stock test lists were
unchanged from the preceding run.

The seven retained allocation tests in each tier passed. The planar
run took 2.48 seconds in stock and 24.04 through the adapter. The
spatial run took 11.62 and 150.93 seconds respectively. These are
single observations on a shared host. The current adapter is slower
on both measured workloads. Linux x86-64 was unavailable in this lane.

## Audit repairs on 91ed8193 and verification on 335a4d45

The [response](AUDIT-RESPONSE.md) maps each audit finding to the
implementation and its counterexample. The following observations
supersede the earlier dependency, coverage and call totals above.

The new game dependencies are byte copies of the merged tree at
b6a8643bd. All four base files match published snapshot 006. The
full-catalog build needs fields, number and text. Only ordering is
in the runtime join. The old text table differed on 41 upper or lower
mappings, including U+0277 to U+A7DD. Exhaustive single-scalar
comparisons now agree. This test does not claim exhaustive coverage
of context-sensitive strings.

The buffer layout includes logical boundaries that a slice bounds
check alone cannot enforce. A duplicate ID can advance a cursor
past the logical end even when the resulting word is still inside
the starts array. The test checks for an explicit refusal before
the write, along with the successful duplicate cases and reuse after
shrinking. The reference comparison checks logical retained bytes.
Actual allocations include transport vectors, as before.

Equal floating-point values can differ in sign. The reported Linux
bounds were reproduced by testing the old K against the audited
bits. The local Rust binary kept negative zero in the same minimum.
The join selects the comparison rule for its architecture. Running
a million requests against the local reference also found a zero
sign error on a collapsed axis of a nonempty region. I added a
direct check of the stored corner. A separate local experiment
compared 150,000 four-lane bias packs against Rust including mixed
special values. All 600,000 lanes agreed, including 79,497 zeros.
The committed comparison retains the distinguishing inputs.

Eight rounds of 500,000 scratch charges produced the same checksum
on each side. The medians excluding the first round were 848,125 ns
for Rust and 1,166,500 ns through K. The benchmark child used 1,998,848
bytes peak RSS. The machine was shared during the run. The measurements cover
only the scratch-charge loop. See [rounds](oracle/bench.txt).

### Final paired runs on 335a4d45

The [evidence](evidence.json) was generated from archives of
ede540b861a61dd3607b77fdf7bc21198364ae64. Each retained 51,378 entries
with identical before and after inventories. The ordinary gate passed.
On native64 and wasm32 the Lean checker approved 1,087 of 1,706 sites.
The 619 residual checks stay live. The full inventory resolves the
single decimal import from the preceding public fields declarations.
Both the raw inventory hash and the resolved source hash are recorded.

Both runs agreed on the 2,599 vectors, 35 million reader cases, 1,200
step hashes, 120 targeted mutation verdicts and 286 individually
rejected bypasses. The [sampled audit](oracle/audit.json) rejected
934 of 951 edits across 26 modules. All 17 surviving edits have
documented equivalences. None timed out. The ordinary gate also ran
25 private boundary tests and three full-inventory tests on native and
Wasm. The dependency tree consists of 280 game and four base files.

The full [tier](oracle/extended.json) and [kept](oracle/drawn.json)
runs returned matching failures. The combined extended gate preserves
exit 101. The 2D default results were 305 passed, one failed and 119
ignored. The 3D results were 459 passed, two failed and 165 ignored.
The kept scenes had 24 passes and two failures in 2D and 25 passes
and one failure in 3D. The extra query and layout cases, prescribed
families, recorders, supplemental tests and solver negative controls
all matched. Each tier passed seven release allocation cases. This
run took 2.08 s for Rust and 26.74 s for the adapter in 2D, and 9.67 s
and 153.63 s respectively in 3D. The adapter is slower on this workload.

## Previous verification on 3214567e before the last review

The integration tree at e8e8008207 supplied 325 game sources and the
four base inputs from snapshot 007. The snapshot change affected the
marker alone in this crate. I reproduced the original failure, refreshed
the lock and tested the published comparison and the detached digest
check. A deliberate edit to the detached order module failed as expected.

### Two kinds of zero

The previous join read the machine running Python. On an ARM Mac this
made Wasm use the native ARM rule for equal operands. A comparison with
Rust built for wasm32 exposed 12 differences on 24 inputs. The sign
of zero changes the raw bytes even where equality holds. The two joins
now select their rules independently. On this machine the native source
digest begins a3e17c58 and the wasm32 source digest begins 17d8d28b.
The [target comparison](oracle/target.mjs) runs both Wasm libraries and
checks every result word against the committed Rust vectors. There were
no differences. This earlier run did not exercise Linux x86-64.

For quaternion canonicalization the sign of the first nonzero coordinate
decides whether to negate the whole row. The previous test corpus did
not distinguish y and z. The new corpus covers opposite signs and z
alone, including paths entering via pose validation. The native library
also matched 28,561 Rust quaternions. Both sign substitutions now fail
the math and pose replays. The [audit response](AUDIT-RESPONSE.md)
describes the other distinguishing inputs and equivalent edits.

### Owed records and retained data

A direct Owed and a versioned capability blob share two counted runs.
Only the blob permits no bytes or a version mark. The K reader performs
a preflight. It can skip a record without allocating IDs, or ask for the
exact combined count before publishing either run. K now copies both
slices for a typed checkpoint and rejects a wrong output length before
writing. The public test also reads a saved field order of 2, 0, 1. K
selects that path and game/data runs its evolution cursor. Private
tier invalidation, typed metadata and backing storage stay in Rust.
The local nested arrays in Update 7 do not provide a persistent Vec.

### Ordinary check and storage measurements

The default check ran on an archive of 3b704c5960. It requires a complete
Laser v2 result for each named test file, including negative tests.
A separate archive of e6c6785849 ran the extended check. The only changes
between these two archives were documentation and the strict v2 report
checks. The source, tests, vectors and compiler were identical. K alone
built with both Rust roots unset. Both targets verified 1,091 of 1,714
sites with 623 runtime checks. The ordinary check passed the following
comparisons.

* All 2,623 vectors, 25 private tests and three full inventory tests
  passed on the three native arms and Wasm.
* 36 million decoder outcomes, 2,224,128 case mappings and a million
  requests agreed. The 20,000 batch sequences included 14,510 paired
  panic and refusal outcomes.
* The 107 seeded regressions and 19 audit edits were refused. Of 951
  sampled edits, 935 failed and 16 were equivalent. Five changed
  modules were swept on 3214567e. The remaining 21 retain the earlier
  pin in [the receipts](oracle/audit.json).
* The ordinary adapter ran 37 core, two source, 143 selected 2D and
  222 selected 3D tests and two profile and terminal probes. The
  hash comparison matched all 1,200 steps. The instrumented run
  separately passed 154 selected tests in each dimension, rejected
  290 bypasses and detected six corruptions of successful K results.
  The 12 public probes also ran against stock.

The [microbenchmark](oracle/bench.txt) matched checksums in all eight
rounds. Excluding warm-up, 500,000 charges took a median 851,916 ns
in Rust and 1,185,041 ns in K. Peak child RSS was 1,998,848 bytes.
Two rounds exceeded six milliseconds for one arm on the shared host.
This measurement does not estimate whole-solver throughput.

### Extended comparison on 3214567e

Extended mode returned 101. Both sides produced the same six assertion
failures as the previous run. The [full 2D suite](oracle/extended.json)
had 305 passes, one earlier-save failure and 119 ignored tests. The 3D
suite had 459 passes, two save failures and 165 ignored. Including ignored
[kept scenes](oracle/drawn.json) gave 24 passes and two failures in 2D,
25 passes and one failure in 3D. The failing cases concern the chain end
in 2D and warm-start speed in both dimensions.

Each dimension also matched on 12 query tests, one layout, 22 supplemental
cases, two prescribed sweeps, a scene, a profile control and seven release
allocation tests. The allocation tests took 2.67 seconds for stock and
27.73 seconds for the adapter in 2D. In 3D they took 12.20 and 175.42
seconds respectively. The added conversions remain expensive.

All 60,675 entries in each git archive kept their original hashes, symlink
targets and modes. The two runs agreed on the K inputs, Rust vectors,
decoder outcomes, step hashes, mutation results and bypass failures.
The [evidence](evidence.json) contains the extended results. No ignored
test is counted as a pass. The ledger credits 36 test files and leaves 29
uncredited. The blockers include the four portable buffer limits, two
constant or metadata projections, two typed map and change interfaces,
and six private solver or tier operations.

## Verification after the independent audit

Both archives use e9976314de with Laser 3214567e and Rust 1.100.1
at Exact3 fa6a2bcc. The integration tree aa4e82d684 supplied 430 game
modules. All four base dependencies match snapshot 007 by bytes,
including number and text. An edit to order failed the detached lock.
The detached K-only build with both Rust roots unset and the ordinary
gate passed. Lean approved 1,092 of 1,730 sites on each target. The
remaining 638 checks stay active. Native arm64 source starts with
digest 8ea446f6 and the wasm32 and x86-64 source with ee74d94b.

### Runtime zeros and replay inputs

On x86-64 the literal Rust expression for the smallest subnormal
contact-bias case folded to positive zero. Both live implementations
return negative zero. Passing the tuple through black_box preserved the
runtime operation in an optimized build. I ran the x86-64 Linux binaries
under Rosetta for Linux in a local arm64 VM. [The original and corrected
results](oracle/linux-edges.json) include all four min and max pairs.
For equal zeros with different signs, the optimized x86-64 probe chose
the second operand in either order. ARM chose negative zero for min and
positive zero for max. The complete checks ran on macOS. The Linux run
covered the edge suite alone.

At the chord boundary a negative speed with zero distance, zero spin and
two negative radii yields a sum of negative zeros. Using a positive zero
seed used to pass. The additional [vectors](oracle/vectors.txt) expose
the lost sign and distinguish a zero speed and a positive radius.
The full set now has 2,626 rows. It passed native optimized, native
ASan and UBSan, Pilot and Wasm. These targets also passed 25 boundary
checks and three full manifest tests. All 24 paired Wasm inputs,
36 million decoder cases, 2,224,128 Unicode mappings, 20,000 batch
sequences, one million requests and 28,561 quaternions agreed with Rust.

### Negative controls and observable state

The [audit response](AUDIT-RESPONSE.md) describes the successful-return
controls and the seeded Rust replacement for low. Each of 290 individual
skips failed a test. The 290 altered successful returns produced 265
failing tests, including all 113 numbered operations. In 25 other cases
the adapter passed different data to subsequent K calls in two repeated
pairs. This detects a dependency without guaranteeing a different final
answer. The binding ignores inputs before the changed call, the marker
itself and any return payload when constructing the trace digest.

The 26 [sweep receipts](oracle/audit.json) now share compiler 3214567e.
A pin-only change invalidated all 26 inputs in a dry comparison.
After adding the profile checks, only that module needed another sweep.
The final 951 edits yielded 935 refusals and 16 documented equivalents,
with no timeouts. The 107 targeted edits and 20 audit edits all failed.
Each targeted receipt records a passing original and a failing row or
trap. The two clean builds reused these results.

The profile experiment compares the pair, stage, histogram and call
counters after an unwind. K previously returned failure on an invalid
patch count without first publishing a reading. The new order matches
the stock state. All seven cases agreed under each combination of
overflow checks and debug assertions. Custom wrapping builds of the
profile adapter must set pc_wrapping with -Coverflow-checks=no. The
workspace enables overflow checks in development and release.

The ordinary build passed 37 core, two dependent source, 143 selected
2D and 222 selected 3D tests, plus two profile and terminal probes.
All 600 state hashes per dimension matched. The observed build passed
157 selected tests per dimension, including three extra private probes
per tier. Its 13 public probes also passed against stock. The execution
groups overlap. The ledger still has 36 fully replayed test files.
The 29 others include reference-only judges, private tier fixtures,
incomplete generator runs, pure dependency tests and known failures.

The [eight timing pairs](oracle/bench.txt) all had the same checksum.
Over the last seven pairs, 500,000 scratch charges took a median 606,166 ns
in Rust and 985,459 ns in K. Peak child RSS was 2,015,232 bytes. The
K timing includes conversion at the call boundary. This small workload
cannot predict solver throughput on the shared host.

### Extended comparison after the audit

Both archives retained all 68,860 entries unchanged. The default gate
exited 0. Extended mode exited 101. The paired outcomes match the six
previous failures byte for byte in [the tier results](oracle/extended.json)
and [the kept scenes](oracle/drawn.json). The 2D default suite had 305
passes, one failure and 119 ignored. The 3D suite had 459 passes, two
failures and 165 ignored. Kept scenes had 24 passes and two failures in
2D, 25 passes and one failure in 3D. The earlier reserved flags, two
3D save comparisons, chain end and both warm-start speed failures remain
open in stock Rust.

Each dimension matched on 12 query cases, one layout, 22 supplemental
checks, two prescribed sweeps, a scene, a profile control and seven
release allocation tests. The allocation tests took 1.60 seconds for
stock and 17.96 seconds for the adapter in 2D. In 3D the times were
7.65 and 120.12 seconds. The adapter remains significantly slower.
The two builds agreed on every post-step hash, mutation verdict and
bypass exit. The committed [evidence](evidence.json) is from the
extended archive. All fourteen blocker examples reproduced the recorded
diagnostics with this compiler.

## Sweep fixture ownership pass

The full pre-change check on 3baaa35fce reproduced all six stock
failures, the same compiler counts and all 1,200 matching step hashes.
Its extended wrapper propagated exit 101 despite equality. The new
comparison retains the raw failures on both sides and checks the
expected failure names as well as full assertion text. On each of four
result groups a renamed failure, missing assertion, shared build failure
and different adapter assertion were all rejected.

The apparent need for private solver access to replay sweep_families.rs
was too broad. The existing Rust fixture can write its own geometry
and flights. The ordinary check now exercises five regular tests and
sixteen grid generators per tier plus the dimension-specific wrappers.
It requires a live K return for each batch. Both tick divisions produced
2,130 trajectories in 2D and 2,238 in 3D. Every byte matched stock,
1,932,588,178 bytes and 2,083,619,196 bytes respectively. These are
captured solver results, not a rerun of the separate C++ material judge.
Only the shared test file advances from untouched to replayed. The
capture helper remains a Rust fixture with no independent case.

## Sweep paths and attachment

The new compiler can pass a local array of three numeric rows for
editing. The [attachment reduction](tier_sweep_paths.lsrk) uses that
facility with a length precondition on the six support heights. K
chooses the earliest maximum, updates the anchor and scales the depth.
The tier supplies authored support and the separating axis. K also
decides which placement to request, expands the swept box in place,
tests it against the cached bound and filters changed pairs. The
private World query and proxy iterator, placement and Flight remain
in the two tier crates. This is still a partial source file.

[Generated path checks](oracle/flight.rs) inject the pinned expressions
for placement, expansion and attachment into a scratch test. Input 289
exposed a negative signaling NaN, 0xff9fbb98. The compiled max selected
NaN where Rust selected positive zero. Comparing the magnitude bits
before arithmetic fixes this for both infinities as well. The grant
probe for (0, 0, -0) originally returned negative zero. The strict
positive test now agrees with the positive zero in Rust. The comparisons
require exact bits except that two NaNs may have different payloads.
Nine new [regression mutations](oracle/audit-regressions.tsv) test
these branches and equality at the edge of a box.

The ordinary and extended stages both passed with the new path code.
Lean approved 1,113 of 1,759 checks on both targets. The 646 others
remain active. All 2,626 replay rows, 25 boundary checks, three full
manifest cases, 36 million decoder inputs, one million path inputs and
1,200 post-step hashes agreed. All 294 bypasses failed. Altered returns
failed 265 tests and changed later inputs in 29 cases. Of 951 mutation
trials, 934 were rejected and 17 were equivalent. All 136 targeted faults
failed. The original full run stopped on an incorrect relative path
to the Rust fixture. Resolving it from the generator fixed that failure.
The rerun preserved all 68,863 archive entries. The closure used the
vendor snapshot from aa4e82d684 before the concurrent dependency merge.
The raw six reference failures retained the earlier assertions. A
separate x86-64 Linux edge run passed. The median charge timings were
2,081,208 ns for Rust and 2,174,583 ns for K after warmup, with a peak
resident set of 2,015,232 bytes.

## Product and cross fixtures

The contact-product generator already had all the necessary private
access. The paired driver supplies the six manifest seed ranges and
checks each ignored libtest by its exact name. It compares the
product-law messages too, since a diagnostic can be printed without
failing the Rust test. The two sides produced no such messages for
either tier. All 94,430 inputs ran through both builds. A full trace
on 128 seeds took about 44 seconds against 1.4 seconds for test runs
alone under load. The additional trace comparison therefore records 64
evenly spread indices per large family plus every index of the two
smaller families. All 279 captures per tier agreed, covering 7,053,316
bytes in 2D and 8,210,836 in 3D. This raises contact_product.rs to
replayed. The tests remain Rust. K executes the path decisions, speed
requests and pair solves reached by these scenarios.

The merge of 31a620780c brought the game dependency inventory to 486 K
files. In the manifest only math/shader_fns.lsrk changed. Its new
min and max need GM_RIGHT_TIE, supplied for each target as in the
provider. Those shader routines are outside the runtime join. The
two runtime programs retained their byte hashes af2b97f1 and ce88a623.
The [refresh receipt](oracle/vendor-refresh.json) records the prior
input hashes. Every retained mutation had identical K, reachable test
programs, compiler pin and mutation scripts. For each targeted case the
old key was checked against the hashes of both original and changed
programs before updating the vendor digest. The ordinary gate passed
with the new manifest, 294 skip controls and 136 targeted refusals.

## Joint reads and final verification

Full reads must announce all old joints and then all new ones before
committing anything. Marked reads remove or insert a row **before**
calling the observer. A refusal from that observer leaves the already
published change visible. K now controls the full-read sequence and
mutates a sorted key slice for marked updates. It finds the last equal
key for removal and the first insertion position after that removal.
One public PcJointEdit record in boundary.lsrk carries both actions
and the new length. The caller lends space for all old keys and at
most one new key per change. The Rust API still permits arbitrary
JointRow payloads and fallible closures borrowing the caller's state.
World marks, compound-key page snapshots and host storage keep
boundary.rs partial.

The 200-history pilot compared 32,039 bytes. The full differential
matched all 16,197,492 bytes from 100,000 histories with ten requested
rows each. Duplicates, missing keys, index zero, u32::MAX, replacement
generations and observer refusals all occur. A separate callback
fixture checks the list at every refusal point, including the gap
between removal and insertion. Early failures stop the current history.
The observer compares the Rust streams before hashing and never treats
the number of proposed rows as a count of applied edits.

The first boundary sweep accepted seven mutations. Six exposed
missing tests for saved pair limits, mismatched buffers and stable
merges. New vectors rejected all six. The remaining change allows an
equal word to sort left where the preceding inequality excludes a tie.
A new two-job pass rejected 39 of 40. Across all 26 modules, 935 of
951 faults were rejected and 16 equivalent. All 142 targeted changes
were rejected. No timeouts were counted. The other 25 module receipts
survived the change in this step.

The final [extended comparison](evidence.json) passed. Lean approved
1,125 of 1,781 sites on both targets, leaving 656 runtime checks.
A detached K-only build passed with both Rust roots unset. The
dependency lock rejected an edited order module. Optimized native,
sanitizers, Pilot and WebAssembly agreed on all 2,626 vectors. Native
and Wasm also passed 25 private boundary and three manifest checks.
The macOS run retained all 36 million decoder outcomes, 2,224,128 case
mappings, one million requests, one million path comparisons, 20,000
batch sequences and 28,561 quaternion inputs. The x86-64 Linux test
covered only the edge program in [this receipt](oracle/linux-edges.json).

The integrated build passed 37 core, two dependent sources, 143 selected
2D and 222 selected 3D tests and both profile and terminal checks. The
instrumented build passed 157 per tier and 15 extra paired public probes.
All 296 skipped calls failed. Of 296 altered successful returns, 267
failed tests directly. The other 29 changed later K inputs. For both
joint exports the altered result failed the public test. All 1,200
step hashes and the two sweep banks matched the earlier run.

Six stock assertions remain open. Default 2D recorded 305 passes, one
failure and 119 ignored. Default 3D recorded 459 passes, two failures
and 165 ignored. The kept scenes had 24 passes and two failures in 2D
and 25 passes and one failure in 3D. Raw Cargo exits were 101 on both
sides in all four groups. The assertions and test outcomes agree with
the pre-change reference. The [ledger](coverage.csv) now has eight
complete and fourteen partial sources, 38 replayed tests and 27 test
files without full replay.

The eight [timing pairs](oracle/bench.txt) had identical checksums.
Excluding warm-up, 500,000 charges took a median 725,000 ns in Rust and
1,040,625 ns in K, with peak RSS of 1,998,848 bytes. All seven release
allocation checks passed per dimension. In 2D they took 2.43 seconds
on stock and 24.11 seconds through K. The 3D times were 11.04 and
150.63 seconds. This shared host was heavily loaded. The adapter still
has substantial per-call and copying costs.
