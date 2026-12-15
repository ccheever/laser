# Hosted world experiment

## Reproduction and scope

[check.sh](check.sh) builds the joined K from the implementation files and
[modules](modules). The reference is the pinned Exact3 checkout. The
[run record](evidence.json) gives the host, toolchains, commands and counts.
Every call to Cargo uses its locked, offline resolution. The reference and
the integration copy use the same game workspace layout. The latter loses
the entire original hosted source directory before the adapter is installed.
Generated bindings and build output remain in scratch. The crate excludes
wasm32 at its root.

The 236 compact rows break down as follows.

| Rust harness | Rows | Exercise |
|---|---:|---|
| [vectors](oracle/vectors.rs) | 25 | Timing batches, empty clear, lifetime counters, capacity, eviction and deterministic refill with seed 731 |
| [answers](oracle/answers.rs) | 101 | All 16 pressure pairs, 62 motion inputs, 7 pin strings, 6 haptic batches, 5 custom records, 5 save and restore pairs |
| [plain](oracle/plain.rs) | 110 | 96 canonical binary values and malformed inputs, 14 saved JSON objects or refusals |

The first two programs link the original public crate. The last includes
the unedited private Rust publication module to reach values a healthy
Publish cannot produce. Replay generates K calls from the recorded inputs
and checks expected values, lengths, refusals and progress. Several timing
rows share one history. The resulting suite includes 228 tests with the
private checks. All passed under native optimization, forced checks with
ASan and UBSan, and Pilot. Lean approved 1,152 of 2,090 CheckIr sites.
The other 938 retain runtime checks. No assembly proof or general proof of
termination is implied.

A second experiment instruments disposable copies of the five test files.
It runs the original crate first and the native adapter second, serially
within each test executable. [The trace](oracle/trace.gz) matches byte for
byte across 46 named cases and 2,528 lines. Those lines include 1,746
frame calls, 392 mounted frames, 125 admissions, 74 shader binds, 66 view
changes, 30 captures, 25 record calls, 17 state changes, 7 pressure events
and 46 case starts. The harness uses lengths and noncryptographic digests
for large outputs. This comparison can miss a digest collision and omits
nondeterministic durations. A case start alone says nothing about calls
that do not use a traced method. The full traces are native evidence.
Only the compact replay and private tests run on all three K builds.

The final integration pass removes every instrumented copy. Original
hosted tests pass with debug observer (46), shipping release (38) and
release observer (44). These counts overlap. The union matches all 47 distinct test function
names in the five pinned files. The release contract checks
the presence or absence of observer instrumentation. The full Drift test
selection passes 16 cases and the Greybox gamepad target passes three.
The latter exercises real pad delivery. Other dependents were outside this
integration sample.

## Where the work lives

The private world layout is 38 u64 slots plus separate typed storage for
device lifecycle, view facts, haptic words, publication rows and observer
state. K controls installation, admission, focus staging, clock credit,
advance, draw requests, pause and wake, rate and scale, redraw, observation,
tape attachment, publication and restore. During a fallible request the
adapter holds foreign values until the next decision. Earlier external
effects are subject to the dependency's own failure contract. The adapter
retains closures, Session, InputQueue, the native device frame, History
and backing allocations. The public log borrows a real Rust VecDeque.
K controls retention through three u64 counters and an eviction request.
The Rust type and host API require a typed storage view.

The envelope validates each section just before dispatch. A bad settings
section therefore wins over trailing junk. A disposable queue checks posts
before the simulation loads. K publishes the staged world after settings,
live resume, optional focus and discard complete. The initial single-slice
writer limited the entire save to u32. The final writer validates each
length separately and emits absolute u64 offsets. A test uses a maximum
u32 section and reads across 4 GiB with small windows. It checks layout
arithmetic without allocating or reading a multi-gigabyte payload.

The publication table uses twelve u32 words per field. One sorted row owns
the accepted span, a waiting span and the pending change. Non-growing
changes run before growth. A shrink retries waiting entries in key order
and only freshly refused growth reports an error. K decides whether to
query restored names, counts live bytes and compacts superseded ranges.
The host lends schema words, a traversal stack and backing byte storage.
The K scanner validates UTF-8, skips raw JSON values and preserves their
spelling. Tests cover duplicate names, ignored members, numeric widths,
escapes, nesting, exact record charge and undersized output buffers.
Loaned per-call arrays still have u32 element counts. The adapter assumes
the supplied schema and backing table fit those counts, as do the tested
game fixtures. The experiment did not stress allocation failure or an
unbounded collection of waiting values.

## Dependencies and local helpers

The vendor tree mirrors the paths under examples/exact3. Base snapshot
005 supplies UTF-8, number display, ordering, byte codecs, JSON unquoting
and ignored-value scanning. Host supplies view, scale, origin and byte
operations. Device supplies lifecycle, manifest supplies SHA-256 and
session supplies the live clock and format gate. The replay history and
render-core declarations are reference snapshots outside the joined code.
The real Session, InputQueue, Replay, renderer and device objects are
external to the port. Their operations include shader decoding, simulation
advance, tape history, hashing and actual rendering. No local stand-in for
a missing Exact3 dependency is linked.

Local K helpers cover saturating counters, elapsed time, finite coordinates,
JSON control quoting, schema traversal and the sorted span table. These
replace Rust arithmetic, collections and formatting in hosted. The join
keeps the source snapshots unchanged, removes sibling import markers and
limits the public ABI to hosted. Cross-file record arguments, mutable
borrow lifetimes and lack of Rust callback types led to a joined program,
short-lived helper calls and numbered request/completion protocols.
A mismatched default Apple SDK caused a linker failure. The driver selects
the compatible installed SDK through a system receipt. A second release
link failure disappeared after separating the benchmark target and giving
the adapter its own explicit link declaration.

## Negative controls

The survey runs kmutate on all seven implementation files with seed 731
and ten samples per file. The command first checks an unchanged copy.
For each fault the harness runs tests whose transitive K declarations
reach that change. If no test reaches it, the full suite runs. Additional
fixed mutations must produce an actual three-arm test failure. The final
run rejected all 70 sampled faults and all 24 fixed faults. None timed
out. These samples do not exhaust all branches or all combinations of effects.

Early survivors exposed missing checks for observer probes on a hit,
maximum lengths in each save section, skipped settings, invalid raw UTF-8,
overlapping state slots, the last byte in the record budget and the comma
between fields. The corresponding checks are committed. The earlier
[scanner survivor](mutation-survivors.tsv) changed the rejection of zero.
A successful member value always ends after its start. Current survey
counts refer to the final sources, whose sampled positions can differ.

## Timing and memory

The preselected workload pushes 200,000 identical typed timing samples
through each owner, alternating the first arm by round. Both runs include
growth and bounded eviction. The K time includes the binding and typed
deque operations. Each round checks every retained sample, length and both
lifetime counters. A third run calls the same Rust function for noise
control. [Raw rows](oracle/baseline.txt) give round, pushes, Rust ns, K ns,
Rust bytes, K bytes and repeated Rust ns. Round zero warms the programs.

For rounds 1 through 12 the medians were 0.760 ms for Rust and 1.236 ms
for K. The median paired K/Rust ratio was 1.565. A percentile bootstrap
of 20,000 resamples of the twelve ratios with seed 731 gives an approximate
95% interval of 0.732 to 2.686. The repeated Rust/Rust ratio was 1.573
with interval 0.932 to 3.847. These results on the shared machine are
inconclusive. Retained object size plus deque capacity was 24,624 bytes
for Rust and 24,632 bytes for K. This excludes allocator metadata,
transient stack and the rest of the world. No claim about whole-game
latency or memory follows. Shipping Rust remains unchanged.
