# Fragment lifetime and reuse

This is the graph interface for the [layout join](../PLAN.md). The table
covers fragment.rs at fa6a2bcc. It names the intended counterparts.
[Coverage](coverage.csv) records the verified subset.

## Ownership

| Resource | Owner and transfer |
|---|---|
| Shared records, raw metrics, intrinsic keys, LeafMemo | Copy values. Absent option payloads do not participate in equality. The caller owns its memo. |
| Fragment name, payload, references and pending final holds | One LaFragmentArena per session. Insertion gives the caller one hold. Reading borrows. Reuse retains on a match. IDs increase even when storage is recycled. |
| Children | Lists supplies the directory and transfers already held edges or requests acquisition. Each arena holds each distinct chunk once. Foreign installs detach. |
| Spaces, exclusions, tokens, lines | Lists and text own interned values. Graph requests separate holds for every edge including repeated IDs. Space zero begins with a permanent hold. |
| ReleaseQueue | A view of the same arena FIFO. A queued final hold remains live. Reserve successors before consumption. Release table loans before stepping another owner. |
| Columns and natural flags | Graph owns a record per full node key and holds content and each piece. Natural flags are generation-specific hints with separate known and value bits. |
| NodeCache | Each layout or measure slot holds one reference. Intrinsics and lookups borrow. Eviction and drop give back holds. Observe owns the observation payload and receives it on teardown. |

## Interface

| Rust item and public members | K interface |
|---|---|
| `Fragment { node, index, key, size, children, lines, overflow, scroll, baselines, padding, border, bfc_block_offset, self_collapsing, end_margin_strut, exclusions_out, break_token, out_of_flow, proof, provisional }` | `LaFragment` |
| `Fragment::overflow_for_parent` | `la_fragment_overflow_for_parent` |
| `IntrinsicInput { writing, epoch, env, percent_basis, definite_block, ignore_preferred_inline_size, ignore_inline_bounds }` | `LaIntrinsicInput` |
| `IntrinsicInput::normalize_for` | `la_intrinsic_input_normalize_for` |
| `MinMaxSizes { min_content, max_content }` | `LaMinMaxSizes` |
| `NO_LEAF_UNIT` | `LA_NO_LEAF_UNIT` |
| `LeafMemo { epoch, env, min_w, max_w, nat_h, nat_baseline, nat_block_cap, last_w, last_h, last_baseline, last_block_cap }` | `LaLeafMemo` |
| `LeafMemo::empty` | `la_leaf_memo_empty` |
| `ColumnRecord { node, content, column_width, block_size, columns }` | `LaColumnRecord` |
| `RecordedColumn { pieces, next, start, reach }` | `LaRecordedColumn` |
| `FragmentArena` | `LaFragmentArena` |
| `FragmentArena<Default>::default` | `la_fragment_arena_default` |
| `FragmentArena::insert` | `la_fragment_arena_insert` |
| `FragmentArena::insert_in_space` | `la_fragment_arena_insert_in_space` |
| `FragmentArena::insert_leaf_in_space` | `la_fragment_arena_insert_leaf_in_space` |
| `FragmentArena::get` | `la_fragment_arena_get` |
| `FragmentArena::with` | `la_fragment_arena_with` |
| `FragmentArena::prev_child_at` | `la_fragment_arena_prev_child_at` |
| `FragmentArena::reuse_child_if_matches` | `la_fragment_arena_reuse_child_if_matches` |
| `FragmentArena::fragment_count` | `la_fragment_arena_fragment_count` |
| `FragmentArena::contains` | `la_fragment_arena_contains` |
| `FragmentArena::retain` | `la_fragment_arena_retain` |
| `FragmentArena::release` | `la_fragment_arena_release` |
| `FragmentArena::retire_values` | `la_fragment_arena_retire_values` |
| `FragmentArena::retire_list` | `la_fragment_arena_retire_list` |
| `FragmentArena::release_queue` | `la_fragment_arena_release_queue` |
| `FragmentArena::intern_space` | `la_fragment_arena_intern_space` |
| `FragmentArena::intern_space_for` | `la_fragment_arena_intern_space_for` |
| `FragmentArena::space` | `la_fragment_arena_space` |
| `FragmentArena::release_space` | `la_fragment_arena_release_space` |
| `FragmentArena::intern_exclusions` | `la_fragment_arena_intern_exclusions` |
| `FragmentArena::exclusions` | `la_fragment_arena_exclusions` |
| `FragmentArena::release_exclusions` | `la_fragment_arena_release_exclusions` |
| `FragmentArena::poll_lines` | `la_fragment_arena_poll_lines` |
| `FragmentArena::lines` | `la_fragment_arena_lines` |
| `FragmentArena::with_lines` | `la_fragment_arena_with_lines` |
| `FragmentArena::release_lines` | `la_fragment_arena_release_lines` |
| `FragmentArena::intern_break` | `la_fragment_arena_intern_break` |
| `FragmentArena::column_record` | `la_fragment_arena_column_record` |
| `FragmentArena::set_column_record` | `la_fragment_arena_set_column_record` |
| `FragmentArena::natural_flag` | `la_fragment_arena_natural_flag` |
| `FragmentArena::set_natural_flag` | `la_fragment_arena_set_natural_flag` |
| `RELEASE_PER_CHARGE` | `LA_RELEASE_PER_CHARGE` |
| `ReleaseQueue` | `LaReleaseQueue` |
| `ReleaseQueue::is_empty` | `la_release_queue_is_empty` |
| `ReleaseQueue::drain` | `la_release_queue_drain` |
| `CacheKind { Layout, Measure }` | `u32 LA_CACHE_KIND_…` |
| `NodeCache` | `LaNodeCache` |
| `NodeCache::new` | `la_node_cache_new` |
| `NodeCache::store` | `la_node_cache_store` |
| `NodeCache::lookup` | `la_node_cache_lookup` |
| `NodeCache::store_intrinsic` | `la_node_cache_store_intrinsic` |
| `NodeCache::intrinsic` | `la_node_cache_intrinsic` |
| `NodeCache<Drop>::drop` | `la_node_cache_drop` |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. The oracle links the pinned crate
offline. Build products stay below CARGO_TARGET_DIR.

## What runs

The [join notes](NOTES.md) give the storage layout, preconditions and
handoffs. The interface table includes contracts for services still
under development. K owns the following decisions in this experiment.

* Slot selection and retirement, reference counts, FIFO order, inline
  multiplicity, release on the last hold, and reacquisition.
* Fixed fragment fields, baseline clamping, parent overflow, child
  matching, intrinsic normalization and memo initialization.
* Cache hit, promotion, eviction and drop, proof replay and provisional
  suppression. Column validation, hold transfer, retirement order
  and natural flag updates.
* Space normalization via lists, edge acquisition batches, bounded
  cursor transitions and refusal before publication.

Rust still provides the backing allocations in the adapter. It keeps
a mirror decoded from K rows for borrowed callbacks and receipt code.
It also supplies ChildList, directories, column piece and break byte
payloads, actual value and line interners, observation objects and
destructors. The K session and poll protocols are tested separately.
They cannot replace the missing producers in the combined program.
The test cases that edit the tree still use Rust. Neither test file
has full K owner coverage.

Run `./check.sh build` without Rust sources to verify and build the K
library on both targets. Run `./check.sh` for the differential, mutation,
Wasm and adapted suite checks. Run `./check.sh bench` on Linux for paired
wall time and process high-water memory. The benchmark first checks all
three vector programs with each optimized library. The harness changes its
scratch copies of fragment.rs. No test source is edited.

The scaffold includes 1,072 lines under oracle/adapter (888 Rust and
Python plus 184 K ABI lines) and 990 other oracle source lines.
The production K totals 1,079 lines. The private checks add 249.
None of the scaffold counts toward port coverage.
