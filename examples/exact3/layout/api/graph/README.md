# Fragment lifetime and reuse

This is the graph interface for the [layout join](../PLAN.md). The table
covers fragment.rs at fa6a2bcc. It names the K counterparts.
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
CARGO_TARGET_DIR, K_PIN (or LASER_PIN) and RUST_TREE set. The oracle
links the pinned crate offline. Read the fresh report at
`$CARGO_TARGET_DIR/graph/evidence.json`. The checked-in report is left
unchanged. The parent runner removes it in a temporary group copy to
request a fresh file in that copy as well.

## What runs

The [join notes](NOTES.md) describe preconditions and ownership transfers.
K manages the fragment table, IDs, 26-word rows, hold counts, queue,
cache, column directory, retirement cursors and natural flags. The lists
group supplies child chunks, lanes and space, token and exclusion
interning. The text group supplies line polling and storage. The core
page directory associates opaque payloads with handles.

The adapter lends the backing buffers. It keeps borrowed views decoded
from K rows, supplies Rust values by handle and calls external closures,
iterator steps and destructors. K decides when to request work, release
holds, stop, refuse or resume. An external step can reenter the arena.
No session loan crosses that call.

* `./check.sh build` verifies and builds the native library and Wasm
  module without reading Rust sources.
* `./check.sh` checks the vectors, private state, mutations, Wasm and
  the adapted API, columns, flex and grid suites. A separate observation run compares
  the order of graph operations while leaving the other services in
  Rust. A second execution of the unchanged publication and reuse
  files also binds the tree fixture to K. That binding supports the
  style and calculation inputs authored by these tests only.
* `./oracle/seed.sh $(cat SOURCES)` runs kmutate on each production file
  from this directory. The copied graph joins the same peer manifests.
  Each run compiles the functions reachable from its relevant vector
  and private tests. Results go to CARGO_TARGET_DIR/graph.
* `./check.sh bench` verifies both optimized binaries against the three
  fragment vector programs and measures time, RSS, flag and column scaling. Process
  memory uses the executable’s own high-water mark on Linux. On
  macOS the launcher converts wait4 bytes to KiB.

No Rust tests are edited. The tree observation probe inserts logging
into a separate copy of the first two cases. Both integration runs
keep the original assertions and inputs.

## Negative checks

The replay fails if any production graph function is missing from
the dependency closure of the K tests. A separate Rust driver calls
the generated bindings against the actual native library. It first
checks the answers and side effects with no faults. Then it forces
one entry at a time to return the default answer without running K
or writing output. Every bypass has to reach the selected entry and
fail the driver. This covers 38 exports including both fixture ABIs.

A separate scratch library links the real graph adapter with the
fault-injecting binding. The trace, cases, extra and refusal programs
must first reproduce the committed Rust answers. The unchanged
publication tests must also pass. Each of 26 forced returns must then
reach the named binding and either fail its caller or change the output.
The two checks overlap. Neither count adds Rust tests to coverage.

The refusal probe compares the stock and adapted debug libraries with
[committed outcomes](oracle/refusals.txt), including panic messages,
the order of flag validation and clamp checks, and state after refusal.
A missing generation precedes the shift in a lookup. The shift and
multiply errors are distinct in checked builds. Unchecked builds use
the wrapping slot behavior. The K replay exercises both modes and
the boundary from 32-bit spans to unrepresentable counts.

Break tokens are opaque, with no grammar or Unicode interpretation.
A seeded Rust driver compares each returned ID on 1,048,576 calls to
`intern_break`. It includes every byte value, empty rows, embedded
newlines and zeroes, repeats and one-byte changes. A failure identifies
the first batch, offer and bytes. Neither serde nor a host parser
participates. This group has no platform math or generated NaN results.

The [seed 17 sweep](oracle/km.tsv) records 40 faults per production
file. Of 280 changes, 252 failed immediately, 26 survived initially and
two corrupted chains timed out. Run the following from this directory
to repeat the follow-up with the new regression inputs.

```sh
python3 -B oracle/recheck.py lifetime services drain records cache
```

The two timeout cases now fail isolated link tests before a traversal
can cycle. The 25 non-equivalent rows including those two fail at all 28
candidate token positions. The [three equivalent changes](mutation-survivors.tsv)
include the clamp comparison also seen in the [earlier seed 1 run](oracle/audit-seeds.tsv).

See the [audit response](AUDIT-RESPONSE.md) for reproductions and limits.
There are 1,217 production K lines and 967 private test lines. The
scaffold has 1,639 lines in oracle/adapter including 313 K ABI lines,
plus 1,879 other oracle source lines. These counts exclude data,
reports, generated bindings and the shell entry point. The ledger
uses wc -l on the three assigned Rust files.
