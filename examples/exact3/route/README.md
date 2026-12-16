# exact-route in Laser K

Experimental K port of Exact3 fa6a2bcc. Shipping Rust stays in place.
See [coverage](coverage.csv) and the
[run record](evidence.json) for the integration and differential results. The [audit response](AUDIT-RESPONSE.md) records the corrections and remaining limits.

For checked table loans, declaration and parameter IDs and repeated
web lookups, see [the shared K interfaces](EXPORTS.md). Run
`bash oracle/shared.sh` for the typed builder and sibling import tests.
The shared check also seeds seven faults in publication and ID lookup.
It requires a failure in the corresponding K test for each fault.

For retained Android scenes and Apple output, see the
[settled column interface](EXPORTS.md#settled-columns-for-apple-and-coreengine).
`bash oracle/columns.sh` checks both importers and the Rust projection
vectors. `bash oracle/column-guards.sh` uses that build to exercise refusal
and exact-capacity boundaries. Both run under `check.sh`. With sibling
sources available, `bash oracle/mobile.sh` also tests the Android codec,
CoreEngine fallback and projection handoff, and Apple output in scratch.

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
| Clone, Debug, equality, Serialize, Deserialize on value types | K copies and compares values and parses the route wire format. Rust implements generic serde traits and derived Debug for the public records. This is the partial lib.rs row. |
| Table::check, param_names, tab_names, matches, matches_pattern, path, chain, encode_route_segment | K table validation, ordered name lists, match with optional fallback, formatting and chain synthesis. |
| Table::pattern_indices, pattern_index, PatternIndex::lookup, fallback | K index owns pattern prefixes, terminal rows and first fallback. Lookup owns temporary traversal state. |
| CheckedTable::new, observed, deref, launch, matches, matches_pattern, index_named, TableWork::counts | K publication holds the checked declaration, optional index and per-publication check and visit counters. |
| Router::launch, launch_rooted, root, open, reset, select, push, replace, replace_entity, back, go, dismiss_group, dismiss | K transition builds a candidate and owns id spending. Commit only on success. |
| stack, top, depth, params, validate_restored | K selected-stack reads and restore checks borrow router values. |
| StackPresentation (Push, Sheet, FullScreen, ModalOnCompact), WidthClass (Compact, Regular), PLACEHOLDER_VISIT_BIT | K numeric tags in declaration order and u64 high bit. |
| HingeRect, ViewportGeometry::default, new, with_hinge, with_separating_hinge, width_class, from_width_class, COMPACT_MAX_PX | K geometry values, route_hinge normalization and 600 px breakpoint. |
| ColumnRect, compute_column_rects | K derives up to three outlet-local rectangles including visibility. shared/settled.lsrk lends them in provider order. shared/columns.lsrk retains the scene in caller storage. |
| SplitSpec::is_open, ProjectedVisit, project_stacks, project_stacks_for_width, project_stacks_for_viewport | K projection owns per-tab column and modal cursors and ordered visit rows. |
| ActiveSplitLayout, active_split_layout | K computes active range, columns and optional placeholder from projection and splits. |

## Call protocol

Use the generated ABI with disjoint input, destination and workspace slices.
The input is a typed request encoded as UTF-8 JSON. The caller supplies the
record shapes in the table above, a recognized operation and valid enum tags.
K checks text, JSON syntax, reader nesting (127 open containers), unsigned integers, route invariants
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

The adapter retries a short workspace with a fresh loan. Doubling saturates
at the ABI limit of 4,294,967,295 words, including the last increment from
a power of two. The 67,108,864-word cap now applies only to the starting
estimate. A failed allocation or an unrepresentable loan still prevents
publication. Fallible callers get a K-written `route-capacity` error or
refusal. A refused transition preserves the input router. Infallible
signatures require a representable loan and available host memory.

The regression test checks six-digit parent chains at 218,303 and 218,304
rows. It publishes the larger one without a launch trie and looks up the
last name in the sorted index. Both checks succeed. These large cases run
only on K. Rust acceptance follows from the rules, since running the
quadratic Rust checker at this size would take days. A single field or
request above the u32 slice range cannot be streamed by this adapter.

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
The second runs the differential and integration checks and verifies the
recorded mutation results. It writes evidence.json under
CARGO_TARGET_DIR/route-check. ROUTE_WORK selects a separate output
directory. The third prints the corpus-navigation samples.

The fourth uses `kmutate` on PATH, two jobs and 40 edits per file. The
default files are runner, codec, table and shared/route_table. Pass just
the changed stems to limit a new run. The fast step uses the fixed Rust
answers or the shared interface tests. The full step adds private tests
and replays all answers. Of 160 edits, 143 failed these stages. Two more
three-arm tests caught nine of the remaining edits. The [ledger](mutation-survivors.tsv)
explains the eight equivalent edits and keeps earlier explanations for
other files. The first-round 560 edits are historical only.

`check.sh` verifies the [manifest](oracle/sweeps/manifest.json) against the
compiler pin, K sources, every vendored file, test sources, harness scripts,
vectors, result tables and ledger. This includes the 65 named route faults
and seven shared faults. The normal check does not reseed these changes.
For a fresh record, use the same environment as the check, with S set to
its output directory. Copy newly swept TSVs from S/km to oracle/sweeps.
Run `python3 oracle/followup.py` and save its output in S/follow.log and
oracle/sweeps/followup.txt. Review each new survivor before recording it.
Rebuild the named logs with `python3 oracle/mutate.py` and
`bash oracle/shared.sh` after producing the replay data. Save S/mutations.log
as named.txt and the mutation lines at the end of S/shared.log as shared.txt.
Use `python3 oracle/km-report.py --record` only after checking the logs.
The verifier rejects a change to any recorded input.

The separate [column sweep](oracle/column-sweeps/manifest.json) covers the
two optional mobile modules. Run `bash oracle/columns-sweep.sh columns settled`
and copy both result tables from S/columns-km to oracle/column-sweeps.
With the Bash environment from oracle/env.sh and a passing columns build,
run `python3 oracle/column-followup.py`. It reconstructs the exact edits
by seed, including repeated operators on one line. Each changed function
has its own name in the test module. The unchanged guards must pass and
each changed version must fail its guard on all three arms. Save stdout
as followup.txt in both directories. Review the separate
[ledger](oracle/column-sweeps/mutation-survivors.tsv) before running
`python3 oracle/column-report.py --record`. The normal check verifies
both manifests without running the mutation tools.

The compiler-generated bindings and the integration copy stay in scratch.
The harness checks the compressed input and answer stream in
oracle/vectors.jsonl.gz against a fresh run of the unmodified Rust library.

## Differential coverage

The word-based K library runs every original input under optimized native,
forced ASan/UBSan and Wasm32. The CLI runs 74 distinct vectors covering
all 33 operations plus 17 K tests under laser test. Three batches repeat
the K tests. Only the 74 vectors count toward three_arm_vectors.

A seeded native generator compares one million inputs apiece for eight URL
operations and five table operations. It also feeds one million envelopes
to each of route_run and route_again, comparing refusals against serde_json
and successful lookups against a stock PatternIndex. The grammar includes
all byte values, surrogate and UTF-8 errors, controls, percent escapes,
empty segments, long paths, nesting boundaries and invalid declarations.
The comparison covers the unsigned wire grammar described above.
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

The forwarding check enumerates 56 computing entries from the adapter.
It compares a stock Rust transcript with the same calls through generated
K bindings. Each simulated early return supplies the same observed answer
without entering K. The canonical substitution calls exact_location
directly. A separate metadata build per entry calls K and returns the
fixture answer. A source digest of the reviewed forwarding bodies rejects
these edits. This last guard detects source changes, including harmless
ones. It does not prove general data dependence.

Scaffolding excluded from coverage totals 2,813 lines directly in oracle/
(674 Rust), 77 K in oracle/mobile/ and 905 in oracle/adapter/ (694 Rust),
using wc -l and excluding
the compressed corpus and sweep records. The two generated packed K files
add 2,689 lines. The copied original types and tests are excluded.
