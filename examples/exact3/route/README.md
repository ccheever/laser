# exact-route in Laser K

Experimental K port of Exact3 fa6a2bcc. Shipping Rust stays in place.
See [coverage](coverage.csv) and the
[run record](evidence.json) for the integration and differential results. The [audit response](AUDIT-RESPONSE.md) records the corrections and remaining limits.

For checked table loans, declaration and parameter IDs and repeated
web lookups, see [the shared K interfaces](EXPORTS.md). Run
`bash oracle/shared.sh` for the typed builder and sibling import tests.
The shared check also seeds five faults in publication and ID lookup.
It requires a failure in the corresponding K test for each fault.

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
and capacity. A typed caller must provide required fields. The numeric
grammar accepts decimal unsigned integers only, excluding floats and exponents. Lengths and indices fit u32. Visit ids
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
Use `route_table_borrow` to read the table published at h[6]. Words 7 and 8 carry visit and check
deltas. Releasing the last image releases all table storage.

## Capacity

The adapter retries check and checked publication up to 67,108,864 words.
On exhaustion, K writes a route-capacity error into a separate 128-byte
reserve. The adapter returns that CheckError without publishing a table.
The zero row is a sentinel for exhaustion of the whole workspace.

On the six-digit parent chain in `oracle/adapter/capacity.rs`, K-backed
`Table::check` succeeds at 218,303 rows and first returns `route-capacity`
at **218,304 rows**. Rust would accept this table under its validation
rules and has no fixed workspace limit. The probe measures only K at these
sizes, so Rust acceptance is inferred. The boundary varies with input shape.

The adapter also preserves the input router on a refused transition. Infallible Rust
signatures still require enough host storage and a representable ABI loan.
A trap or malformed ABI response is a harness error.

## Reproduce

Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.
For the differential run also set RUST_TREE to the pinned Exact3 root
and RUSTUP_TOOLCHAIN to its rust-toolchain.toml channel. Set K_PIN or
LASER_PIN to the compiler commit. If neither is set, the check reads
COMPILER_PIN_FILE or $KPORT/compiler-pin. The Laser git tree must contain
that commit. LASER_TREE may point to a separate checkout.
The Pilot driver builds an archive of the pinned compiler in scratch.
Cargo runs offline and locked. The harness uses Bash, Python 3, Node,
Clang and llvm-ar. CC, AR, LASER_WASM_CC and SDKROOT override discovery.

```bash
bash oracle/build.sh
bash check.sh
bash check.sh bench
bash oracle/km-all.sh
```

Only the first command is needed to build K. It does not read Rust source.
The second runs the differential checks, 62 route mutations, five shared
interface mutations and integration tests. It writes evidence.json under CARGO_TARGET_DIR/route-check. Compare
that file with the checked-in run record. ROUTE_WORK selects a separate
output directory. The third prints the corpus-navigation samples.

**The 560-edit sweep runs outside `check.sh`.** With `kmutate` on PATH,
run `bash oracle/km-all.sh` to seed 40 edits in each of 14 files. The
script records logs under km/ in the output directory and compares
surviving edits with [the ledger](mutation-survivors.tsv).

The compiler-generated bindings and the integration copy stay in scratch.
The harness checks the compressed input and answer stream in
oracle/vectors.jsonl.gz against a fresh run of the unmodified Rust library.

## Differential coverage

The word-based K library runs every original input under optimized native,
forced ASan/UBSan and Wasm32. The CLI runs 62 distinct vectors covering
all 33 operations plus 16 K tests under laser test. The two batches repeat
the K tests. Only the 62 vectors count toward three_arm_vectors.
The separate packed replay uses a Rust driver that lends slices to the
unmodified pinned Pilot interpreter. It checks every response byte.
PILOT_THREADS can reduce the default four workers.

The interpreter copies each slice at every call. oracle/pack.py expands
workspace loads and stores to four little-endian byte accesses per word.
The build checks the expanded source byte for byte against the two
committed files in oracle/packed/. Both native arms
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
Rust supplies Params length, emptiness and iteration for borrowed views.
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

Scaffolding excluded from coverage totals 1,923 lines directly in oracle/
(500 Rust) and 623 in oracle/adapter/ (569 Rust), using wc -l. The two
generated packed K files add 2,685 lines. The copied original types and
tests are excluded.
