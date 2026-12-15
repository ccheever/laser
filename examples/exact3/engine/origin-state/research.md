# Origin state observations

## Verdict and scope

K owns the collection and launch state transitions. The six sources
account for 3,687 Rust lines. The 778-line Rust fixture file is replayed.
All seven rows have integrated evidence. The driver records the compiler
and Exact3 pins, host and per-command outcomes in [evidence](evidence.json).
The shipped Rust tree is unchanged.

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
and does not infer path coverage from a function visit. Node exercises
the portable command and string exports directly, including an exact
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
seed and sample of up to 40 faults per production file. The unchanged
command passed for each file. The message literals offered no candidates.
Of 460 seeded edits, 349 produced a nonzero command exit initially and
110 survived. The remaining edit changed the search loop in fold.lsrk
from size greater than one to size at least one. With size one, half
is zero and the loop never shrinks. It reached the 180 second timeout.
A kmutate exit can include a compiler rejection or trap. The separate
38 hand-written mutations require a wrong returned answer.

[Four equivalent changes](mutation-survivors.tsv) affect an unused
constant, an empty range and two numerical endpoints. The other 106
survivors now have [recorded tests](oracle/rechecks.tsv). For repeated
operators on the same line the report gives no column. I reapplied each
possible occurrence in a fresh copy. All 128 placements were rejected
after adding the new inputs. The first mixed-key probe used a positive
number which happened to give the same order even without the type
comparison. A negative number exposed the difference. The replay table
drops the test_os_ prefix and identifies traps separately. A trap here
is an observable change in the faulty program. The unchanged K returns
normally. Wasm allocation probes distinguish refusing before a write
from a later bounds trap and check a zero-length allocation at capacity.

## Representation and ownership

The K header and OsPlace live in types.lsrk. The owner has a single
growable word arena. Vector and record references survive backing store
relocation. When the backing store cannot grow, the unpublished operation
traps. An ordinary refusal is a result, and the same session can continue.
Heap offsets, lengths and diagnostic counts fit u32. Operation counters,
sequences, read ids and floating payloads use two words. Counts therefore
have a narrower range than usize on a 64-bit Rust build. K retains dead
versions and the Rust identity mirror retains corresponding objects
until collection drop. This is a material space regression for long
sessions. The per-thread launch stack rewinds each frame, including on
guarded unwinding. The Wasm caller supplies and releases a fixed region.

The bridge receives field kinds, declaration and byte projections and
invokes no Rust algorithm. The typed host performs evaluator, entropy,
environment and TLS operations. Opaque Any payloads, borrowing, VM
representation, Rust Debug quoting of a rejected seed and static string
lifetimes stay at that boundary. The host can inspect private fixture
shapes only in tests. Session handles are trusted internal plumbing.
The native and Wasm command surfaces should be kept behind validated
callers. Process failure, deliberate malformed internal handles and
native allocation exhaustion were not injected. The iterative VM traversal
budgets 256 levels for admitted plan data.

## Dependencies and local helpers

The unchanged plan, num and core-eval sources in vendor match revision
`e1c90be60`. The later merge extracted the same length comparison in
core-eval into ce_value_len. The vendored version retains the inline
comparison used in the fault campaign.

- Snapshot 004 supplies base_validate and base_compare. Vendored num
  records and decimal supply num_read_decimal for the launch seed.
  Decimal grammar and bit rounding come from that implementation.
- The coordinator merge supplied engine/core-eval. The join selects
  ce_equal and its required functions unchanged for primitive number
  and bool comparison. Heap text and aggregate equality use the
  arena's key comparator and iterative traversal. Identity is offset
  equality. Core-eval takes serialized byte slices, while origin rows
  retain child handles and the set cache must preserve identity.
- The frozen plan types are vendored unchanged. The merged envelope
  reader takes a serialized stream and sticky error state. This adapter
  gets the already decoded declaration and field ids. The plan overview
  names a Notebook selector but there is no corresponding K definition
  in this checkout. os_order_field,
  os_notebook and bridge commands 45 and 50 implement the needed
  declaration checks locally. Callers project admitted field metadata.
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
The direct Wasm build failed with `unknown type name 'LaserArena'`.
The portable join replaces the allocator with a checked borrowed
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
out of 720,000 calls each time. Median wall validation took 2.301 ms in
optimized Rust and 2.928 ms in K including the binding. The median paired
ratio was 1.27. Both kernels use scalar temporaries. The wait4 process
high-water mark was 24,304 KiB on Linux. That figure can include inherited
memory before exec. It cannot separate the two implementations or predict
throughput and peak memory of an integrated collection.

A repeated run after a successful integration failed during fixture
setup with `[Errno 17] File exists: '../../starter/3d/game'`. Python's
copytree would not overwrite symlinks in the previous scratch checkout.
The driver now recreates its private tree at the designated build path
before copying. It never writes to the source checkout.
