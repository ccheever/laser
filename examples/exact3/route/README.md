# exact-route in Laser K

Experimental interface for Exact3 fa6a2bcc. See coverage.csv for implementation status.
Rust stays in production. The Rust program in oracle/ is a comparison harness only.

## Interface and ownership

The portable entry point is route_run. It accepts UTF-8 JSON, workspace and output
loans. K allocates values by offset in a per-call region, checks text, and owns
all intermediate and retained state through the last operation in the request.
Callers own the backing bytes, publish only successful output, and may reclaim
all loans immediately on return. An operation returning a refusal publishes
the original router with its message. A capacity failure or trap discards the
unpublished call. No persistent host table, id generator or host URL library.

| Rust item | K counterpart and state owner |
|---|---|
| loc re-export, canonical, location_of, fragment_of, fragment_id, protocol_location_of, encode_uri_component, search_param, internal decode | Local location.lsrk URL operations over region strings. Only the exact-location surface used by route is in scope. |
| Params new, default, get, index, insert, len, is_empty, iter, From, FromIterator | Sorted region map with last-write wins, ordered links and lookup. K owns keys and values. |
| Route, Table | Table object owns routes in match order with name, pattern, optional parent, tab, notfound and optional allowed_values. |
| Match, Destination, Entry, Entry::location | K match owns name and params. Destination adds url and tab. Entry adds id and optional fragment. Location joins url and fragment. |
| Tab, Router, default | K router owns selected tab, declaration-ordered tabs with root-first stacks, and next u64. |
| CheckError, PathError, Refusal, Display, Error | K errors carry message, with code on static/path errors and row on check errors. |
| Clone, Debug, equality, Serialize, Deserialize on value types | K value copies, comparisons and JSON codec. JSON is the portable diagnostic and data representation. |
| Table::check, param_names, tab_names, matches, matches_pattern, path, chain, encode_route_segment | K table validation, ordered name lists, match with optional fallback, formatting and chain synthesis. |
| Table::pattern_indices, pattern_index, PatternIndex::lookup, fallback | K index owns pattern prefixes, terminal rows and first fallback. Lookup owns temporary traversal state. |
| CheckedTable::new, observed, deref, launch, matches, matches_pattern, index_named, TableWork::counts | K publication holds the checked declaration, optional index and per-publication check and visit counters. |
| Router::launch, launch_rooted, root, open, reset, select, push, replace, replace_entity, back, go, dismiss_group, dismiss | K transition builds a candidate and owns id spending. Commit only on success. |
| stack, top, depth, params, validate_restored | K selected-stack reads and restore checks borrow router values. |
| StackPresentation (Push, Sheet, FullScreen, ModalOnCompact), WidthClass (Compact, Regular), PLACEHOLDER_VISIT_BIT | K numeric tags in declaration order and u64 high bit. |
| HingeRect, ViewportGeometry::default, new, with_hinge, with_separating_hinge, width_class, from_width_class, COMPACT_MAX_PX | K geometry values, route_hinge normalization and 600 px breakpoint. |
| ColumnRect, compute_column_rects | K derives up to three outlet-local rectangles including visibility. |
| SplitSpec::is_open, ProjectedVisit, project_stacks, project_stacks_for_width, project_stacks_for_viewport | K projection owns per-tab column and modal cursors and ordered visit rows. |
| ActiveSplitLayout, active_split_layout | K computes active range, columns and optional placeholder from projection and splits. |
| tests/support_router builder, plan | K runner fixture owns slot, action and refusal state. The original VM remains a test oracle. |

## Measurement plan

Measure matched optimized native batches on this machine, alternating order
after warmup, retaining raw elapsed samples, output checks and peak resident
memory. Compare medians and paired spread. No adoption decision from this run.
