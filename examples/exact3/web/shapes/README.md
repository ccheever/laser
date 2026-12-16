# Web shapes

This is a partial experiment under [PLAN](../PLAN.md). Use the shipping
Rust implementation. [Coverage](coverage.csv) and [evidence](evidence.json)
track five source files and three Rust test files. No row claims an
integrated pass.

## Checks

Source the port environment, export RUST_TREE pointing to the pinned
Exact3 checkout and run `./check.sh`. It uses Cargo offline with the
lockfile. It stages isolated copies in CARGO_TARGET_DIR/shapes-work,
traces the assigned cases, checks the committed bytes, exercises native
and Wasm builds, seeds mutations and runs the linked web and
exact-web-routes-check suites. The regression check rejects new failures,
missing control results and different panic sites or first diagnostics.
The separate integration_passed field requires both suites to pass.
Only that stronger result can support rung 3. See [research](research.md)
for the experiment and [handoff](NOTES.md) for dependencies.

| Command | Scope |
|---|---|
| `./check.sh replay` | K alone on committed vectors, including optimized, ASan/UBSan and Pilot |
| `./check.sh generate` | One million seeded documents, byte slices, links, parameter names, instruction lists and activation programs against Rust |
| `./repro/check.sh` | Three probes for unresolved dependencies and a Rust URL control |
| `./check.sh differential` | Fresh Rust traces, exact vector comparison, Lean builds, Wasm, Rust and K bypass checks and joined checks |
| `./check.sh dependencies` | Repeat the generated comparison, byte-for-byte vector harvest, joined checks and 17 assigned linked cases after a sibling change |
| `./check.sh joined` | Assemble using the lead's joiner with chunks, controls, hooks, events, active, bindings, sanitize and Markdown, then compare factory spans and numeric style selection |
| `./check.sh bench` | Nine alternating pairs per workload for declarations, arms and factory definitions plus Rust/Rust controls |
| `./check.sh projection` | One million plan Value comparisons, K and Wasm replay, bypass and mutation checks |
| `./check.sh project-bench` | 400 baked records with the direct and encoded Rust inputs in alternating pairs |
| `python3 -B oracle/wide.py` | Compare a paged 16,385-parameter callback with shipping Rust and a single-buffer Rust writer |
| `./check.sh pages` | Nine pairs of identical library test processes for linked and stock web, including page publication and startup |
| `python3 -B oracle/audit.py` | Validate recorded samples, sweep changed files with seed 41 and two jobs, and test survivors |
| `./check.sh capture` | Explicitly regenerate vectors from Rust and run the differential checks |

## Interface and ownership

The public K dispatch is `web_shapes_emit(op, a, e, t, edit d)`. The
three entry points in PLAN share its validation. Helpers stay in one
module. The caller lends u32 facts, cumulative UTF-8 endpoints beginning
at zero, the byte store and exclusive scratch for one call. K checks
every field separately. A nonnegative count publishes only that prefix.
Discard drafts on -1 capacity, -2 malformed UTF-8 or -3 malformed
framing or opcode. A domain refusal is a successful tagged reply with
the diagnostic text. No arena or borrow survives the call. The census
owns accepted definitions, selectors and window deltas.

| Rust item | K counterpart and current split |
|---|---|
| shapes::Site, level, Shapes, select, site, selected | web_shapes_candidate, web_shapes_property, web_shapes_leaf and web_shapes_effects check the plan projections. web_shapes_read groups siblings and builds the sorted site table in a borrowed arena. web_shapes_plan uses the shared view for child chains and handler arity. web_shapes_in_list walks node and arm ancestry and resolves nested router frames. Rust resolves binding and slot identities |
| Shapes::action, row, text | web_shapes_action, web_shapes_row and web_shapes_text write templates. web_shapes_index owns key search, ID assignment and publication. Rust holds opaque state bytes and the outer text wrapper |
| Shapes::data, runtime | web_shapes_runtime writes runtime and data vectors. web_shapes_record and web_shapes_groups write the JSON. Rust retains the guarded HTML sink and stores the result bytes |
| ViewFunctions, constant, declare, declare_named | web_shapes_constant, web_shapes_declare and web_shapes_named write names, mirrored route constants and declarations. The host applies the requested appends |
| ViewFunctions::callback, compute, read, read_with | web_shapes_reader writes parameters, lexical locals and reader bodies. Rust supplies expression bytes and publishes the declaration |
| ViewFunctions::retained, take | web_shapes_batch chooses whether to request the retained token and drains all declaration bytes. Rust stores the batch and resets the retained flag on transfer |
| environment, inputs, capture | web_shapes_environment, web_shapes_inputs, web_shapes_capture choose and order carriers, dependency lists and captures |
| SCOPE, LEAF, HOST, kept, arguments | web_shapes_kept splits and rewrites kept and region sections. web_shapes_hooks applies ordered unique replacements with the first error. Rust still provides public hook arrays and the arguments selection guard |
| component_factories::dynamic_numeric_style | web_shapes_numeric asks for bytecode and lowering. web_bindings_style supplies the numeric flag. web_shapes_style emits CSS for accepted printers |
| ensure_factory, emit_use_call | web_shapes_definition chooses cache hits and carrier layout. web_shapes_factory_requests orders scope callbacks. web_shapes_site, web_shapes_argument, web_shapes_curry, web_shapes_factory and web_component_factories_emit produce site names, guards, callbacks, definitions and use expressions. Rust forwards external callbacks and applies the requested census changes |
| tests::collect_function_spans | Rust test helper using OXC. The joined probe separately checks web_check_chunk_ratchets with K declarations |
| view-arms::emit | web_shapes_requests decides key, tab, gate and route requests. web_shapes_arms performs inherited-scope checks and writes framed declarations, route selectors, lazy deltas or the diagnostic. Rust forwards callbacks on the requested scope |
| markup::row, Readers, inspect, deferred_refusal, check_baked, is_empty | web_shapes_path, web_shapes_frame, web_markup_row, web_shapes_authored, web_shapes_live, web_shapes_element and web_shapes_refusal select the reader or diagnostic. web_shapes_defer and web_shapes_bake order deferred and live changes. Rust still parses the authored tree, extracts plan facts and stores the maps |
| Bake, prepare, deferred_refusal, content | web_shapes_project reads baked sources and writes positional JSON keys. web_shapes_entries emits key and child pairs and table arrays. web_shapes_index manages the composite (site, source) key and allocates stable handles. Rust retrieves the derive answer and retains the parsed documents |
| source_binding, children, subject, tables, finish | web_shapes_entries and web_shapes_tables write subject names, children and the ordered script. Rust supplies binding facts, selected IDs and activation references |
| markup::Content, content, settled_content | web_shapes_binding and web_shapes_fixed select reader and text outcomes. K Markdown supplies pieces. web_shapes_piece combines flags, atom rejection, reference trimming, link requests and CSS. ct_admit_url_scheme supplies K sanitizer policy. Rust supplies lowering and fixed values and resolves the remaining references, including contact URLs with authorities |
| Content::links_allowed, html, rows | web_shapes_content and web_shapes_metrics format style values, visit links and emit keyed preorder HTML and JS. Rust applies link predicates and records accepted hrefs |

## Baked row projection

Run `./check.sh projection` to isolate the plan Value tests. The default
check includes them and `./check.sh replay` runs both K test files without
Cargo. The projection is a second K module in the same linked web build.
It imports the plan crate's unmodified records.lsrk and values.lsrk in
a separate scratch directory. The older PlanBytes declaration joined
by bindings prevents combining both definitions into one source file.

`web_shapes_project(paths, data, edit d)` accepts the canonical encoding
of the runner's exact_plan::Value. The path array starts with the two
absolute split points for list, source and key indices. Success returns
the byte count of a sequence of S and K frames with four-byte little
endian lengths. E terminates the stream with the exact first diagnostic.
The adapter resolves a Markdown source before reading the next frame,
so a parse error wins over a later failed key projection. Short capacity
returns -1 without publication, invalid plan data -2, bad splits -3
and exhausted internal storage -4.

The focused and full checks run row/linked.rs separately after the
unmodified tests. It constructs a post-specialization plan with two
rows, drives Bake::prepare and checks the keys, content lookup and one
completed projection call. row/linked.py restores the staged source
after the probe.

The linked application still gets the original derive value and keeps
the documents in an append-only vector for the original borrowed
reference API. K owns the composite lookup state. A failed parse never
installs the pending state. The plan crate's reader owns decoding. K owns the
loan lifetime, record projections, list and source checks, key JSON
and ordering. The cache reader enforces a depth limit of 64. Record
this limit when comparing a live value with the encoded view.

## Shared plan and JSON

Operation 66 takes cumulative ends for nodes, regions, arms, bindings,
handlers, actions and baked ordinals, then View and Press discriminants.
The shared plan adapter supplies the tables in that order. Dialog IDs
follow those words. The byte field carries component flags. K validates
ranges and emits candidate triples with the action and argument range.
A missing, extra or non-baked child, a visible child region or a handler
with mismatched arity prevents a request.

Operation 67 calls base_json on the external expression result. X is
a refusal, S a quoted string and V any other canonical value. The inline
path lends 4096 tape words. For a longer token the bridge calls the same
web_shapes_json export with a word per byte. A short tape returns -4.
Operations 68–70 build records, nested groups and property signatures.
An omitted TestId differs from an explicit null. The original Rust test
can inspect a record through a test-only lazy Value. Neither the sorting
key nor the page data depends on that view.

## Wide replies and result use

A K output slice is at most u32::MAX bytes. A factory or arm reply may
exceed it even if no string field does. Operation 72 takes a kind, the
low and high words of a token offset, a page width and kind-specific
counts or request words. The page starts with + if another pull is
needed and . on the last pull. The ordinary bridge pulls 16,384 tokens
at a time. It expands each complete handle before appending the next
page. K supplies the delimiters, action argument numbers, schedule and
application order. The host stores the final String.

A comma list preserves its first two elements and a K-joined tail,
keeping the 0, 1, 2 and larger layout cases distinct. The caller knows
the three scope lengths for arms and the property and action counts
for uses. Operations 46 and 68–70 also accept indirect large fields.
Empty JSON fields stay empty for the omitted-value decisions.

The linked test adapter records a completion at return and another
byte on the first comparison, read or move into an owned result.
Ignoring the returned wrapper leaves only the completion. The check
also selects each vector operation in turn, calls K, drops its reply
and uses the recorded Rust answer. The bytes still agree. Missing
reads make the control fail.

## Vector contract

Each tab-separated row holds the opcode, decimal fact words, decimal
endpoints, input hex, output hex and output byte count. Each nonempty
answer runs one byte short first. Wasm also checks a sentinel after the
loan. The trace records the test case before deduplication. Extra fixtures
run pinned Rust function bodies over controlled dependency responses.
The trace overlay preserves the Rust decisions under comparison. It
adds observations and supplementary tests to a scratch copy, so it is
distinct from the uninstrumented stock controls.

| Opcode | Input and reply |
|---|---|
| 1 | Body count and two strings to name and declaration |
| 2–5 | Constant, named function, view batch and action/body index facts to declarations or publication commands |
| 6–9 | Instructions, node flags, lexical effects and property facts to candidate decisions |
| 10 | Scope, region and window facts to N, S, W or E, count, ten-digit lengths, bodies and expression |
| 11 | Key scope, tab, route and gate request order |
| 20–23 | Printer, action, definition and use facts to CSS, JS, declaration or framed helper and call |
| 24–28 | Factory layout, printer and argument facts to lookup requests, site names and callback order |
| 30–33 | Piece table, reader properties, lowered and fixed facts, or IEEE bits to content, lookup, outcome or decimal pair |
| 34 | Raw href, role and atom flags to rejection, resolve request or link decision |
| 40–44 | Instructions, frame chain, row facts, refusal or table inputs to path, region, live or baked decision, message or JS |
| 45–49 | Baked and deferred state, row content and authored facts to removals, table data or diagnostics |
| 50–52 | Runtime and hook pairs, candidate properties or group and body data to replacement, sibling runs or runtime |
| 53–59 | Lexical, dependency, reader, action and selected-site facts to environment, input array, capture, declaration or expression |
| 60–61 | Live row candidates and scoped activation programs to the selected node, replacement runtime or error |
| 62 | Candidate properties and node triples to ordered groups and a sorted map of id, level, group and flags |
| 63 | Query and sorted source fields to H for a hit or I for an insertion, followed by the zero-based index |
| 64 | Trimmed reference to A for a plain relative URL or Q for general resolution |
| 65 | Previous bytes and a name fragment to the escaped suffix with inline script protection |
| 66–70 | Plan candidates, JSON literals, records, groups and property signatures |
| 72 | Wide name lists, forwarded or direct curry expressions and ordered callback requests |
| 73 | An opaque ordered index, mode and key to an interned name, new state, published functions or a document handle |
| 74 | Shared node, arm and region links, type ranges, decoded operands and names to the list exclusion decision |
| 75 | Atom, role, style bits, IEEE values and link response to a service request or a complete piece |

In operation 75 the initial reply P requests sanitizer policy for
the raw href. Q carries a trimmed reference to the general URL resolver.
R carries the flags, scale, indentation and trimmed href. E is an atom
error. Simple relative links and lower-case mailto: and tel: paths
without an authority can complete in K after policy admission.

`./check.sh index` builds both release targets and compares 4,096
transitions with the original Rust functions. `./check.sh index-bench`
adds the 128-call comparison. The full check compares a million
transitions. The plan accessors in oracle/ancestry.rs are synthetic.
They expose the same rows to the original in_list function and to the
adapter. Only the linked cases use full application plans.

In 10 the bits above the release flag in word 22 extend word 14. In 23
the bits above the flat flag in word 7 extend word 8. Both are declaration
numbers. The optional third field in 26 is a handle to an escaped name.
The native adapter expands it with 65 only if K requests it. This lets a
single JS field exceed the length of a K slice. See [the audit response](AUDIT-RESPONSE.md).

The handwritten Rust, Python staging and test harness are scaffolding.
Only the production K files named in coverage.csv count toward the port.

The production files exclude vendors. Adapter code lives under
oracle/adapter. The rest of oracle includes the reference probes, source
staging, mutation tests, vector replay and benchmark drivers. The small dependency probes live under repro.
Generated test functions and ABI bindings stay in scratch. The adapter
still supplies substantive Rust for the three partial source rows.

Use `./check.sh focused` for the 17 assigned linked cases after a
differential build. After a full run, `python3 -B oracle/gates.py`
checks the recorded outcomes against the current sample hashes and
pins. The focused run requires all factory and arm operations exercised
by those apps. Those cases must also record first reads for the body index,
ancestry and Markdown pieces. A positive baked application exercises
five document index requests. The full web gate also requires numeric
CSS output.
The default check runs the full suites and verifies the
mutation sample. Per-file compiler pins and digests for the source,
operation vectors, test driver and raw sample live in oracle/kmutate/inputs.json.
A changed input reruns kmutate on that file. The explicit command
`./oracle/audit.sh FILE.lsrk` runs a fresh sample in scratch. For the latter, `python3 -B oracle/audit.py` also
compares survivors to mutation-survivors.tsv. It then rebuilds the
remaining edits against oracle/survivors.lsrk. When a line contains two
identical tokens, both placements must fail. See research.md for the
draft capacity and size arithmetic probes.
