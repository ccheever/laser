# Events port study

Primary microbenchmark selected before measuring is development topic
reservation. Alternate optimized Rust and K calls over identical UTF-8
topics, including early and late mismatches. Compare every checksum,
print elapsed nanoseconds for each batch, and count live input bytes and
per-call heap allocation. This is a boundary baseline only.

The prefix replay captures the actual Rust calls with a shadowing test
module. The original implementation supplies every answer. A single
byte mutation in the final slash fails parity. Cargo on this host places
transitive artifacts in per-crate directories. Reading the JSON artifact
paths fixes rustc E0463 when linking the test program.

[Raw baseline](oracle/baseline.csv) covers 600,000 calls per sample,
58 bytes of string literals and zero dynamic bytes per call in both
bodies by inspection. The samples include the generated ABI binding. These are shared-host samples. No claim
of parity or isolated algorithm cost follows.

The second replay harvests input_tags through the crate's Data API.
The logical slot harness compiles the original private contacts module
against the public Pointer type and a matching primary tuple with its
derived Data implementation. It compares all bytes before and after each
transition, visibility and lookup. K validates ordered unique live slots,
retains the original anchor and owner on moves, and compacts on release.
The shared data text source already in base/join provides UTF-8 and copy.
The general Data protocol is specialized locally to the event layouts.

The admission harness wraps the original private method in a disposable
copy. It only records the incoming and outgoing vectors and the size of
the decoded argument prefix. In the first trace, 967 admissions matched
natively and in Wasm, including fault injections. Initial replay covered
586 distinct small frames. Sharing the nine larger literal pairs between
test functions made it practical to run all 967 observations in order,
including repeated idle ticks and the 8,192-message case, on all three
arms. The native test uses separate large fixed buffers. Both target
ABIs use host-supplied scratch. The work bound tests
remain in the Rust suite. Admission indexes immutable packet offsets in
borrowed scratch. K owns grouping, ordering, suppression, retention and
publication length. Rust still holds decoded objects across the ABI.

## State and validation

The input adapter uses one K transaction for every tick. Scratch rows
hold class, player, payload offset, auxiliary offset and flags. Previous
and current held bits distinguish a released key from a tap during
pause. Immutable bytes supply strings, coordinates and messages. The
retained queue is copied once. Each message and sample is compared in
order. An unpublishable candidate returns a zero length. Cancellation
of a candidate only requires dropping the borrowed scratch. Committed
payload handles use batch generations. A generation exhausted at the
u32 maximum retires the store.

The save operation recognizes legacy version 3 and the current optional
move/anchor tail. The hash operation frames body bytes for the surrounding
hasher. Validating press names uses a 256-entry scratch table per player,
with exact byte comparisons. K performs the tick decision and all input
fault branches in its scope. History and queue still inject their own
faults. The work counters describe semantic rows and comparisons. They
exclude transporting the frame and repeating Data encoding across the ABI.
Full frames scale with retained bytes, including ticks without due events.
The sorted insertion representation can move many rows for reverse-order
keys. No integrated speed claim follows from the prefix timing.

A first integration with the save path exceeded the content test's
allocation bound. The original failure was "header mutation 56 allocated
129 times, past the fixed bound of 128". Inline scratch for small sections
and short circuiting delivery checks avoid that extra work on normal loads.

## Tags and private inputs

The input_tags case directly calls the Data implementation generated for
InputKind. Merely running the suite with a K admission adapter leaves
those calls on the Rust side. In the integration copy the derive now asks
K for each tag by variant name, and selects a constructor using a K guard.
This leaves the Rust type and its field codecs intact. The saved variant
ids still come from the static schema. The isolated vectors retain the
original derive and record both names and bytes.

The extra oracle unit test reaches private save, hash and validation
operations in the scratch crate. Its inputs include old version 3,
moves out of order, omission of the moves digest, missing and duplicate
anchors, a stale tick, repeated names and 255 through 257 distinct names.
The digest path compares actual SipHash output using the unchanged
game/data implementation in the lead's base. The adapter still asks the
Rust Hasher to append bytes into the outer simulation hash.

## Integrated workload protocol

Second workload selected before measurement is 4,096 ticks in an empty
game. Submit one action every tick, alternating Pressed and Released,
query the matching edge and held state, and consume the press. Compare
simulation hashes, alternating binary order for ten pairs. Use the
median paired time difference and the full range. Include two Rust
runs per pair as a check on timing noise. Count allocator calls and
cumulative requested bytes during the same timed interval, excluding
setup, final hashing and teardown. Each binary has the same instrumented
allocator. This includes the cost of the allocator counters, and excludes
stack space and any memory retained by the process allocator.

## Dependencies and limitations

The independent build uses unchanged codec.lsrk and shape.lsrk from
game/data and the matching GDReader declaration from delivery. Base
already includes text and digest. Events supplies the specialized
field readers and writers, ordered row operations, bounded distinct-name
tables, stable merge and generation checks. There are no new shared types.
The original native record import subset could not carry GcInputEvent or
the nested input state. Update 3 extends record calls across modules.
The core plan still calls for a joined group manifest on both targets. The production join and the isolated build use the same
source order for the common declarations.

The first delivery integration needed the repository's pinned Bun.
A later inspection found that the primary anchor list could retain an
explicit trailing zero slot count on rewrite. The original slot reader
and writer reduced that 21-byte vector to 17 bytes. The fixed K reader
consumes the count and leaves the canonical end before it. The empty
slot mutation reverses this change.

The standalone development build links both policy choices to exercise
them together. The release Rust API removes development-only exports.
The core production manifest omits the development construction functions.
Wasm execution covers admission vectors. The Rust suite runs natively.
Application Data supplies its own declaration and visits the fields.
K checks the shape and payload structure before the game materializes
a Rust object. The adapter supplies the live mutable Vec loans and
concrete Rust diagnostic conversion. No replacement of shipping Rust
is proposed.

## Observations

In the [prefix run](oracle/baseline.csv) the median Rust batch took
6.378 ms and the median K batch 3.813 ms. The median paired difference
(K minus Rust) was −2.598 ms with a range of −7.634 to 7.261 ms.
A previous run measured 0.966 ms and 1.064 ms on this host. The
direction and magnitude vary too much to infer a speed advantage.

All ten [simulation pairs](oracle/simulation.csv) reached the same final
hash and passed the tick assertions. The median elapsed times were
1.373 ms in Rust and 30.851 ms through the K adapter. The median paired
difference was 28.429 ms, ranging from 14.653 to 39.012 ms. The median
absolute difference between the two Rust runs was 1.661 ms. The adapter
path was slower in every pair. These runs used release builds with
overflow checks. They measured the combined algorithm and transport.

| 4,096 ticks | Allocations including reallocations | Requested bytes |
|---|---:|---:|
| Original Rust | 16,390 | 599,040 |
| Rust with K adapter | 110,595 | 7,639,299 |

The allocator saw the same totals across pairs. These totals count all
requests, including temporary frames. The K library borrows backing
storage. Its caller creates new buffers for admission and for the
Rust-facing player queries. The measurements do not separate that
conversion cost from execution in K. An integrated K simulation could
retain its own packet pages and lend offsets directly. That design
would require a new measurement.

## Verification

On 378c10b8 and 2f0700f0 the standalone dual-policy library verified
854 of 1,397 Lean sites on both targets. Residual checks total 543
on each. The earlier full replay used an archive rebuilt with
RUST_TREE unset. A separate 378c10b8 production build joined base/join,
base/data.join and events/join in that order. Both targets verified
818 of 1,350 sites with 532 remaining. The shared codec is a prefix
of the vendored standalone one. Its omitted exports are unused here.

The full core build at 57ddbe47c stopped at tree/batch.lsrk:114
with LSR0105, expected u64 and found GcPoseCount. The lead records
the mismatch in LEAD-NOTES.md. No Tree edits were made here.
The merge of 9a723f226 supplied the Tree fix. The new combined check
on 2f0700f0 joined 140 sources, including Events in production mode.
Both targets verified and built with 4,870 approved checks out of
8,962, leaving 4,092 residual checks each. The native archive, generated
bindings and Wasm bytes in the benchmark build match the Update 3
standalone build exactly.

The [receipt](evidence.json) separates 1,052 main tests from 63 private
state comparisons. All three builds agreed. In addition to these tests,
the complete admission trace passed the generated native interface and
the freestanding Wasm instance. The 24 main mutations each compile a
single edited program. Fourteen private mutations compile as independent
function copies in one negative run. Each must fail its own test. The
mutation set is finite and cannot establish exhaustive fault coverage.

All four assigned Rust test files ran unchanged in the adapter tree.
They contain 37 tests including the native delivery test that is ignored
by default. The release run includes all three delivery tests. The
input module has three additional inline tests. Since the delivery,
contact and dependent runs overlap normal configurations, their counts
are reported separately.

## Compiler update 378c10b8

The events join passed the new unresolved-call check. A declaration
scan found no duplicate names, eq_at calls, floating-point arithmetic,
signed 64-bit slices or arenas in this implementation. The largest
events local in the portable build is a table of 256 u32 indices.
The large test arrays are confined to the native parity harness.
The standalone Wasm replay lends its large buffers from JavaScript.

The contact mutation probe selects the transitive closure of the K
entry points used by the committed contact vectors in a fresh core
copy. It also checks every available capacity through an exact fit,
the inactive slot configuration and malformed inputs. All 40 faults
in the default sample were refused. The full harness regenerates
the selected Rust vectors and checks their contents before replay.

## Command fields on the updated compiler

An application may supply any Data implementation, including its own
field order. The scratch Writer now has an optional scalar sink. Only
development::event selects it. The application visits the fields and
passes their kind and raw bits. K writes their canonical widths and
NaN patterns, computes the envelope size, and copies the topic and
payload. The surrounding Rust type still supplies NAME and reconstructs
its own typed value. The K reader returns matching message indices,
including repeats, in arrival order. The Rust caller requests a typed
read only on advancing the iterator. This separates the open game
declaration from the closed field operations. No host address enters K.


## Mutable projections

The state machine uses owner-relative indices. A checkpoint keeps the
pending rows and starts with empty tick state. The unsaved-press fault
selects a separate backing vector. K chooses the press index for reads
and writes, visits queued rows in order and returns an empty prefix on
the queue-forget fault. Held move insertion, replacement and removal
produce new packed frames. The original frame is immutable during a
failed edit, including the one-byte-short case. K identifies the
argument rows before the adapter lends their bytes to the caller.

Sim::held_moves returns a mutable Vec directly. Pending::arguments
yields mutable byte Vecs. A caller may take their allocations or grow
them after returning from K. An index suffices for selecting a row or
making an explicit edit. Preserving that lifetime for an unchanged
Rust caller still relies on the original growable containers. These
two signatures and bodies span 11 lines (0.91% of input.rs). The
[view](repro/held_moves.lsrk) and [growth](repro/held_grow.lsrk)
probes reproduce LSR1002 and LSR0107. Neither belongs in a library join.

## Seeded audit

The default kmutate seed generated 40 changes in each file behind a
complete source row. The [run tables](oracle/mutations) include the
line, edit, source text, time and result of each attempt. A fresh copy
joins the core prelude, library, Rust vectors and boundary tests, then
retains the declarations reachable from the selected tests. The full
replay regenerates the vectors and checks their content and order.
The mutation command runs from the copied core directory.

| Module | Refused | Equivalent | Timed out |
|---|---:|---:|---:|
| contacts | 40 | 0 | 0 |
| wire | 40 | 0 | 0 |
| state | 40 | 0 | 0 |
| development | 40 | 0 | 0 |
| commands | 39 | 1 | 0 |

The first Update 3 invocation reported "the command does not pass on
the unchanged copy" for contacts. The driver requested contacts_limits
instead of contact_limits. Correcting the path restored the unchanged
control. All five samples were relaunched in the same scratch directory.

The first state sample accepted three changes. A player header can be
compared without reading a name. The new test gives two headers different
payloads and the same player. A primary lift can lack a stored anchor in
a legacy save. The other test releases such a primary and repeats the
lift. Both tests run under the normal replay too. The repeat sample
caught all three changes. In commands, gc_events_blob always sets a
reader error on failure. gc_events_result then returns zero length before
consulting the changed argument. The [survivor](mutation-survivors.tsv)
is equivalent on every path. This sampling does not cover every edit
or the remaining partial source file.

## Audit response on 9d7587d8 and 335a4d45

An independent audit (see [the response](AUDIT-RESPONSE.md)) found no
wrong answer in 12.8 million comparisons, but four contact faults that
no stage refused and two adapter bodies whose K call no Rust test
needed. The fix was to stop sampling. kmutate now seeds every fault
it can in all 13 files and the check holds the complete tables. Each
survivor became a Rust-backed vector or one ledger line.

Most survivors were not contact faults. They sat in code reached only
by K's own limit tests: pending checkpoint reads, held-move hashing,
holding and cancellation snapshots, fold stream order and the store.
Three Rust generators closed them. Each records Rust's answer for
inputs it builds, and the check regenerates and compares the committed
tables. The InputKind corpus edits each byte of eleven encodings in
both slot modes. The pending corpus does the same for five
checkpoints and adds whole limit cases. The seeded admission run now
includes held moves the host keeps and scripted fold ticks whose
streams arrive in reverse key order. After each admission it records
Rust's holding, contact cancellations and held-move digest. Before
this, `input.moves` was empty in every generated admission, so the
consumption of held moves by a pushed pointer had no generated case.

The generator found one wrong answer. Under ArrivalOrderedPresses a
re-pressed buffered name was searched for in rows the fault leaves
unsorted, so K kept a second press. `state.lsrk` now scans, as Rust's
`retain` does. The scripted vector failed before the change.

What stays open: K's admission `visits` is its own work count and
differs from Rust's `fold_visits` in 2,686 of 2,787 admissions when
compared directly. Rust's tests only bound it, and the check pins the
terms K mirrors from Rust by difference tests. `slot_anchor` remains
linear per query. Lengths of 2^32 bytes or more reach the generated
ABI wrapper's `OverflowTrap`, which the adapter unwraps.

Friction while writing the vectors: `out` is a keyword, a function
cannot return a slice view (LSR1002), a slice view cannot be rebound
(LSR1013), and a `for` nested in a `while` in a large table driver
fails the Lean cutpoint check unless the inner loop moves to its own
function. kmutate copies the root per fault, so live edits during a
run corrupt the result; the sweep ran on a frozen copy.

### Rerun on 335a4d45 (Update 6)

[observed] The whole `./check.sh` passed from a `git archive` of the
crate in 45 min 37 s on 335a4d45, after merging `port/exact3` at
549c1a092 (receipt: [evidence.json](evidence.json)). The library
verified 881 of 1,439 Lean sites on native64 and wasm32 (558 residual
each), up from 854 of 1,397 on 2f0700f0 with more code. The three-arm
replay passed 3,128 of 3,128 tests. Native and wasm each matched all
2,823 generated admissions and 1,800 snapshots, and wasm matched 119
topic, capsule, anchor, trim and contact vectors. The 24 focused and
14 private mutations were refused, and 44 of 44 adapter early returns
failed a Rust test. Each of the 13 files' 40-fault samples refused 39
or 40; the four survivors are in the ledger. The full kmutate tables
all finished after the binary became 335a4d45 (20:45 CET); per
Update 6 they are kept and not swept again.

[observed] Timing on the same host with the protocol above
([prefix](oracle/baseline-335a4d45.csv),
[simulation](oracle/simulation-335a4d45.csv)). Prefix: median Rust
1.257 ms, K 1.721 ms; K was slower in all ten pairs (paired difference
0.324 to 0.660 ms). The earlier run on 2f0700f0 was inconclusive.
Simulation: median Rust 1.295 ms, adapter 10.590 ms, paired difference
8.008 to 11.304 ms, Rust-to-Rust control 0.217 ms; hashes and the
allocation totals (16,390 / 110,595 calls, 599,040 / 7,639,299 bytes)
are unchanged from the earlier run. [inferred] The drop from 30.851 ms
is host load or compiled code, not less work. Both workloads lose to
Rust; Rust stays in place.

[inferred] Update 6 adds records shared across K files, edited
argument slices and borrowed arenas. These are what `contacts.rs` and
`input.rs` lack to keep the anchor lists and pending rows in K between
calls instead of re-encoding them from Rust Vecs; that is the next
step to raise those rows and to cut the adapter's 7.6 MB of transport.

## Contact anchors as K rows (Update 6)

[observed] `contacts.rs` keeps two lists between calls: primary anchors
(`ContactAnchor(Player, u32, [i32; 2])`) and, under two logical
contacts, held contacts ordered by (player, view, slot). Before this
step Rust held them as its own structs, encoded them with the Data
derive for each K call and decoded K's canonical bytes back. Now each
row is a K record: `GcEventsAnchorRow` (4 fields) and
`GcEventsHeldRow` (18 fixed-width fields, the pointer flattened with
`phase`, `ray` and `owned` as tags). The adapter keeps a `Vec` of each
inside `Anchors` and lends them as `Slice[Row]` or `edit Slice[Row]`.
K does every operation the original file does:

| Original Rust | K now |
|---|---|
| `Anchors::read` (Data decode of both Vecs, order and phase check) | `gc_events_rows_read` fills the lent rows and returns status, offset and counts |
| `Anchors::write`, `is_empty`; the frame and hash encodings; validation's primary list | `gc_events_rows_write` modes 0, 1 and 2 |
| `slot_anchor` (binary search) | `gc_events_rows_find` (binary search; was a linear scan of re-encoded bytes) |
| `admit` (search, insert, move, remove) | `gc_events_rows_admit` edits the rows in place in one spare row |
| the primary-anchor lookup in `Sim::pointer_anchor` | `gc_events_rows_primary` |
| derived `Debug` of `ContactAnchor`, `HeldContact` and `Anchors` | `gc_events_rows_text` writes the same text, compact and `{:#?}` |

Rust still allocates the Vecs (one spare row before an admit and the
truncation to K's count after it, and room for K's second read after
its capacity refusal), wraps each row in a transparent newtype whose
constructor keeps the original call syntax, converts a typed `Pointer`
into a sample row, maps K's status to a `DecodeError`, and keeps the
public `ContactSlot` enum and the rows' memberwise `Clone`,
`PartialEq` and `Default`.

[observed] Evidence: the generated differential compares K's rows with
the pinned Rust for 1,000,000 seeded admissions and damaged saves. On
every fourth case it compares the Debug text of every row and of the
whole struct, both list forms, and every primary and slot lookup. The
`anchors_debug` topic test checks the exact derived text through the
adapter. The adapter run counts allocations against the bounds other
groups' tests set. One content test bounds a load at 128 allocations.
The first version read into rows allocated before the call and went
one over. Reading first into empty slices, and allocating only on K's
capacity refusal, matches the original. Empty lists now allocate
nothing.

Friction. A unit function is not accepted; every helper returns `bool`
and is called as `let _=f(...)`. There is no `elif`. A record slice
has neither `take` nor `take_mut`, and an editable row slice cannot be
passed where `Slice[Row]` is expected (SlabView), so helpers take
explicit counts and `admit` repeats its search inline. There is no
empty record slice in K (no zero-length FixedArray, and no `as_slice`
on an arena), so the text export takes counts too, which lets K tests
cover empty lists. A test with a large literal and two `for` loops failed
the Lean cutpoint check until the loops moved to a helper. Matching
Rust's `{:#?}` needed a small pretty-printer state (position, depth,
pretty). Nested writes are indented by Rust's own PadAdapter, so K
writes each value at depth 0.

[observed] The first exhaustive kmutate run of the new `contacts.lsrk`
(738 faults, compiler 3214567e) left 85 survivors. Most were
equivalent (ignored `bool` returns of text helpers, `braced` on a
field that is not first, a midpoint of `/3`, a digit buffer longer
than any printed value). Others were gaps that the new vectors close:
- the Down and Up phase text;
- each field read back from a written row, with zero ray fields for a
  row without a ray;
- the search across one player's views;
- the whole result of every admit;
- three Rust anchor vectors in which a key read one byte off reorders
  one player's contacts;
- the Rust save and admission vectors that reach `gc_events_empty` and
  `gc_events_transition` from `pending.lsrk` and `state.lsrk`, added to
  the contacts suite.

The bypass check found that no Rust suite reached
`gc_events_rows_primary`. Only `game/session` calls
`Sim::contact_anchor`. `oracle/queries.rs` now asks it at six ticks of
two held pointers, on unmodified Rust and through the adapter.

[observed] The adapter's allocations are bounded by the other groups'
tests. A content test bounds a load at 128 allocations. The first
version read into rows allocated before the call and went one over.
Reading first into empty slices, and allocating only on K's capacity
refusal, matches the original's zero allocations for empty lists.

## The published pending directory (compiler 3214567e)

[observed] The lead published `shared/pending.lsrk`: `GcPendingRow`
(tick, player, tag, view, contact, payload handle) in an
`Arena[GcPendingRow]`, with push, edit, remove, copy, at and argument
operations. Its push rule agrees with `Input::push` by reading. A
pointer supersedes only pointers, and a contact only the same slot, at
the same tick, player and view. The rank counts arguments at or before
the tick, and insertion comes after equal ticks. It has no switch for
the debug fault `AdmissionKeepsHeldMove`.

It frees no line of `src/input.rs` yet:
- An export taking `Arena[GcPendingRow]` checks, but its Rust binding is
  "C only. No Rust ABI" ([repro](repro/arena_export.lsrk)). The Rust
  adapter keeps the queue between ticks, so it can only lend a row slice
  that an export copies into a per-call arena and back.
- The frozen tests and other groups' code borrow the typed values from
  the Vecs a directory would replace: `&mut Vec<InputEvent>` from
  `held_moves`, `&mut Vec<u8>` from `Pending::arguments`, and
  `&InputEvent` from `queued`, at the call sites listed in NOTES.md. A
  directory kept beside those Vecs would mirror them, not own them.

[inferred] The row moves when those callers take `gc_pending_at`,
`gc_pending_argument` and `gc_pending_copy` in their groups' adapters
and the functions accept slices or a Rust-bindable arena. The public
`held_moves` stays a Rust Vec while the tests that take and reassign it
are frozen.

### Rerun on 3214567e (Update 7)

[observed] The whole `./check.sh` passed from a `git archive` of
98732bc8b6 in 87 min 42 s ([evidence.json](evidence.json)). The
library verified 1,079 of 1,666 Lean sites on native64 and on wasm32
(587 residual on each). Update 7's carried capacities and the new row
code both add sites. Results:
- the three-arm replay passed 3,136 of 3,136;
- native and wasm matched 2,823 admissions and 1,800 snapshots, and
  wasm 122 vectors;
- all 48 adapter early returns failed a Rust test;
- the full kmutate tables hold 3,790 faults: 3,623 refused, 17 timed
  out and 150 survivors on 138 ledger keys.

`contacts.lsrk` was swept on 3214567e. `loans.lsrk` was swept on
335a4d45 after its last edit. The other eleven files keep their
335a4d45 tables, unchanged since then.

[observed] Timing with the same protocol
([prefix](oracle/baseline-3214567e.csv),
[simulation](oracle/simulation-3214567e.csv)):
- **Prefix:** median Rust 1.248 ms, K 1.533 ms. K was slower in all
  ten pairs, by 0.177 to 2.628 ms.
- **Simulation:** median Rust 1.283 ms, adapter 11.136 ms, Rust
  control 1.243 ms. The paired difference was 5.633 to 12.058 ms.

The call and byte counts (16,390 / 110,595 calls, 599,040 / 7,639,299
bytes) and the hash are unchanged. [inferred] So the workload does
not reach the anchor rows. Rust stays in place.
