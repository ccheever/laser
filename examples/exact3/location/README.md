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
| Reason (Table, Syntax, Escape, Utf8, UnknownRoute, UnknownParameter, Duplicate, Missing, Type, Placement, Limit), serde Serialize / Deserialize | loc_reason, loc_reason_id, ordered unit variant names and indices | K refusal codec |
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

Run `source /Users/ccheever/k-port/lanes/location/lane-env.sh` and
`bash check.sh` from this directory. The script uses the installed 26.5 SDK
for the native test linker. Rust's pinned toolchain links its own LTO objects.

## Verification

From a clean lane checkout with the pinned tools and offline Cargo registry,
run the following in this directory. The second command is the optional,
single paired workload.

```sh
source /Users/ccheever/k-port/lanes/location/lane-env.sh
bash check.sh
bash check.sh bench
```

The first command after sourcing runs the reference tests, harvests vectors,
builds native and freestanding Wasm with Lean, replays the full file on
optimized C, forced-check ASan/UBSan and Node Wasm, runs the original K
tests and generated three-arm batches, checks K mutations, and runs the
adapter. It writes evidence.json even on failure. The complete URL batches
can take several minutes. Use `bash check.sh all` to attempt every vector
under Pilot too. That mode encounters the large-input limits in research.md.
The default makes no claim of full Pilot coverage.

## Calling the library

The manifest `modules` sets the fixed declaration order. Only the comparator
in oracle/replay.lsrk is test instrumentation added at the end of the join.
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

The adapter builds the generated ABI in a separate library and makes an
APFS copy of the Rust workspace under scratch. It substitutes forwarding
bodies, preserving the original tests and the dependent's sources. Rust
loans storage, converts BTreeMap, String, enum and borrowed reference layouts,
interns static fix strings and dispatches caller hooks. It keeps Rust const
policy methods, derive glue, the trial fixtures, assertions and Markdown
renderer. Callers of the adapter should expect table reconstruction and
copies. The host adapter is for std-enabled tests. It is not a production
drop-in for the no_std configuration.

The brief's kind column remains unchanged. Five src rows under the
test-only trial module contain fixture generation, checks or report rendering.
Their status is replayed alongside the four test rows, following STEER.md.
They are excluded from K implementation totals. The four trial files with
K algorithms are accounted separately. The independent Rust trial code
also runs in integration. The candidate implementations themselves have
direct K differential evidence.

Scaffolding counts exclude the generated bindings, vectors, overlay and
vendored base library. The oracle has 1,886 lines, the adapter has 584 and check.sh has 39.
