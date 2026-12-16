# Contract types in K

Experimental port at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The [inventory](inventory.tsv) lists all 62 source files and five
Rust test files. Its 26,723 lines include the empty line after each
final newline, following the brief. [GROUPS.tsv](GROUPS.tsv) partitions
this inventory in dependency order. The [lead table](coverage.csv)
covers the ten files in lead/. Other writers keep one coverage.csv in
each group directory. See [REPORT.md](REPORT.md) for aggregate counts.
Only implemented rows backed by evidence count. Keep shipping Rust.

See [EXPORTS.md](EXPORTS.md) for the files to vendor and the stable
interfaces for lower, CLI and analyze. [NEEDS.md](NEEDS.md) tracks the inputs
that the driver still needs from other crates.

## Public API contract

Each row gives the K name reserved for the Rust item and the owner of
the result or mutation. The six public modules are namespaces for the
rows below. Root re-exports use the same K function. Public fields of
the records below keep their names in [shared.lsrk](shared.lsrk).
Enum tags follow Rust declaration order with payloads as documented
there, except URL refusal status reserves zero for admission. Scalar
IDs are local to a generation. A query returning a row borrows its
owner through the last use. Cloning a published descriptor keeps its
generation live. Default starts empty, structural equality compares
contents and Debug is diagnostic only. The driver owns release of the
check generation. The syntax owner keeps file and expansion alive.
See the plan for storage, rollback and release rules.

| Rust type, public fields or variants | K projection | Owner |
|---|---|---|
| Ty (Enum, Id, TaggedEnum, Number, String, Bool, Unit, Option, List, BoundedList, Record, Action, Unknown) | CtTy | check type and edge arenas |
| TypeError (id, message, span) | CtTypeError | diagnostic result |
| Shapes (routes, route_slot, route_components, route_param_kinds, route_query_kinds, route_tabs, map, tagged_enums, declared, fns, static_data, style_attr, strings, actions, shadows, depths, ambiguous, sounds, effects, refused) | CtShapes | declarations and observation tables |
| Ref (Slot, Derive, Resource, Mutation, Action, Prop, Param, Item, Index, Bound, Local) | CtRef | copied from binding |
| StatusRef (Resource, Mutation, Collection, Write) | CtStatusRef | copied index or span ID |
| Scope | CtScope | branch |
| ComponentTypes (name, props, slots, derives, resources, mutations, actions, sources) | CtComponentTypes | component pass then checked result |
| Checked (file, types, expanded) | CtChecked | check publication with syntax hold |
| Types (shapes, components) | CtTypes | checked result |
| holes::HoleInfo / HoleInfo (context, expected, in_scope, candidates) | CtHoleInfo | sink then hole map |
| routes::PathPart (Text, Segment, Query) | CtPathPart | route result with syntax hold |
| strings::Strings (base, tables) | CtStrings | string table publication |
| url::UrlSink (Href, ImageSrc, MediaSrc, SvgHref) | CtUrlSink | caller |
| url::UrlRefusal (ForbiddenScheme, DisallowedDataUrl, SchemeRelative, UndeclaredScheme, ControlCharacter) | CtUrlRefusal | result with copied text |
| MAX_REFUSALS | CT_MAX_REFUSALS (20) | constant |
| MAX_TYPE_DEPTH | CT_AG_LIMIT (64) | constant |
| HANDLERS | CT_EV_HANDLERS | event roster |
| records::COMPILER_RECORDS | CT_COMPILER_RECORDS | records roster |
| placeholder::EMPTY | CT_EMPTY | literal |
| url::RASTER_DATA_IMAGE_PREFIXES | ct_raster_data_image_prefix | URL literals |
| url::RASTER_DATA_IMAGE_PATTERN | CT_RASTER_DATA_IMAGE_PATTERN | URL literal |

| Rust function or method | K counterpart | Owner |
|---|---|---|
| Ty::fmt | ct_ag_display | diagnostic text |
| TypeError::fmt | ct_type_error_fmt | diagnostic text |
| ComponentTypes::surface_arguments | ct_component_types_surface_arguments | component |
| HoleInfo::format_message | ct_hole_info_format_message | hole result |
| HoleInfo::from_message | ct_hole_info_from_message | hole result |
| Scope::component | ct_scope_component | branch |
| Scope::enter_action | ct_scope_enter_action | branch |
| Scope::in_action | ct_scope_in_action | branch |
| Scope::leave_action | ct_scope_leave_action | branch |
| Scope::lookup | ct_scope_lookup | branch |
| Scope::page_args | ct_ev_pages | branch |
| Scope::page_next | ct_ev_pages | branch |
| Scope::pop | ct_scope_pop | branch |
| Scope::push | ct_scope_push | branch |
| Scope::push_each | ct_scope_push_each | branch |
| Scope::push_each_of | ct_scope_push_each_of | branch |
| Scope::push_let | ct_scope_push_let | branch |
| Scope::push_none | ct_scope_push_none | branch |
| Scope::push_region | ct_scope_push_region | branch |
| Scope::push_some_of | ct_scope_push_some_of | branch |
| Scope::push_write_id | ct_scope_push_write_id | branch |
| Scope::region_depth | ct_scope_region_depth | branch |
| Scope::status_ref | ct_ev_status | branch |
| Scope::suggest | ct_scope_suggest | branch |
| Scope::write_id | ct_scope_write_id | branch |
| Shapes::bounded | ct_ag_depth | shape store |
| Shapes::depth | ct_ag_depth | shape store |
| Shapes::enum_record_fields | ct_ag_variant | shape store |
| Shapes::enum_variant_offset | ct_ag_variant | shape store |
| Shapes::field | ct_records_field | shape store |
| Shapes::member | ct_shapes_member | shape store |
| Shapes::named_origin_add | ct_collections_lookup | shape store |
| Shapes::page_cursor | ct_ev_pages | shape store |
| Shapes::prints_id_to_string | ct_ag_mark | shape store |
| Shapes::reads_length_field | ct_ag_mark | shape store |
| Shapes::record_update_shape | ct_shapes_record_update_shape | shape store |
| Shapes::resolve | ct_shapes_resolve | shape store |
| Shapes::resolve_value | ct_ag_hold | shape store |
| Shapes::tracks_list_maxima | ct_shapes_tracks_list_maxima | shape store |
| Shapes::write_id_site | ct_collections_lookup | shape store |
| Strings::base_table | ct_strings_base_table | string table |
| Ty::concatenated | ct_ag_combine | type store |
| Ty::contains_enum | ct_ty_contains_enum | type store |
| Ty::contains_list_maximum | ct_ag_maximum | type store |
| Ty::flattened | ct_ag_combine | type store |
| Ty::from_roster | ct_ag_roster | type store |
| Ty::is_complete | ct_value_walk | type store |
| Ty::is_string | ct_value_string | type store |
| Ty::list_maximum | ct_ag_maximum | type store |
| Ty::matches_roster | ct_ag_roster | type store |
| Ty::unify | ct_ag_unify | type store |
| Types::component_scope | ct_component_scope and ct_component_find | component declaration directory |
| activity_option_type | ct_ev_command | inference result |
| ascribe | ct_value_fit and ct_value_error | inference result |
| check | ct_checker_begin and ct_checker_next with borrowed services | check result |
| check_all | ct_checker_begin and ct_checker_next with borrowed services | check result |
| check_all_expanded | ct_checker_begin and ct_checker_next with borrowed services | check result |
| check_all_for_verification | ct_checker_begin and ct_checker_next with borrowed services | check result |
| check_all_with_holes | ct_checker_begin and ct_checker_next with borrowed services | check result |
| check_declarations | ct_decl_next, ct_decl_name and ct_decl_text with Rust declaration storage | check result |
| collection_count_error | ct_collections_count | inference result |
| event_record | ct_ev_record | event roster or output |
| handler_accepts | ct_ev_handler | event roster or output |
| handler_arity | ct_ev_handler | event roster or output |
| handler_arity_message | ct_ev_message | event roster or output |
| handler_parameters | ct_ev_handler | event roster or output |
| handler_payload | ct_ev_handler | event roster or output |
| handler_signature | ct_ev_handler | event roster or output |
| infer | ct_infer_occurrence for checked sites, ct_expr_type, ct_resolve_name, ct_resolve_member and ct_operand_rule in the mixed checker | inference result |
| infer_recording_ternaries | ct_infer_recording_ternaries | inference result |
| is_handler | ct_ev_handler | event roster or output |
| page_status | ct_ev_pages | inference result |
| placeholder::materialize | ct_placeholder_materialize | value result |
| placeholder::zero | ct_placeholder_zero | value result |
| records::base | ct_records_base | shape store |
| records::is_record_call | ct_records_is_record_call | shape store |
| routes::check_table | ct_routes_check_table | route result |
| routes::expand_path | ct_routes_expand_path | route result |
| routes::is_external_pages_call | ct_routes_is_external_pages_call | route result |
| routes::needs_routes | ct_routes_needs_routes | route result |
| routes::query_calls | ct_routes_query_calls | route result |
| routes::table | ct_routes_table | route result |
| strings::is_text_call | ct_strings_is_text_call | query |
| url::admit_url_scheme | ct_admit_url_scheme | caller output |
| url::allowed_schemes | ct_allowed_schemes | caller output |
| url::allowed_schemes_pattern | ct_allowed_schemes_pattern | caller output |
| url::normalize_http_origin / normalize_http_origin | ct_normalize_http_origin | caller output |
| url::runtime_safe_href_js | ct_runtime_safe_href_js | caller output |

## Lead group

See [GROUPS.tsv](GROUPS.tsv) for the 13 groups and
[LEAD-NOTES.md](LEAD-NOTES.md) for integration status. The lead now
includes records. The [evidence](evidence.json) covers src/url.rs,
src/frame.rs, src/frames.rs, src/sink.rs, src/surface_arguments.rs,
src/literals.rs, src/shadows.rs, src/strings.rs, src/placeholder.rs
and src/records.rs.
See [algebra](algebra/README.md) for type resolution, compatibility,
enum, ID and list rules. See [events](events/README.md) for handler
signatures, command checks, status queries and record publication.
See [routes](routes/README.md) for registration, redirects, guards,
queries, path expansion and page sources. See [collections](collections/README.md)
for collection declarations, result visibility, placement and writes.
See [static data](data/README.md) for JSON and text loading, inline
evaluation, schema checks and canonical Plan values.
[Checks](checks/README.md) covers component attributes, media
and capability validation. [Calls](calls/README.md) includes actions,
posts and tasks. [Patterns](patterns/README.md) covers match arms,
iteration, persistence, properties and injection. [Components](components/README.md)
covers component declarations, derives and uses.
[Refinement facts](facts/README.md) describes the numeric domain,
branch environments, declaration indexing and graph traversal.
Unported paths continue in Rust.
The [research notes](research.md) include limits and measurements.

### URLs

Stage shared.lsrk and vendor/base/text.lsrk as siblings of lead/url.lsrk.
The caller lends raw UTF-8, concatenated custom schemes and their
exclusive u32 ends including empty entries. K validates the ranges and
text. K owns policy, comparisons, order, raster constants, browser helper
text, normalization, diagnostics and the output cursor. Return the status
in the high word of a u64 and the committed byte count in the low word.
For admission the tags are in shared.lsrk. For origin, 1 carries a
diagnostic. Status 6 rejects malformed input and 7 a short loan. Neither
changes the destination. The list writer joins schemes with commas,
which never occur inside a valid scheme. The caller retains the returned
prefix and releases its loans. Discard the output on a trap.

### Frames

Stage lead/frame.lsrk and lead/frames.lsrk beside shared/type_rows.lsrk,
the same schema and text provider. K decides storage size, row layout, lookup and insertion.
The branch lends a private u32 buffer of ct_frame_space(count) words.
Zero means too large. Preserve the old words and supply enough room
for count + 1 before pushing. The first five words are the CtFrame
projection. Each binding consumes four words in CtBinding field order.
Capacity rounds up to a power of two, at least one. Two index words per
reserved binding follow the binding area. Entries are positions plus
one and zero is empty. No address in the loan survives the call.

ct_frame_new validates region, reference tags and keys before writing.
The four ct_scope_push functions construct one frame for the caller
to publish. Use an empty text slice for canonical interned name IDs.
For byte keys lend an append-only UTF-8 store where each ID points
to a little-endian u32 length followed by that many bytes. Use this
same mode and store for the lifetime of the frame. ID 0xffffffff is
reserved. The scope owns type and text lifetimes.

Call ct_frame_prepare at the first lookup under exclusive access.
A frame below 16 names scans from the front. A larger frame builds a
first-position index. ct_frame_push_name appends and maintains any
built index. Mutators return 0 on success, 2 for insufficient storage
and 3 for invalid arguments. Retry short storage with the old contents.
Treat initialized words as opaque. Copy before editing a shared frame.
The branch retains the last publication on refusal, discards private
work on a trap and releases the loan after the final reader.

ct_frame_find returns a zero-based position, all ones for absence or
all ones minus one for invalid input. ct_shapes_member uses a catalog
frame whose type words point into concatenated field frames. It returns
a u64 with position high and type ID low, using the same two sentinels
at 64 bits. Both operations borrow their inputs.

For typed byte frames, the fourth binding word is the offset of a
little-endian length followed by one encoded [type](shared/type_rows.lsrk).
`ct_frame_retype` edits that offset. `ct_frame_binding` accepts a
position and two separate output loans. The four metadata words give
the name's byte offset and length followed by reference kind and
slot. A successful result counts initialized type words. All ones
indicates an invalid binding and all ones minus one asks for more
room. Release both views before changing the frame. The adapter
invalidates a borrowed Rust projection on every successful append
or edit. A cloned branch shares no writable projection.

### Diagnostics and surface arguments

ct_sink_push takes an editable u32 loan beginning with a row count,
a UTF-8 pool and a ten-word candidate. Each row contains ID offset
and length, message offset and length, a CtSpan and the payload ID.
K controls admission, duplicate suppression, order and the count.
ct_sink_keep and ct_sink_keep_unit also accept successful results.
The K store keeps the accepted prefix across calls. A split returns
the removed suffix before the next edit. The holder publishes a
read-only Rust view on demand and discards it after edits. Hole
sites use the ordered directory in [the sink API](EXPORTS.md#diagnostic-sink).
A lookup for a fallback runs before its payload is created.

Surface words start with row count and used bytes, initially zero.
Each eight-word row contains instance, the four span coordinates,
a payload ID and the offset and length of its structural type bytes.
ct_sink_surface_arguments inserts into key order or records permanent
disagreement. K compares canonical type vectors by bytes. The Rust
overlay supplies a length-delimited encoding. It drops the input
types. On lookup `ct_surface_types` chooses a range and calls
[the shared reader](shared/type_rows.lsrk). The returned word count
selects the typed rows to convert. A per-ID OnceLock keeps only the
published Rust references alive. The driver publishes the completed loans
to the component and releases them with the generation. Mutators return
2 on short storage and 3 for malformed transport. The lookup returns
all ones on a miss or disagreement and all ones minus one on misuse.

### Literal arguments

K reads borrowed argument forms and float bits. The return word holds
the diagnostic discriminant above the rendered byte count. The caller
lends a byte range and retains the source spans. The edit distance row
is an independent u32 loan. Syntax supplies cs_is_method and
cs_argument. A sizing pass renders the fixed method or the generic
form without its arbitrary name, then adds the name byte count.
A short output loan stays untouched. Base snapshot 007 provides
fields, number and text.

### Shadow declarations

K sorts a loan of row indices for the public shadow map and preserves
the first declaration of a standard name. The build uses Plan's
plan_schema_vocabulary from vendor/plan/schema/runtime.lsrk with
a NUL-delimited roster committed in K. The Rust harvester iterates
Stdlib::ALL in declaration order. A row contains three UTF-8
ranges for component, name and declaration kind, then the line number.
Rust retains the rest of the source span and owns the public map for
unconverted consumers. K selects direct and lifted matches and writes
the note into a caller buffer after checking capacity.

### Localized strings

The driver lends a locale and six words per row for arguments and
base-table entries. K checks the key, asks for each inferred type in
source order, then asks for the table. A duplicate or a failed child
stops further requests. The result selects the parent or child span
and the exact UTF-8 message. The adapter preserves the public Strings
structure. The build selects Plan's original message-piece scanner
from the unchanged vendored source with oracle/pieces.py. It also
uses syntax's cs_tree_case_eq and cs_one_spelling_edit. The strings
owner handles unique, noncontiguous keys interleaved with translations.
It checks exact lookup first, then scans for a single case or edit
match without flattening that table a second time.

### Resource placeholders

Two private K stacks build default values and evaluate explicit
overrides. Data crosses as UTF-8 and eleven-word rows. One stack
expands types in field order and the other keeps the current path
and next child. The result holds four-word value slots or ordered
diagnostic ranges. Status 15 discards the candidate and retries
with larger loans. Rust projects the existing types, enum fields and
expressions, supplies external type display and materializes the
returned Exact3 values without making type decisions.

### Record construction and updates

ct_records_cache takes shape names as UTF-8 ranges and field counts.
Each three-word row points by ordinal to a frame loan. Its result gives
the row in the low word and the action in the high word. Reuse on 0,
build or replace on 1, reject malformed rows on 2. Below 16 fields K
rebuilds from the current names. Larger shapes keep stable field names
within a generation and invalidate the index on count changes.
ct_records_index builds a frame with the same loans as ct_frame_new.
ct_records_field returns a position or the frame sentinel in the low
word and logical comparisons in the high word. The shape owner keeps
the corresponding type payloads alive and releases the index at the
end of the generation or after the last reader of a replaced index.

ct_records_step takes modes 0 through 5 for construction, update, add,
put, set and postfix update. Each argument has a form, name offset and
byte length. Lend four zero words plus one word per declared field for
private progress. Preserve the same arguments and declarations until
completion. Reply 0 starts the walk. Return 1 requests the base type
(reply 1), 2 requests the next field check (reply 2 or 3 for accept or
refuse), 0 completes the walk and 3 through 10 give a diagnostic.
The three result words select the span, field or message length, and
work count. Discard the candidate on malformed input (14) or insufficient
space (15). The driver calls external inference only on request.

ct_records_update checks the base and previously selected shape before
the field walk. A high word of 5 authorizes publication of a new span
row (four coordinates and a name range). Preserve an existing row on
conflict. ct_records_nominal compares canonical field names and type
bytes, then writes a suggestion using declaration and source order.

### Rust boundary

The scratch overlay preserves all tests and replaces the covered bodies.
Rust keeps enum declarations and materializes only the original Rust
constants from K at build time. Runtime calls cross the generated ABI.
The mixed Scope still holds Arc references and Shapes owns the
Rust declarations. Direct name reads and retyping use the Rust payload
vector. The adapter lends K a parallel word buffer with type IDs into
that vector. It serializes index preparation with a mutex. For member
selection it calls ct_shapes_member_ready and uses the same K field
index as constructors. The pure K catalog call remains available.
The adapter borrows Shapes.map, supplies declaration and function
membership, locks the loans, invokes the external expression checker
and renders Ty values for K diagnostics.
The scratch driver substitutes the empty surface owner's constructor
at the existing capture site. The K entry points also work without
that bridge or any Rust source.

### Published checks

The CLI, lower and analyzer requests are indexed in [EXPORTS.md](EXPORTS.md).
The [producer](oracle/producer/bridge.rs) takes the actual success or
failure of `check_all` or `check_all_expanded`. K registers declaration
frames, interns type IDs, records checked expressions and refusal
locations and retains a canonical display per type. The
[view projection](oracle/producer/views.rs) lends lexical bindings to K
while walking expanded syntax. Use the same file, generation and
frame for a consumer lookup. Keep the Rust checker result and all
arenas alive until the last read. Clear or release the checked file
before reusing its buffers. Never carry IDs into another generation.

The joined [scope adapter](oracle/component_scope.rs) also installs
this directory during checking. Its Rust materializer borrows the
original Ty values. K determines declaration order, reference kind,
index and synthetic name visibility. Scope creation still invokes
the existing capture and pagination services. The driver still uses
Rust for expansion, custom type inference and host projections.
The directory cannot supply a result from a different job.

`./check.sh bench-joined producer` compares the complete check and
ordered display, span, purity and external-call observations for the
same parsed component. The run also reports the component checker
workload and counts allocations in separate builds.

### Joined driver

The driver borrows one three-word checker continuation per file.
`ct_checker_begin` records the expansion policy and source-site
mode. The host answers the requested service, then passes that
operation and reply to `ct_checker_next`. Release all unpublished
rows on preflight failure. Placement errors and final diagnostics
carry the file's collected holes.

The declaration cursor in `ct_decl_next` returns a service number
and input index. The adapter uses `ct_frame_find` for the first
action, shape or function with a given name and `ct_decl_name` for
the collision result. K checks all signatures before function bodies.
A failed service ends the walk and drops the partial result. The
mixed checker still materializes Shapes, Scope and Ty in Rust and
uses Rust to expand syntax, manage borrowed children and memoize
ternaries. K chooses the type rules and diagnostic bytes for
operators, literals, templates, source arguments, members, name
lookup and incompatible branches. A source lease cannot be shared
across file generations.

### Separate allocation experiment

After `./check.sh bench-joined producer`, use the scratch directory
printed on its first line as `work`. From this directory run
`python3 oracle/profile_allocations.py "$work"` to split the
single-threaded allocation totals by active adapter. Add `--trial`
to compare shipping Rust, the original joined library and a
scratch copy with stack buffers for call and component replies.
The profile checks the original six archives against Cargo. Keep
the source and target directories from the same build. The trial
changes only the temporary copy and leaves the normal gate alone.

### Checker inputs

The [provider overlay](oracle/providers.py) stages the vendored
route table and Plan signature modules into a separate joined build.
It keeps the checked K region alive in Shapes and gets the Params
fields directly from that region. The host still constructs the
initial Rust table and materializes recursive checker objects.

The provider overlay also installs an iterative K stack for
`infer_recording_ternaries`. The Rust adapter borrows expressions
and holds recursive types, scopes and the public pointer map.
The default check runs the supplemental gates first.

The [live test](oracle/live.py) uses a separate import graph for the
current syntax owner. It exercises the K [producer](shared/live/producer.lsrk)
and [computed inference](shared/live/computed.lsrk) on new source
leases and calls the CLI readers. It includes lifted state, nested
purity, two scope choices for a computed receiver and refusal sites.
The 1,421 lines under oracle/consumers/cli are unmodified fixtures.

The [earlier expansion test](oracle/expand_check.py) uses parsed source
and the syntax lease in isolation. It compares the surviving
view, error order, exact UTF-8 IDs and messages and all four
source coordinates with Rust. The [results](inputs/expansion-evidence.json)
include repeated child instances, an unsupported stateful child
and four invalid or short requests. The combined Cargo application
retains Rust for expansion and hygiene. See [NEEDS.md](NEEDS.md)
for the remaining dependencies of the partial `lib.rs` row.

## Running the experiment

Source lane-env.sh in the lane. A clean checkout can use the shared
env.sh with LASER, LASER_LEAN_CHECK, K_PIN or LASER_PIN and the
pinned Exact3 root in RUST_TREE or EXACT3_BASE. The build-only mode
needs no Rust sources. Set CARGO_TARGET_DIR and LASER_CACHE_DIR to
reuse caches or let check.sh make private temporary directories.
Use Python 3, Node, Rust 1.100.1, the offline Cargo cache and system
ar with the compiler selected by K_PIN. Run the script from any directory.

The [clean build record](oracle/fleet-build.json) lists the integration
and lane revisions, compiler and checker hashes, timings, memory
and Lean counts. The [report](REPORT.md#clean-integration-build-on-december-15)
describes which inputs each build includes.

In the repository, compare every base copy to the newest published
snapshot by content. In an archive, compare the nine copies to
SHA-256 digests from 007. The six modules in use are identical in
006 and 007, including the files nested under route, num and
engine/stdlib.

After the ordinary suites and before publishing evidence, `check.sh` verifies
[the mutation inputs](inputs/audit-inputs.json). The key includes
the compiler revision and binary, full vendor sources, Rust answer
vectors, test program, mutation runner and assembled K. A changed
key runs the affected sweep from its staged copy. Run
`python3 oracle/input_audit.py --verify` to check just this step.
The older lead ledger records historical runs separately.

The oracle reads library paths from Cargo's compiler-artifact messages.
The URL check compares the base whitespace predicate against char
classification for all Unicode scalars. The numeric classifier tests
NaNs by class. No NaN payload or sign is an expected arithmetic result.

| Command | Work |
|---|---|
| `./check.sh` | Regenerate and compare the Rust vectors, run all three K arms, reject mutations, verify with Lean, run Wasm and test the scratch overlay. Rewrite evidence.json only on success. |
| `./check.sh live` | Compare six source files with the stock checker and exercise K expansion, checked expression production, CLI readers and analyzer advice on native and Wasm. |
| `./check.sh build-inputs` | Build the provider archive and Wasm module and verify the syntax and checked producer APIs with no Rust tree. |
| `./check.sh inputs` | Reharvest all Plan signatures and three route table loans, then exercise short, exact and invalid loans on native and Wasm. |
| `./check.sh providers` | Run the joined checker with route and Plan providers through Rust comparisons, suppression and the three Cargo suites. |
| `./check.sh expansion` | Compare normalized K source and Rust expansion, including explicit unpublished cases, retry and stale leases. |
| `./check.sh bench-live` | Time the K consumer probe and stock Rust on the same computed receiver input, including source parsing. |
| `./check.sh bench-expansion` | Time parsing, normalization and checked expansion of an ordinary child and a file with ordered diagnostics. |
| `./check.sh bench-providers` | Measure actions, 128-level ternary recording and publication with all checker inputs installed. |
| `python3 oracle/input_audit.py` | Run kmutate on all four supplemental K files using the committed Rust vectors. |
| `./check.sh joined` | Run both joined builds, direct Wasm, shared tests, generated inputs, suppression and the three joined Cargo suites. Write joined-evidence.json only in scratch. The default gate also requires every independent group. |
| `./check.sh build` | Build the native providers and the full 13-group graph with the four checker inputs. Verify native and Wasm with Lean. This uses no Rust tree, Cargo build or test runner. |
| `./check.sh imports` | Test the 40 schema records and 13 service records through sibling modules on both targets. |
| `./check.sh audit` | Seed 40 changes per lead file with kmutate and check explanations for each equivalent survivor. |
| `./check.sh bench-joined` | Measure the checker with the joined archive, including all installed adapters. |
| `./check.sh bench-joined facts` | Rebuild all groups and repeat the action control, refinement programs and timed refinement checker with the joined archive. |
| `./check.sh bench` | Print paired release samples, repeat controls and separate allocator traces for URL admission, indexed lookup, diagnostics, literal batches, shadow lookups, strings, placeholders, check_all, wide records and field probes. |

Before testing the leaf modules the combined check calls the joined
Wasm library directly with algebra, events, routes, collections,
data, checks, calls, patterns, components, refinement, hole and driver vectors.
Each Rust surface visit also checks the typed projection of every key.
It checks results and input bytes after each operation. It resolves
event IDs using the library's own roster.

The combined check installs the adapters together and links one joined
K archive. It also checks the individual groups. The suppression test
compares Rust observations before and after skipping one binding at a
time. It observes the lazy frame index because a fallback scan returns
the same position. The generator compares all five URL operations and
all four literal operations plus surface arguments on one million
inputs each. Invalid byte
strings are checked separately at the K boundary. The Rust APIs take str.

The audit needs kmutate on PATH. It checks native, sanitizer and Pilot
for frames, diagnostics and the shared modules. The remaining lead audit runs each changed Wasm
module with an eight-second execution budget. Timeouts are separate
from ordinary rejections. See [audit counts](oracle/mutation-audit.tsv)
and [equivalent changes](mutation-survivors.tsv). The default check tests every unmodified
module and all directed mutations on all three native arms.

All modes print the scratch work directory first. Paths in evidence use
$WORK for this directory. Sources, generated bindings, compiled objects
and the shadow Cargo workspace stay separate from the Rust reference.

| Scaffolding excluded from coverage | Lines |
|---|---:|
| Rust harvesters | 3871 |
| Rust adapter including 37 lines for constant extraction | 1863 |
| Rust benchmarks and allocator meter | 1127 |
| Rust producer and live checker fixtures | 915 |
| Python runners | 3298 |
| K replay helpers and private state tests | 1458 |
| Shell entry and Node Wasm runners | 29 + 324 |
