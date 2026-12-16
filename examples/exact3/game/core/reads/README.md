# Presentation reads

This group covers game/core/src/read.rs and its five assigned test files.
Use the core join order in ../PLAN.md. Run `./check.sh` with LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set.
`./check.sh build` needs no Rust checkout. `./check.sh bench` compares
optimized unrecorded before predicates on the same tick and thresholds.
Alternate order, compare counts, print paired times and peak process RSS.

## Interface and ownership

The interface below is the port contract. See coverage.csv for implementation
status. K issues synchronous requests on immutable World, store, tree and
history loans. Only the provider can resolve an opaque value, check its type
and generation, or release a guard. A read grants no capability or edit.
Frames retains the recording until commit, discards it on cancellation or
unwind and retries the frame. The recorder owns mask growth, dependency
selection, insertion order, duplicate elimination and the earliest wake.
A full buffer leaves the refused step unchanged. Retry from the reported
cursor with the earlier successful steps still in the unpublished candidate.

| Rust surface | K counterpart | State and effect |
|---|---|---|
| WorldInstance, new, Clone, PartialEq, Debug | GcWorldInstance, gc_read_instance_needed, gc_read_instance_equal, gc_read_instance_debug | Copy of a history lifetime stamp. World publishes identity on demand, restore preserves it. |
| Read, Clone, Copy | GcRead | Copyable read context. World and epochs lent separately. |
| Read::get | gc_read_get | Observe row before optional store loan |
| Read::require | gc_read_require, gc_read_required, gc_read_absence | Observe row and select success, missing component or stale entity |
| Read::query | gc_read_query | Bind observer for term and filter acquisitions |
| Read::resource | gc_read_resource | Resolve schema slot after resource acquisition |
| Read::tick | gc_read_tick | Tick dependency and clock |
| Read::before | gc_read_before | Strict test, coalesce future thresholds independently in each recording |
| Read::world_instance | gc_read_world_instance | History identity, no observation |
| Read::hz, dt | gc_read_hz, gc_read_dt | Fixed rate and duration, no observation |
| Read::alive | gc_read_alive | Allocator life by index |
| Read::has | gc_read_has | Component row presence |
| Read::len, is_empty | gc_read_len, gc_read_is_empty | Whole allocator life |
| Read::revision | gc_read_revision | Whole marking revision |
| Read::changed, marked | gc_read_changed, gc_read_marked | Observe whole column before store iterator |
| Read::changed_pages, pages | gc_read_changed_pages, gc_read_pages | Observe whole column before page loan |
| Read::changed_subtrees | gc_read_changed_subtrees | WorldPose, InHierarchy, Links then allocator life before tree traversal |
| Dependency (Row, Column, Resource, Look, Life, Lives, Epoch, Tick, Revision, Reset, Before), Clone, Copy, Eq, Ord, Debug | GcDependency, gc_read_compare, gc_read_dependency_name, gc_read_debug_layout | Ordered tag and two payload words. Before stores the full tick. |
| Dependency::kind, column | gc_read_kind, gc_read_has_column, gc_read_column | Diagnostic group and optional slot |
| Dependencies::has, words, mark, contract, clear | gc_read_contains, gc_read_word, gc_read_words, gc_read_window, gc_read_mark, gc_read_contract, gc_read_clear | Inline mask plus spill and ordered non-owner entries |
| Recorder::row, record, misses, ReadObserver::column | gc_read_route, gc_read_record, gc_read_misses, gc_read_lookup | Recorder selects active or outside, compares full owner identity, handles debug faults |
| Recording::drop, tick_key | gc_read_finish, gc_read_tick_key | Disable recording and latch abort. Split tick into ordered words. |

## Provider boundary

[NOTES.md](NOTES.md) specifies the request words and phases. Each named
Read operation above produces an observation or an unobserved scalar.
gc_read_access orders the provider loan and the observation.
gc_read_acquire advances a GcReadRecorder in a K-only join. The caller
lends separate storage to the two recordings. The World specialization
can resolve live handles, counts, emptiness and Transform loans.
The standalone join includes World through staged.lsrk and the Tree
API. gc_read_tree_effect translates Tree's dependency bits to the same
recorder effects. Hierarchy traversal remains with Tree.

The integration adapter replaces every implementation block and free
function in read.rs in a scratch copy. It retains the public data layout,
documentation tests and module declarations. Rust transports the payload
enum in stack windows of eight dependencies. K scans each window and
chooses whether to reuse, update, append or ask for more space. The Rust
frame table supplies the backing Vec allocations, OnceCell and Arc pin.
K calculates mask length and the loan offset from full-width slot values.
The adapter passes a single spill word at a time, even for large vectors.
K checks the target overflow threshold before deciding to shrink either
vector. The identity comparison borrows two pinned tokens only during a call.
No address enters K state or a save. K-only callers use GcLifetime stamps.

Existing Rust providers still check registration, resolve component and
resource types, keep guards live, execute queries and marks, walk the
hierarchy and publish frames. Those implementations belong to other
groups. K supplies the diagnostic names, tuple layouts and missing-row phrases.
Rust forwards fields to the caller's Formatter and reports unwinding.
On a failed mandatory get, K classifies the refusal. The adapter calls
Store::require on that missing row so the original provider raises the
panic or Wasm E1202. A missed get acquires no guard. Successful reads
still acquire exactly one guard. The adapter has no read.rs fallback.

## Reproduction

Run from this directory. The environment also needs the Rust game
toolchain with wasm32-unknown-unknown, Node, Python 3 and the workspace
Bun pin. The check looks for the pinned Bun installation under HOME
before using PATH. Cargo runs
offline with the lockfile. The two independent scratch game trees contain
the oracle with one additional test and the integrated crate with all
original tests. The latter is checked byte for byte outside read.rs.

The check reads the compiler commit from K_PIN or LASER_PIN and the
reference pin from EXACT3_PIN or the coordinator pin files. It records
the actual rustc version and both compiler and checker digests. Source
digests identify each joined file. The check verifies them again before
writing evidence, including World and Tree inputs. Every run prints
the scratch path. A successful full run writes evidence.json there.
The checked-in receipt is a saved copy. Runs leave the checkout alone.
BUN can name the pinned executable. Peak child RSS in bench mode comes
from wait4, in KiB after conversion on macOS.

The check regenerates [boundary results](oracle/boundary.txt),
[thresholds](oracle/clock.txt),
[recordings](oracle/trace.txt) and [fixture output](oracle/cases.txt).
It compares recordings in the three native arms and Wasm, then checks
the original fixtures through the native adapter. Process identifiers,
timing and panic sites in the general test log are normalized. The
private probe separately compares the exact file, line, column and
message of each missing or stale required row. It checks the phrase
from K independently against the stock message.
Cargo also type-checks exact-game-core for release wasm32 in both
trees. The Wasm execution uses the K replay driver under Node. The full
Rust integration runs on the native host. The two ignored measurements
run separately. Their times are observations,
and the unmodified tests report any missed performance bars.

Production K totals 512 lines. The 285 private test lines and scaffolding
are excluded from port counts. The oracle has 1,289 lines including the K
replay and check driver. The adapter has 637 lines including 496 of Rust.
Generated bindings and retained vector data are excluded from those totals.

## Audit probes

The additional adapter probe runs after the original suites. It requires
the same Rust boundary results and private recorder snapshots, then
forces each reads binding to return early in a separate process. The
first call of a skipped binding must be reached, and the omission must
change the answer or fail the test. The additional test stays outside
the original test counts. Each K test invocation checks the version 2
JSON report for the requested file, complete status and all expected
test names. Only completed failures can reject a named mutation.

Run `bash oracle/faults.sh` for the separate kmutate sweep. The default
seed and maximum apply to each production file. READ_CORE points at
the unchanged providers while kmutate copies only the group under test.
The command preserves kmutate's nonzero exit for any survivor. Compare
the reports under CARGO_TARGET_DIR/reads-faults against
[the equivalent edits](mutation-survivors.tsv). Every other accepted
edit and any timeout require investigation. [Sweep pins](mutation-pins.tsv)
record the compiler and source digest for each file. For a targeted
rerun, export READ_CORE as the absolute parent directory of reads,
then run the kmutate command in oracle/faults.sh for the affected file.

The port reads typed game data. It has no text or binary grammar, serde
decoder, Unicode table or platform math routine. The only floating-point
result computed here is a fixed-step division. The paired runner checks
22 rate boundaries and one million generated
u32 rates against Rust. The replay checks both rounding orders at
16,777,217 and 33,554,435 by requiring the exact Rust bits. Zero yields
positive infinity. No rate yields NaN.
