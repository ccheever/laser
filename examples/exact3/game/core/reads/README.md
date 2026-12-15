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
A full buffer leaves the candidate unchanged for retry.

| Rust surface | K counterpart | State and effect |
|---|---|---|
| WorldInstance, Clone, PartialEq, Debug | GcWorldInstance, gc_read_instance_equal, gc_read_instance_debug | Copy of a history lifetime stamp. World publishes identity on demand, restore preserves it. |
| Read, Clone, Copy | GcRead | Copyable read context. World and epochs lent separately. |
| Read::get | gc_read_get | Observe row before optional store loan |
| Read::require | gc_read_require | Observe row before mandatory store loan |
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
| Dependency (Row, Column, Resource, Look, Life, Lives, Epoch, Tick, Revision, Reset, Before), Clone, Copy, Eq, Ord, Debug | GcDependency, gc_read_compare, gc_read_dependency_name | Ordered tag and two payload words. Before stores the full tick. |
| Dependency::kind, column | gc_read_kind, gc_read_column | Diagnostic group and optional slot |
| Dependencies::has, words, mark, contract, clear | gc_read_contains, gc_read_word, gc_read_mark, gc_read_contract, gc_read_clear | Inline mask plus spill and ordered non-owner entries |
| Recorder::row, record, misses, ReadObserver::column | gc_read_route, gc_read_record, gc_read_misses, gc_read_lookup | Recorder selects active or outside, compares full owner identity, handles debug faults |
| Recording::drop, tick_key | gc_read_finish, gc_read_tick_key | Disable recording and latch abort. Split tick into ordered words. |

The expected Rust boundary is the unmodified provider API and borrowed Rust
guard types, plus transport of the K decisions into the layout frames uses.
See NOTES.md for join details.
