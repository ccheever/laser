# Lists and constraint spaces

This group implements the three lists rows of the layout API plan. The table names the intended API. See coverage.csv for evidence.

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
| `ChildList<Debug>::fmt` | `la_child_list_debug_fmt` |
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

### src/lanes.rs · lists

| Rust item and public members | K interface |
|---|---|
| `LANE_CHECKPOINT_STRIDE` | `LA_LANE_CHECKPOINT_STRIDE` |
| `LANE_CHUNK_SIZE` | `LA_LANE_CHUNK_SIZE` |
| `LaneItemRecord { start_lane, span, stack_start, outer_stack }` | `LaLaneItemRecord` |
| `LaneItemList` | `LaLaneItemList` |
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

The tests and adapter are scaffolding. Rust retains the rest of the crate.
