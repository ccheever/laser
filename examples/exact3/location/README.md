# Exact Location in Laser K

Experimental port from Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The shipping crate stays unchanged. The coverage ledger records the evidence for each source file.
The adapter is a test build in scratch.

## Interface and ownership

Names in a row correspond in order. K uses the loc_ prefix. The crate root
and url module re-export these operations. The two canonical functions are distinct.
The trial module is private to tests. The host supplies input bytes and lends
capacity for one synchronous request. K allocates text, maps and tree nodes
within that loan, validates before publication and releases temporary storage
when the request ends. Only a successful result or an explicit refusal is
published. Discard the entire loan on a trap. Open callbacks suspend the call and consume ordered replies.

| Rust type or operation | K counterpart | Owner |
|---|---|---|
| MAX_DEPTH, MAX_NODES, SAFE_INT_MAX, SAFE_INT_MIN | LOC_DEPTH, LOC_NODES, LOC_SAFE and its negative | constants |
| Reason (Table, Syntax, Escape, Utf8, UnknownRoute, UnknownParameter, Duplicate, Missing, Type, Placement, Limit) | loc_reason, loc_reason_id, codes 1 to 11 in declaration order | K refusal codec |
| Reason's derived serde Serialize / Deserialize | loc_reason_serialize, loc_reason_from_name (text and bytes), loc_reason_from_index, loc_reason_from_signed in serde.lsrk, interface ops 93 to 97 | K serde codec: names, indices and serde's refusal messages; the adapter's impls convert the reply |
| Refusal {reason,detail,fix}, Display, Error | loc_refuse, loc_display | first failure in request |
| Kind, Parameter (Text, Uint, SafeUint, SafeInt, Bool, Enum), Param {name,kind,required} | tagged loc_param definitions and map entries | table owns definitions, destination owns typed values |
| Place (Main, Context, Outlet), Presentation (Column, Modal, ModalOnPhone), Route {name,pattern,params,places,contexts,default_context,outlets,parent,presentation} | loc_route with placement, context, outlet and parent links | K table |
| Destination::route, params | loc_route_of, loc_params | read-only destination |
| Location::destination, context, outlets, fragment | node handle, loc_context, loc_outlets, loc_fragment | read-only tree |
| Location::with_fragment, without_fragment, same_identity | loc_with_fragment, loc_without_fragment, loc_same_identity | value owns encoded fragment, identity excludes fragments |
| VisitHistory {visits} | loc_visits list | calling K session |
| StaticPages::new, PathPattern {name,pattern,params}, check_path_patterns | loc_page_insert, loc_pattern, loc_index_patterns | table owns sorted domains and index |
| Routes::new, with_static_pages, observed, observed_with_static_pages, path_visits | loc_check_table with pages and observation options, loc_path_visits | checked table and its counters |
| Routes::rows, row, destination, location, validate | loc_rows, loc_row, loc_destination, loc_location, loc_validate | table constructs checked tree |
| Spelling::name, extra_forms, read, write, parse, encode, Query, Wire {path,query,context,outlets} | loc_name, loc_extra_forms, loc_read, loc_write, loc_parse, loc_url with codec selector or loc_reply | K codec owns ordered maps and traversal |
| web_entry_query, Routes::unmatched_url, open, open_with_fragment, url, url_with_fragment | loc_web_entry_query, loc_unmatched_url, loc_open and loc_url with fragment flag | codec, caller supplies declared names |
| Location::serialize, Routes::restore | loc_serialize, loc_restore | K ELV writer and reader |
| Width (Phone, Wide), Pane {address,stack}, Projection {columns,modals}, active, pop | loc_project with width flag, loc_pane entries, loc_active, loc_pop | projection owns pane stacks |
| Routes::declared_chain, project, cold_back | loc_chain, loc_project, loc_cold_back | K projection |
| Redirect {from_pattern,to_route,param_map,status}, RedirectTable::new, rewrite, resolve, ResolvedRedirect {url,location,redirected,status} | loc_redirect, loc_check_redirects, loc_rewrite, loc_resolve | table owns rules, result owns spelling, status and tree |
| Declared {name,pattern,parent,tab,notfound,pages}, DeclaredParam {route_index,name,kind,required,identity,default_value} | loc_declared and typed parameter rows | declaration builder |
| canonical, canonical_with_fragment, canonical_typed, canonical_resolved, match_route_names, undeclared | loc_canonical with typed, fragment and redirect options, loc_match_route_names, loc_undeclared | K builder and fallback codec |
| WindowPolicy (Current, Reuse, Single, New)::from_u32, as_u32 | loc_policy (normalized u32 is its representation) | pure value |
| canonical_entity_key, canonical_entity_key_for_policy | loc_entity with optional override | K entity filter |
| url::canonical, fragment_of, encode_fragment, location_of, protocol_location_of | loc_url_canonical, loc_fragment_of, loc_encode_fragment, loc_location_of, loc_protocol | URL writer |
| encode_uri_component, encode_route_segment, fragment_id, decode_url, search_param_url | loc_component, loc_segment, loc_fragment_id, loc_decode, loc_search | URL writer |

Rust in oracle/ is test scaffolding only. The build joins K files
in dependency order so private representation can stay local.

## Verification

Use Bash with Laser, its Lean checker, clang, ar, Node.js, Python 3 and
Rust 1.100.1. Cargo needs the pinned workspace's dependencies cached
offline. Export `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and
`CARGO_TARGET_DIR`. The full check also takes `RUST_TREE` pointing at the
Exact3 workspace and reads the compiler revision from `K_PIN`
with `$KPORT/compiler-pin` as a fallback. On macOS, when `SDKROOT` is unset
the script asks `pkgutil` for the Command Line Tools macOS 26 SDK, because
the pinned linker cannot read the stubs of a newer default SDK. Set
`SDKROOT` yourself to override it. Homebrew clang reads a per-target
configuration file whose `-isysroot` overrides `SDKROOT`; when `clang` on
`PATH` is Homebrew's, the script puts a wrapper first on `PATH` that skips
that file and passes `SDKROOT` for every non-Wasm compile. The full check also needs
`../base/refresh.py` and the base snapshots beside this directory. It
fails without them.

From this directory run `bash check.sh`. The script also accepts invocation
by path from another directory. The `build` mode needs only the K sources,
the C replay driver and the native toolchain. No Rust tree or Cargo command
is needed for that mode. The `bench` mode is the optional single workload.

The default check runs these steps in order.

1. Compare `vendor/base` with the newest base snapshot.
2. Run the Rust reference suites in release and debug.
3. Record Rust answers as vectors and check the committed subset.
4. Build native and Wasm with Lean. Replay every vector on optimized
   native, forced ASan/UBSan and Node Wasm, then the large-loan retries.
5. Run the K tests on three arms and the native ABI probe.
6. Run the two generators against Rust (below).
7. Run the generated three-arm batches and the named Wasm mutations.
8. Run the original Rust suites through the scratch adapter.
9. Run `oracle/adapter/skip_k.sh`. It swaps in a binding that never
   calls K and requires the same suites, and the adapter's Reason serde
   test, to fail.

Outputs go under `$CARGO_TARGET_DIR/location-check`. The summary goes to
`evidence.json` in this directory, including results on a failed gate.
`oracle/rust.py` links the oracle programs from the artifact paths in
`cargo build --message-format=json`. It does not assume a
`target/<profile>/deps` directory.

### Generated comparison

The three generators link the unchanged Rust crate and the native K
library. They are seeded, so every run draws the same cases. Each compares
the result bytes, or the reason, detail and fix of a refusal, or serde's
message. On a difference it prints the first mismatches with the whole
input and the check fails. Together they take about seven minutes on an
idle machine.

| Command in `check.sh` | Seed | Cases |
|---|---|---|
| `fuzz_declared 9000000` | `0x4c4f434154494f4e` | A million for each of nine declared and entity entry points, on generated route tables. 60% of the tables are unrestricted. |
| `fuzz_model 1000000` | `0x4d4f44454c5f4b31` | A million for each of Routes::new, with_static_pages, observed with path_visits, check_path_patterns, destination, location and validate on generated typed tables, destinations and trees, and for Reason deserialized from text, bytes, u64 and i64, with all 11 serializations. |
| `fuzz_url 11000000 2000000 13000000` | `0x55524c5f46555a5a` | A million for each of the eleven URL functions, a million each for `Query::read` and the stored-tree reader, and a million for each of thirteen typed-table calls. |

The thirteen typed-table calls of `fuzz_url` use four fixed tables with
generated URLs, stored bytes and redirect rules. `fuzz_model` generates the
tables themselves: names, patterns, typed and enum parameters, places,
contexts, default contexts, outlets, parents, presentations and static
pages, half of them drawn only from well-formed tokens and some bent toward
acceptance so the later checks are reached. It builds values on two
accepted tables and validates them on both, and nests one row in its own
outlets until it passes 8 levels or 64 destinations. `fuzz_model` links
the unmodified crate source built with debug assertions (so `observed` and
`path_visits` exist) and with unwinding, so a Rust panic is counted and
K's answer recorded instead of compared. It fails when any entry point
lacks either an answer or a refusal. Calls that take a callback, the
alternative spellings and the measurement traces remain fixed and
harvested vectors only. BLOCKERS.md lists them.

Allow tens of minutes on a busy shared host. See research.md for the
measured runtime and compiler pin. The URL batches use two
workers and overlap mutation and integration checks. Each test checks up
to eight complete records, with a one-based vector number on failure.
The evidence counts passed functions separately from unique vector IDs.
`bash check.sh all` attempts the additional Pilot cases subject to the
large-input limits in research.md. The default leaves those cases at the
rung supported by the checks it actually ran.

### Mutation replay

The check regenerates the full corpus from the pinned Rust source. It also
compares the decompressed bytes of `oracle/mutation-vectors.gz` with a
deterministic selection from that harvest. The selection includes the
declared-table matrix, the new restore and projection records, direct value
calls, and examples of every required audit refusal. The check fails if
any required fix text is absent. After intentionally updating the harvest,
run `S="$CARGO_TARGET_DIR/location-check" python3 oracle/corpus.py write`
to regenerate the committed subset.

To reproduce a file sweep, set `TMPDIR` to a scratch directory, then run
the following from this directory with the pinned compiler environment.
Replace the filename for each implementation in `modules`. The runner
builds the mutated copy with Lean, checks short loans and private fault
injections from oracle/sweep-probes.lsrk, calls every K test through its
native ABI and compares the committed records. It needs no Rust tree.

```sh
kmutate declared.lsrk --root . --run 'python3 oracle/sweep.py' --out "$TMPDIR/declared.tsv"
```

The recorded sweep added `--jobs 2 --max 40 --seed 1`, which samples up
to 40 changes per file. Its refusals can include traps, failed builds and
a 15-second replay timeout. The separate Wasm mutations in `check.sh`
require a successful build and an answer mismatch.

`mutation-sweep.tsv` has one row per file. `seeded` is the number of
changes tried. `round2_first_survivors` and `round3_first_survivors`
count the changes that passed when each round's sweep first ran.
`final_refused` and `final_survivors` are the current result.
`round4_first_survivors` counts the first round-four sweep of the six
files edited at compiler 3214567e (serde, interface, model, restore,
table, url); `compiler` names the compiler of each file's recorded
result. Files unchanged since 91ed8193 keep that sweep. Tests added
after a file's sweep can only refuse more changes.
`mutation-survivors.tsv` gives the reason for each remaining survivor.

## Calling the library

The manifest `modules` sets the fixed declaration order and includes the
test modules tests.lsrk and oracle/guards.lsrk. The build
appends the comparator in oracle/replay.lsrk.
The exported calls use u32 operation and handle values and a mutable u32
slice. Supply at least 32 words. A loan smaller than that returns zero
without a header. A fresh call reinitializes the header and invalidates all
prior handles. Internally a span has its length followed by one word per byte
or child. A list has head, tail and count. Entries link to the next entry
and carry a key, value and tag. Zero denotes absence. A present empty string
has a nonzero handle. Never retain handles across calls.

Read word 1 first. A nonzero value discards the call and allows retry with
more storage. On a trap discard everything. Word 0 is words used, not the
capacity required after exhaustion. Word 2 carries the first refusal in
Reason order starting at one, with detail and fix at 3 and 4. Word 8 holds
the redirect status, 19 the opened nodes, and 21 and 22 the two visit counts.
The callback request kind and argument are at 27 and 28. If a callback is
pending, supply the next reply and re-enter with the same inputs and the
entire reply prefix. The K traversal replays the prefix internally. The host
dispatches only the first unanswered request. A callback refusal ends the
operation. Publish a successful result only when capacity, refusal and
pending request are clear. The caller releases the loan.

| Call or selector | Result |
|---|---|
| loc_policy and loc_stack | Normalized policy and borrowed pane action respectively |
| loc_run 0–10 | URL canonical, fragment, encoded fragment, location, protocol, component, segment, fragment ID, decode, form decode, search |
| 11–14 | Validate routes, filter a web query, open and re-encode with strict or fragment-aware parsing |
| 15–18 | Serialize, restore to URL, reserialize, identity round trip |
| 19–22 | Phone and wide projection traces, then phone and wide cold Back |
| 23–24 | Resolved or rewritten URL and status |
| 25–30 | Legacy canonical, table check, fragment and strict typed canonical, name batch, unmatched URL |
| 31 and 33–36 | Entity key using declared policy or one of the four overrides |
| 40–42, 63 and 90–92 | Alternate spelling round trips, Query and alternate encodes from Query |
| 43–49 | Owner lifetime, retained owner, identity, catalogue, observed and ordinary visit traces, refusal display |
| loc_call 0–49 | Forward to loc_run |
| loc_call 50–59 | Read hook, web filter, rewrite hook, strict open, fragment open, restore, destination, location, identity, chain |
| 60–66 | Serialize a value, strict URL, fragment URL, validate, write hook, path patterns, routes |
| 67–74 | Read and write Wire, split and join query, decode and encode destination, escape and unescape |
| 75–79 | Redirect construction and resolution, route index, undeclared refusal, identifier |
| 80–84 | Phone and wide projections, phone and wide cold Back, sorted static pages |

The ordinary configuration is a newline-separated list of pipe-separated
name, pattern, parameter definitions, placements, contexts, implied context,
outlets, parent, presentation, pages, flags and policy. Missing tail fields
are empty. Parameters carry name, tag, required, variants, identity and
optional default separated by colons. Definitions are comma-separated.
Values use percent escapes. Adapter metadata uses a leading tilde before
escaped fields. A plus starts a finite page set. A line beginning with
`!|` supplies the declared parameter and query lists. A line beginning
with `>|` supplies source pattern, target name, parameter map and status.
See oracle/adapter/bridge.rs for typed input frames and handle conversions.
Text at the public boundary uses checked UTF-8 byte slices. Binary value
frames use little-endian u64 lengths. K owns ELV version selection, all
domain validation, tree traversal, shape projections and hash buckets.

## Ownership and accounting

The adapter builds the generated ABI in a separate library and makes a
portable copy of the Rust workspace under the build directory. It substitutes forwarding
bodies, preserving the original tests and the dependent's sources. Rust
loans storage, converts BTreeMap, String, enum and borrowed reference layouts,
interns static fix strings and dispatches caller hooks. It keeps Rust const
policy methods, the Clone, Debug and comparison derives, the trial
fixtures, assertions and Markdown renderer. Reason's serde impls only
convert K's reply. Callers of the adapter should expect table reconstruction and
copies. The host adapter is for std-enabled tests. It is not a production
drop-in for the no_std configuration.

All ten files under `src/trial/` are test code. Four have K algorithm
counterparts. The other six contain fixtures, generators, reports or tests
and stay in the Rust oracle. Together with the other three test files that
gives nine replayed files. The nine production modules cover 3,553 source
lines and all nine are complete. The ledger counts newline
characters, matching `wc -l` at the pin.

The adapter applies K stack actions to Rust vectors and uses a K row
index to borrow the corresponding Rust row. Custom trial spellings remain
caller callbacks in the integrated suites. The three alternate K spellings
have separate differential vectors. The URL and redirect bodies at rung 3
call K at runtime. No integrated claim is made for the const Rust methods,
trial implementations, report renderers or Rust-owned layouts.

Scaffolding counts exclude generated bindings, vectors, the temporary
overlay, the vendored base library and the compressed vector subset. The
oracle has 7,028 lines, the adapter has 890 and check.sh has 110.
