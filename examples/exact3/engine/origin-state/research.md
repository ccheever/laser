# Origin state observations

## Verdict and scope

K owns the collection and launch state transitions. The six sources
account for 3,687 Rust lines. The 778-line Rust fixture file is replayed.
All seven rows have integrated evidence. The driver records the compiler
and Exact3 pins, host and per-command outcomes in [evidence](evidence.json).
The shipped Rust tree is unchanged. The fresh archive run used commit
`8bbd384d38`, compiler `3214567e` and the Exact3 pin supplied through
`EXACT3_PIN` for the tree without Git metadata. This run was on x86-64
Linux. The macOS paths were not exercised here.

## Published launch records

The [v1 interface](EXPORTS.md) supplies the launch facts requested by
`semantics/difftest` for launch.rs, script.rs and oracle.rs. These three
consumer files total 1,097 Rust lines. They remain the consumer's rows.
The consumer can now pass its resolved dates and Intl zones into K for
validation and record construction. It owns the lifetime of the launch
and its text. This publication leaves the consumer checkout unchanged.
A zero epoch, offset or seed can be a present fact. The two presence
flags and raw f64 bits preserve the distinction. The caller can append
multiple launches by advancing a byte cursor after each accepted place.
The cursor and capacity tests check that a failed write preserves the
previous row and the complete published prefix.

The shared file includes the same seed bound and validators as time.lsrk.
The launch check compares the function bodies before compiling them in
an isolated directory. This keeps the file independently vendorable.
The [Rust driver](oracle/launch.rs) records 76 snapshots through
`launching_with`, `current_launch` and `Place::field`. Five K consumer
tests also cover a launch arena, exact fit, a short buffer, default
facts, absent and invalid components, and all 256 byte values in each
of the three text fields. [The launch evidence](launch-evidence.json)
is separate from the original owner counts.

The first 40 seeded launch mutations included one survivor. Forcing
the upper-half seed calculation for every input can round a tiny
fraction to an integer when subtracting 2^31. Two Rust snapshots with
the smallest positive f64 now exercise that case. The complete repeated
sample rejected all 40 edits. The mutation command intentionally skips
the source comparison so a change must face the consumer tests.

```sh
kmutate shared/launch.lsrk --root . --jobs 4 --timeout 90 --run 'python3 oracle/launch.py mutant' --out "$CARGO_TARGET_DIR/launch.tsv"
```

## Evidence design

The oracle runs the 25 tests first against stock source. Three stock
binaries emit wall, time and state vectors. The wall inputs include the
seeded invalid values, exact offset endpoints, negative zero and 64
generated payloads starting from seed 71239. The locale harness reads
all 16 original fixture rows and exercises category precedence. It also
checks environment call order, a refused extension and restoration across
a nested launch and a second thread.

The public traces cover 158 events in 12 scripts. Each step records 31
observations including all 18 counters, answer outcome, write and work
order, draw count, publication debt, cancellation, rollback, replay,
fences, superseding reads and retry. This interface has no separate
caller credit balance. The observations summarize values with lengths
and rolling hashes. Two payloads can collide. The harness also checks
each of the 48 static diagnostic literals against the pinned source.
The integrated adapter runs the public state and time generators a
second time against K for byte comparison with the stock vectors.

Private calls need another recording pass. In a scratch copy the harness
renames the original apply and stamp_rows methods and puts recording
around the unchanged bodies. It runs the same 25 tests serially and
checks the four stamp observations and 2,798 fold calls. The committed
[fold vectors](oracle/folds.bin) contain little-endian u32 byte lengths
followed by batches of u16 operands and literal UTF-8 bytes. A batch
starts with a text dictionary and a group count. Each group carries
the initial run, cutoff and visible length, step lists, six per-call
work counts, shown and retained lengths, and exact final row order.
The replay keeps intermediate runs in K. Private K probes check
reference reuse, live entropy requests, release of nested launch frames,
refusal codes, queue saturation, numeric key limits, stamp exhaustion
and a mixed named and unnamed refusal. Rust layout assertions still
measure the original fixture types. They give no evidence of K footprint.

Integration uses pristine test bodies and declarations from the pin.
The adapter generator builds a private checkout with a replacement
lib.rs, time.rs, test-only fold fixtures, and generated K bindings.
The original answer, page and capture modules have no imports in that
library. The real dependent exact-engine-origin-development uses the
replacement through its dependency graph. Its full compiled suite has
five cases. Eleven additional engine/origin suites exercise the owner.
The device_graph suite of that extra package inspects workspace
manifests and is outside this behavioral run. Both normally ignored
model tests are invoked separately, including the 200-session test
and a replay with seed 7.

The adapter checks a compiled Notebook declaration against the plan
selector and drives consecutive stamped writes through a retained and
a staged point. A second link instruments the generated native K
function entries. The driver records the first visit per process and
requires every named os_ function in the joined owner and time source
to be reached through the Rust executables. It excludes vendor symbols
and does not infer path coverage from a function visit.

A second guard wraps each adapter entry in the private integration copy.
It samples a thread-local counter before and after each normal return.
Only completed calls through the generated ABI increment the counter.
Initialization, sealing and checking the collection threshold are excluded.
The dynamic pass requires a witness for every entry and tests an immediate
return of the same answer with no intervening ABI call. Separate negative
controls replace Place::validate and WallTime::field with their stock Rust
bodies. Two further checks perturb the completed K return value on a
single thread. Valid input must now fail validation, and a known field
must now be absent. The negative build also discards a field call before
returning each stock answer. This detects both a different binding and
the correct binding called only for its side effect. Other entries still
need source review to establish how they use each result.

The grammar harness uses independent seeds derived from the trial number.
It compares full results, including the diagnostic, NUL-separated cuts,
environment precedence, field selection and place or wall refusals.
Returned numbers compare by bits with all NaNs mapped to one class.
The typed Rust inputs are valid UTF-8. Direct K probes cover malformed
bytes. The scalar table is regenerated for all 1,112,064 Unicode scalars
in the reference build. The K-only build uses the committed copy.

The second audit stopped during integration. The new state driver
reconstructs its described cases, including head transitions on served
windows with legal open heads. The two session tests capture and commit
at the maximum sequence after 150 full-window refreshes or 60 nested
refreshes. A second posted edit cannot commit at zero. The 82 outputs
are compared directly with stock Rust in both collection modes.

Direct application also exposed a difference for a Boolean key in a
previous review. The K-backed driver reported `left: (1, 0, 0)` against
`right: (2, 0, 0)` in the entering, changed and leaving counters. Only
admissible key parts can now enter or query the old-row table. The
state driver also exercises unit and option keys. A K test mixes an
unkeyed row with a valid one and checks the subsequent empty window.

Node exercises the portable command, collection and string exports directly, including an exact
fill and the next allocation past capacity.

Mutation names, target tests, search strings and replacements are in
[mutations.tsv](oracle/mutations.tsv). Each refusal requires an actual
failed assertion with the same returned value in all three engines.
The first trial printed `1/1 passed` for journal, repair and position.
The journal and position substitutions hit earlier occurrences. Repair
used a trace where the prior base was empty. These seeds now change the
stage destination, charge a second-window diff and discard an indexed
hit respectively. The private checks cover the numbered refusal codes.
The finite suite cannot guarantee coverage of every interaction,
including all possible callback schedules, message combinations or
memory failures.

## Independent fault campaign

The [per-file totals](mutation-results.tsv) use the default kmutate
seed and up to 40 edits per production file. Every unchanged copy passed.
After integrating the Plan selector I reran bridge and sampled the new
plan file. The totals use the later bridge sample. The earlier sample
had four survivors at the references count, secondary key, source check
and marker index. The bridge contract now checks each one.

Under compiler `91ed8193`, out of 580 seeded edits, 533 returned nonzero on the first run. Two
reached the 90-second timeout. The fold search with size one has a
zero half and cannot shrink under the changed guard. A changed Unicode
range search repeats when the equal lower and upper bounds take the
branch that sets the upper bound to the midpoint. A nonzero command exit
may include a compiler rejection or trap. The separate 46 hand-written
substitutions require a wrong returned answer.

The nine original [equivalent changes](mutation-survivors.tsv) include changes to
expressions after an unconditional bounds trap. The
[replay table](oracle/rechecks.tsv) reports the other 36 original survivors. The
report does not identify a column. Reapplying every matching token on
the specified line gave 45 placements. All 45 were rejected after the
new tests, including the two additional list and option tag changes. A trap is an observable regression when
the unmodified test returns normally. The portable probes also check
that an excessive allocation leaves the caller's region unchanged.

With compiler `3214567e` I also ran kmutate on window after the key
fix, and on answers and collector after the boundary additions. Those
three supplemental rows in mutation-results.tsv are separate from the
original 580. Each copy ran the state join through km.native, including
the committed state, boundary and fold replays. The collector run also
injected allocation failures. This isolated the native K cases from
integration. All 40 answers and all 40 collector edits failed. The
window sample rejected 33 of 40. Replaying the other seven against
the parts and held_steps tests produced seven wrong results, listed
at the end of oracle/rechecks.tsv. The tests cover the missing handle
versus numeric zero, compound bucket selection, projected key type,
descending order, Set versus Remove, and the extra cutoff copy at
exactly a full window.

A second native test library injects one failed arena push per run
throughout the bridge, reclamation, forwarding and depth cases.
The four cases cover 17,821 push positions. The
injection changes only the disposable arena runtime's push return.
Each run must report a K trap. This exercises the handling of allocation
failure independently of actual machine memory pressure. A failed
allocation that lets a partially populated table escape is a defect.

## Representation and ownership

The K header and OsPlace live in types.lsrk. The owner has a single
growable word arena. Vector and record references survive backing store
relocation. When the backing store cannot grow, the unpublished operation
traps. An ordinary refusal is a result, and the same session can continue.
Heap offsets, lengths and diagnostic counts fit u32. Operation counters,
sequences, read ids and floating payloads use two words. Counts therefore
have a narrower range than usize on a 64-bit Rust build. K compacts the live graph at typed boundaries. One forwarding
map preserves sharing between runs, steps, pending work, page buckets and
deferred writes. The binding remaps live record handles and drops all
other mirrors. The pinned initialization prefix includes the replay
input and registered sites. Capacities and temporary collector storage
depend on the peak working set. The per-thread launch stack rewinds each frame, including on
guarded unwinding. The Wasm caller supplies and releases a fixed region.

The bridge receives field kinds, declaration and byte projections and
invokes no Rust algorithm. The typed host performs evaluator, entropy,
environment and TLS operations. Opaque Any payloads, borrowing, VM
representation and static string lifetimes stay at that boundary.
K emits every byte of the quoted seed diagnostic. The host can inspect private fixture
shapes only in tests. Session handles are trusted internal plumbing.
The native and Wasm command surfaces should be kept behind validated
callers. Process failure, deliberate malformed internal handles and
actual system allocation exhaustion were not injected. K compares nested values iteratively with growable storage.
The typed Rust conversions still use the host stack. The deepest exercised
lists and options are 1,500 levels deep.

## Dependencies and local helpers

Plan, num and core-eval sources in vendor match revision
`513a16a27`. The current core-eval factors out the same length
comparison as ce_value_len.

- Snapshot 007 supplies base_validate, base_scalar and base_compare. Vendored num
  records and decimal supply num_read_decimal for the launch seed.
  Decimal grammar and bit rounding come from that implementation.
- The coordinator merge supplied engine/core-eval. The join selects
  ce_equal and its required functions unchanged for primitive number
  and bool comparison. Heap text and aggregate equality use the
  arena's key comparator and iterative traversal. Identity is offset
  equality. Core-eval takes serialized byte slices, while origin rows
  retain child handles and the set cache must preserve identity.
- The Plan port now supplies the original re-export. The join selects
  plan_collection_notebook_write_stamps, its order reader, records and
  dependencies verbatim. The adapter passes the admitted declaration,
  per-field names and primitive kinds, site operations and resource
  sources. [plan.lsrk](plan.lsrk) projects those columns into the shared
  Plan tables. It preserves the field ids and source order. The shared
  selector owns the checks. Commands 45 and 50 retain the secondary key
  and positional-index metadata required by the collection.
- Local heap vectors support growing storage, rotations, row sharing
  and truncation. The window index uses open addressing, tombstones,
  compound arena handles and normalized numeric parts. The shared
  scalar and borrowed-byte tables do not directly represent those
  keys. Other local helpers include next-up on raw double payloads,
  exact integer checks, hex draw keys and POSIX locale spelling.
  No external Rust dependency runs an origin algorithm.

## Tooling and misses

The workspace command failed with `can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The selected closure builds from the local cache with two independent
locked manifests. The integration profile suppresses debug symbols
to keep the many test executables small. Debug assertions stay enabled.

The plain record import update allows integer fields. OsPlace includes
a bool, and calls pass arenas or records. A fixed join keeps one
definition per type. Binding a loop bound before iterating an editable
arena and extracting nested helpers removed failed Lean cutpoints.
An earlier direct Wasm build failed with `unknown type name 'LaserArena'`.
Local arenas now work on Wasm. The portable join replaces the persistent allocator with a checked borrowed
region and passes mutable slices directly into helpers. The initial
borrowed test driver failed with `expected MutSlice[u32], found Slice[u32]`
and then `wasm32 Lean certify gate failed (996/2392 sites Lean-certified)`.
Keeping the mutable loan on the call and separating inner loops fixed
both. Pilot copying large arena arguments made a single replay expensive.
Splitting by snapshots kept the same input calls and counters. Approval
counts in evidence distinguish residual runtime checks. They do not
establish a proof of behavioral equivalence or complete bounds elimination.

## Timing and memory

[The 11 raw pairs](oracle/bench.csv) alternate implementation order over
the same 72 inputs repeated 10,000 times per sample. Both accepted 360,000
out of 720,000 calls each time. Median wall validation took 2.024 ms in
optimized Rust and 2.845 ms in K including the binding. The median paired
ratio was 1.38. Both kernels use scalar temporaries. The wait4 process
high-water mark was 25,440 KiB on Linux. That figure can include inherited
memory before exec. It cannot separate the two implementations or predict
throughput and peak memory of an integrated collection.

The 400-refresh comparison checked 256 rows with 1,000-byte titles and
identical counters at 10, 100 and 400 rounds. In the clean archive run
the collector ran 800 times. The maximum post-collection footprint was
261,990 words, 256 record mirrors and 256 reverse-map entries. The
[audit response](AUDIT-RESPONSE.md) gives separate RSS observations
before and after the change.

A repeated run after a successful integration failed during fixture
setup with `[Errno 17] File exists: '../../starter/3d/game'`. Python's
copytree would not overwrite symlinks in the previous scratch checkout.
The driver now recreates its private tree at the designated build path
before copying. It never writes to the source checkout.
