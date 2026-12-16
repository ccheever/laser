# Lists and constraint spaces

This group implements the three lists rows of the layout API plan. All three source files reached rung 3 using the Rust adapter. See [coverage.csv](coverage.csv) and [the final report](REPORT.md).

### src/space.rs · lists

| Rust item and public members | K interface |
|---|---|
| `ConstraintSpace { available, fixed, percent_basis, ignore_own_size, ignore_own_bounds, layout_root, new_formatting_context, margin_strut, bfc_offset, clearance_floor, exclusions, fragmentainer, incoming_break, writing, env }` | `LaConstraintSpace` |
| `ConstraintSpace::normalize` | `la_constraint_space_normalize` |
| `ConstraintSpace::normalize_for` | `la_constraint_space_normalize_for` |
| `ConstraintSpace<PartialEq>::eq` | `la_constraint_space_partial_eq` |
| `ConstraintSpace<Hash>::hash` | `la_constraint_space_hash` |
| `ExclusionRect { rect, side }` | `LaExclusionRect` |
| `ExclusionSpace { rects }` | `LaExclusionSpace` |
| `SpaceInterner` | `LaSpaceInterner` |
| `SpaceInterner<Default>::default` | `la_space_interner_default` |
| `SpaceInterner::lookup_hashed` | `la_space_interner_lookup_hashed` |
| `SpaceInterner::intern` | `la_space_interner_intern` |
| `SpaceInterner::intern_for` | `la_space_interner_intern_for` |
| `SpaceInterner::intern_hashed` | `la_space_interner_intern_hashed` |
| `SpaceInterner::get` | `la_space_interner_get` |
| `SpaceInterner::retain` | `la_space_interner_retain` |
| `SpaceInterner::release` | `la_space_interner_release` |
| `SpaceInterner::release_edges` | `la_space_interner_release_edges` |
| `ExclusionSpaceInterner` | `LaExclusionSpaceInterner` |
| `ExclusionSpaceInterner::intern` | `la_exclusion_space_interner_intern` |
| `ExclusionSpaceInterner::get` | `la_exclusion_space_interner_get` |
| `ExclusionSpaceInterner::retain` | `la_exclusion_space_interner_retain` |
| `ExclusionSpaceInterner::release` | `la_exclusion_space_interner_release` |

### src/child_list.rs · lists

| Rust item and public members | K interface |
|---|---|
| `CHUNK_SIZE` | `LA_CHUNK_SIZE` |
| `PlacedChild { offset, fragment }` | `LaPlacedChild` |
| `ChildList` | `LaChildList` |
| `ChildList<Default>::default` | `la_child_list_default` |
| `ChildList<Debug>::fmt` | `la_child_list_debug_write_flags` |
| `ChildList<PartialEq>::eq` | `la_child_list_partial_eq` |
| `ChildList<Hash>::hash` | `la_child_list_hash` |
| `ChildList<Clone>::clone` | `la_child_list_clone` |
| `ChildList<Drop>::drop` | `la_child_list_drop` |
| `ChildIter` | `LaChildIter` |
| `ChildIter<Iterator>::Item` | `LaChildIterItem` |
| `ChildIter<Iterator>::next` | `la_child_iter_iterator_next` |
| `ChildList<FromIterator>::from_iter` | `la_child_list_from_iterator_from_iter` |
| `ChildList<From Vec>::from` | `la_child_list_from_vec` |
| `ChildList::with_hint` | `la_child_list_with_hint` |
| `ChildList::len` | `la_child_list_len` |
| `ChildList::is_empty` | `la_child_list_is_empty` |
| `ChildList::get` | `la_child_list_get` |
| `ChildList::iter` | `la_child_list_iter` |
| `ChildList::chunk_ptr_eq` | `la_child_list_chunk_ptr_eq` |
| `ChildList::replace` | `la_child_list_replace` |
| `ChildList::shift_y_from` | `la_child_list_shift_y_from` |
| `ChildList::push` | `la_child_list_push` |
| `ChildList::push_retained` | `la_child_list_push_retained` |
| `ChildList<Extend>::extend` | `la_child_list_extend` |
| `ChildList<Index>::Output` | `LaChildListOutput` |
| `ChildList<Index>::index` | `la_child_list_index` |
| `ChildList<IndexMut>::index_mut` | `la_child_list_index_mut` |
| `ChildList::clone_prefix` | `la_child_list_clone_prefix` |

The adapter reaches these through the ops of `la_lists_child_call` and
`la_lists_children_view`. Edits call the inner functions, for example
`la_child_replace_at`, `la_child_shift`, `la_child_append` and
`la_child_prefix`, with the build's debug flag. The named wrappers fix
the debug behaviour and serve K callers and the private tests.

### src/lanes.rs · lists

| Rust item and public members | K interface |
|---|---|
| `LANE_CHECKPOINT_STRIDE` | `LA_LANE_CHECKPOINT_STRIDE` |
| `LANE_CHUNK_SIZE` | `LA_LANE_CHUNK_SIZE` |
| `LaneItemRecord { start_lane, span, stack_start, outer_stack }` | `LaLaneItemRecord` |
| `LaneItemList` | `LaLaneItemList` |
| `LaneItemList<Debug>::fmt` | `la_lane_item_list_debug_fmt_flags` |
| `LaneItemList<PartialEq>::eq` | `la_lane_item_list_partial_eq` |
| `LaneItemList<Clone>::clone` | `la_lane_item_list_clone` |
| `LaneItemList::with_capacity` | `la_lane_item_list_with_capacity` |
| `LaneItemList::len` | `la_lane_item_list_len` |
| `LaneItemList::is_empty` | `la_lane_item_list_is_empty` |
| `LaneItemList::get` | `la_lane_item_list_get` |
| `LaneItemList::push` | `la_lane_item_list_push` |
| `LaneItemList::set` | `la_lane_item_list_set` |
| `LaneItemList::truncate` | `la_lane_item_list_truncate` |
| `LaneCheckpoint { item_idx, cursor, running_pos, has_item }` | `LaLaneCheckpoint` |
| `LanesRecord { fragment, space, run_serial, grid_axis, track_starts, track_sizes, equal_tracks, grid_gap, stack_gap, tolerance, tolerance_infinite, content_start, padding, border, justify_items, align_items, checkpoints, overflow_contained, tail_cursor, tail_running_pos, tail_has_item, items }` | `LaLanesRecord` |
| `FragmentArena::lanes_record` | `la_fragment_arena_lanes_record` |
| `FragmentArena::set_lanes_record` | `la_fragment_arena_set_lanes_record` |

## Storage and handoff

The session lends growable word buffers. K assigns and recycles slots, checks
capacity before publication and keeps handles relative to their owner.
A refusal preserves the old value and any incoming hold. Discard a trapped
job without resuming.

| State | Writer and lifetime |
|---|---|
| Child directory and chunks | A list owns its directory reference. Copies borrow edges. An installation or writer holds each inline edge or shares one set per owned chunk. Give transfers ownership to the graph. The graph consumes retain and release requests in order. A dropped writer transfers its chunk cursor to the queue. |
| Lane items and checkpoints | Lane lists share immutable chunks until mutation. The optional node table holds a snapshot reference. Fragment and space numbers in a snapshot are identities only. |
| Constraint value | Normalization returns an independent copy. Graph supplies dependencies and hints. |
| Spaces, exclusions and tokens | Separate K tables own immutable payloads, ID sequences, reference counts and reclamation. Graph must consume both optional holds on **each** release_edges call, including nonfinal decrements, as in fragment.rs. |
| Iterators, views and lookups | Borrowed from their corresponding owner. No slice escapes. |

For shared-directory cleanup, `la_released_take_last_chunk` lends a pin
while another reader exists. `la_released_take_directory` transfers any
remaining pins when the last reader disappears between polls. The graph
charges one step per remaining pin. See [NOTES.md](NOTES.md).

Interner payloads have separate free stacks by size. Short keys and
37-word spaces have exact sizes. Other keys use power-of-two capacities
up to 2³¹ words. Index growth uses the shared coalescing allocator.
Each interner starts with two 64-bucket directories. K doubles them
when an insertion would exceed two live entries per bucket on average.
The lane table grows at one per bucket. It maintains separate links
for iteration and pop. Both tables free grown directories on final
removal. A large lane capacity hint reserves up to 4,096 items initially.
The list grows beyond that on demand.

The tests and adapter are scaffolding. Rust retains the rest of the crate.

## Reproduction

From this directory run `./check.sh`. Provide the pinned Laser executable
and Lean checker in `LASER` and `LASER_LEAN_CHECK`, cache and output
directories in `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`, the Cargo job limit
in `CARGO_BUILD_JOBS` and Exact3 at the reference pin in `RUST_TREE`.
Set RUSTUP_TOOLCHAIN to 1.100.1. Set `K_PIN` or `LASER_PIN` to the compiler
commit. The check compares it with `oracle/compiler-pin` and the supplied toolchain pin. With only
the shared toolchain environment, the script uses `EXACT3_BASE` as the
reference and creates a temporary build directory. On macOS
the paid-by-use example test requires llvm-nm or GNU nm.
Use Python 3.9 or newer,
Node, Rust and a populated offline Cargo cache. The gate uses the lead's
join, verification and workspace helpers. It writes scratch copies for
input tracing and for the Rust adapter. The release comparison checks seven
binary streams and the audit transcript. A separate unwind build compares
[formatter output and panic messages](oracle/flags.txt) and a seeded
[interner workload](oracle/churn.rs) up to a million inputs per kind.
The gate checks the shared table against published base snapshots. An
isolated copy of layout/api can use `BASE_SNAPSHOTS` or the
[published hashes](oracle/table-snapshots.json). The gate runs the tests and mutations, checks the grid dependency path, and writes
[evidence.json](evidence.json). See [NOTES.md](NOTES.md) for call order
and status codes.

* `./check.sh build` builds both targets with Lean using only K sources.
* `./check.sh bench` prints seven paired normalization samples plus a
  repeated Rust control. The process high-water mark includes
  the test process and the input file. See [research.md](research.md).
* `./check.sh adapter` regenerates the reference inputs, builds the Rust
  adapter and runs the comparison, skipped-call probes and Cargo suites.
* `./check.sh matrix` builds [oracle/child_matrix.rs](oracle/child_matrix.rs)
  against the pinned Rust crate and the adapted crate, in release and in
  debug. It compares every ChildList method for lengths 0 to 130 and every
  argument from 0 to the length plus 34, 200 and usize::MAX, line by line,
  results and panic texts alike. It then faults K's Index replies and
  skips each K op in turn; both must change the output. Last, it records
  the sampled runs' ABI calls and checks them against the committed traces.
* `./check.sh vectors` runs the committed vectors and private checks via
  `laser run` without Rust. These include a replay of every recorded
  adapter call to K (`oracle/abi-*.xz`, generated by
  [oracle/abi_trace.py](oracle/abi_trace.py)) that compares each result
  and each edited slice and memory. The full command runs `laser test`
  on the regenerated vectors and checks them byte for byte against the
  committed streams before running the focused mutations.
  `LISTS_ABI_RECORD=1` rewrites the traces, including the grid suite's,
  which is recorded only then because its call order varies.

The full sweep of round 4 is in [oracle/kmutate-sweep.tsv](oracle/kmutate-sweep.tsv)
and its survivors' reruns in [oracle/kmutate-rerun.tsv](oracle/kmutate-rerun.tsv).
`oracle/survivors.py FILE.lsrk PRIOR.tsv OUT.tsv` reruns a sweep's survivors
against the current check. For the additional mutation audit from this
directory use the following commands. The CPU limit bounds nonterminating mutants. The unchanged copy
must pass first. The working copy of the group and the original lead
directory are different inputs, so make sure LISTS_API points at the lead.
See [mutation-survivors.tsv](mutation-survivors.tsv) for equivalent changes.

```sh
export LISTS_API="$(cd .. && pwd)" TMPDIR="$CARGO_TARGET_DIR/layout-lists"
mkdir -p "$TMPDIR"
while read -r file; do
    kmutate "$file" --root . --jobs 2 --seed 23 --max 55 --timeout 90 \
        --run 'ulimit -t 15 && ./check.sh vectors' \
        --out "$TMPDIR/$file.tsv"
done < SOURCES
```

## Scope and scaffolding

The four files in SOURCES contain 1,903 K lines. The shared declarations,
core and vendored layout unit are supplied once by the lead. K owns the
allocator inside each buffer, reference counts, edits, equality and hash
streams, snapshot contents, validation and release decisions. Its lists
use four inline entries inside an allocated directory and 32 children per
chunk. Lane chunks hold 64 entries. A clone copies the directory links.
A snapshot copies its data. These choices affect cost and memory layout.

The Rust adapter grows the backing buffers after refusal, lends typed
projections for reference-returning methods, forwards K's ordered graph
events and drives Rust iterators, hashers and formatters. A mutable point
loan writes back on the next access or drop. Every lane snapshot read decodes the
K fields, spans, checkpoint vectors and items. K compares the decoded
value with the original before allowing the adapter to preserve Rc
identity. The original cannot supply missing fields. K also writes
compact and pretty ChildList and LaneItemList debug output, including
numeric flags, signs, radix prefixes, width and UTF-8 padding. Rust passes
the pinned formatter options and writes the bytes to the sink. Interner views exist only for live IDs. Graph, scheduling and
every other group remain the original Rust in these integration tests.

The following scaffolding is excluded from coverage. Counts are physical
lines and exclude generated bindings, vectors and the lead's tools.

| Component | Lines |
|---|---:|
| Rust adapter modules | 1,312 |
| Shared Rust wire conversion | 105 |
| K call adapters including the normalization probe | 442 |
| Rust oracle, ChildList matrix and benchmark | 1,297 |
| K replay helpers and private tests | 1,304 |
| Python including adapter setup, ABI trace and replay generator | 1,415 |
| Node Wasm drivers | 35 |
| Shell launcher | 18 |
