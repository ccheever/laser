# exact-route in Laser K

Experimental K port of Exact3 fa6a2bcc. Shipping Rust stays in place.
See [coverage](coverage.csv) and the
[run record](evidence.json) for the independent integration and differential results.

## Interface and ownership

The portable entry point is route_run. It accepts UTF-8 JSON, workspace and output
loans. K allocates values by offset in a per-call region, checks text, and owns
all intermediate and retained state through the last operation in the request.
Callers own the backing bytes, publish only successful output, and may reclaim
all loans immediately on return. An operation returning a refusal publishes
the original router with its message. A capacity failure or trap discards the
unpublished call. The host supplies storage and owns the returned bytes. K chooses the layout,
allocates from the loan and spends ids. No ambient state or host URL service
is needed.

| Rust item | K counterpart and state owner |
|---|---|
| loc re-export, canonical, location_of, fragment_of, fragment_id, protocol_location_of, encode_uri_component, search_param, internal decode | Local location.lsrk URL operations over region strings. Only the exact-location surface used by route is in scope. |
| Params new, default, get, index, insert, len, is_empty, iter, From, FromIterator | Sorted region map with last-write wins, ordered pairs and binary search. K owns keys and values. |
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

## Call protocol

Use the generated ABI with disjoint input, destination and workspace slices.
The input is a typed request encoded as UTF-8 JSON. The caller supplies the
record shapes in the table above, a recognized operation and valid enum tags.
K checks text, JSON syntax, nesting (128), unsigned integers, route invariants
and capacity. This interface assumes a typed caller. It is not a general
schema validator for arbitrary JSON. Lengths and indices fit u32. Visit ids
and next use u64. The return is the number of output bytes. Zero means no
publication. A short loan can be retried with fresh, larger storage.

For example, pass this request to route_run.

```json
{"op":"run","table":{"routes":[{"name":"home","pattern":"/","parent":null,"tab":true,"notfound":false}]},"steps":[{"verb":"launch","arg":"/"},{"verb":"push","arg":"/missing"}]}
```

The result holds a pair of router and optional refusal after each step. Supply
an optional router to resume. A step can also take queries, presentations
and width. The Rust oracle in [reference.rs](oracle/reference.rs) names the
other operations. [projection.rs](oracle/projection.rs) gives the tuple layouts.
The public scalar functions in geometry.lsrk implement hinge admission,
width class, representative width and split opening.

For repeated reads issue publish with table and checked, indexed or
pattern_index, as in [the adapter](oracle/adapter/lib.rs). After a successful
publication, retain the private live prefix of the u32 workspace through
offset h[4] exclusive. Pass a fresh copy with additional free space to
route_again for each lookup or launch. Never accept a caller-forged image.
The table handle at h[6] is internal. Words 7 and 8 carry visit and check
deltas. Releasing the last image releases all table storage.

## Reproduce

Use the supplied macOS lane environment, its pinned compiler, SDK and
offline Cargo registry. Run from this directory.

```bash
source "$LANE_ROOT/lane-env.sh"
bash check.sh
bash check.sh bench
```

The first command after setup rebuilds the Rust reference, generates vectors,
checks K, runs mutations and integration, then writes evidence.json. Each
step must succeed. The separate bench mode measures corpus-navigation.
The compressed Rust pairs in oracle/vectors.jsonl.gz are checked against
the regenerated stream. Generated bindings, native code, Cargo targets, mutation
builds and the disposable integration workspace live under lane scratch.
oracle/join.sh assembles the K modules in fixed order. Tests for private
invariants are appended only to the replay source.

## Differential coverage

The standard word-based K library runs every original input under optimized
native, forced ASan/UBSan and Wasm32. The CLI also runs 30 representative
vectors and four K tests under laser test. For exhaustive replay, a Rust
driver lends slices to the unmodified Pilot interpreter linked from the
pinned compiler sources. It checks every response byte. Its four workers
share only the verified module and immutable input data.

The interpreter copies each slice at every call. oracle/pack.py expands
workspace loads and stores to four little-endian byte accesses per word.
All application decisions come from the joined K sources. Both native arms
also compile and run this same packed K, with the full corpus plus all
extra pieces. The adapter uses the ordinary word-based library.

For each 4,096-deep case, oracle/pieces.py partitions the shared prefix
into 512 consecutive groups of eight segments. Each group keeps both
terminal paths. Rust supplies every group answer. The harness checks the
aggregate node visits and the original match order. The protocol and
search tests use a one-byte nonempty query payload in Pilot. Both native
arms retain all 16,384 payload bytes. The three 200-screen inputs run
unchanged with 100 million Pilot fuel units each. All other calls have
five million units. The evidence writer checks the complete set of
vector and piece identifiers, including duplicate inputs.

## Rust integration

The adapter preserves the Rust data types, derived traits, serde glue, error
formatting, borrow lifetimes, debug atomic aggregation and loc namespace.
The location namespace beyond route's own calls belongs to exact-location.
Rust converts geometry and presentation tags, owns callback invocation and
copies loan results into Rust values. Geometry constructors that call K
are runtime functions. This experiment covers the tested std interface,
without claiming const evaluation, no_std, arbitrary serde formats, Rust
Debug spelling or timing of individual visit callbacks. All routing, URL,
validation, index, projection and navigation decisions run in K.
The support_router plan builder, slot stores and runner stay in the original
Rust integration test. The adapter leaves those tests and the dependent
unchanged. It installs the original inline test tails beside forwarding
functions in a scratch copy and removes the original router body.

Scaffolding excluded from coverage comprises 1,352 lines directly in oracle/
(392 Rust) and 550 under oracle/adapter/ (500 Rust), counted with wc -l.
Generated code and the copied original types and tests are excluded.
