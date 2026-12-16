# Web nodes

This group implements the node, property and reference part of
[the shared plan](../PLAN.md). The table specifies the port interface.
See coverage.csv for the implemented subset. Names in the last two
columns describe the intended K boundary even when the Rust implementation
is still in use.

| Rust module and items | K counterparts | State owner |
|---|---|---|
| nodes SVG, HTML, TIME_REFUSAL | WEB_NODES_SVG, WEB_NODES_HTML, WEB_NODES_TIME | immutable K bytes |
| Disposition, disposition, control_row | tag, namespace and payload, web_nodes_emit, web_nodes_control | K node table |
| heading_tag, default_css, is_void, keep_style, inline_run | web_nodes_heading, web_nodes_css, web_nodes_void, web_nodes_keep_style, web_nodes_inline | K selection on borrowed facts |
| element, plan_element, plan_element_in | web_nodes_element and web_nodes_plan_element over resolved binding rows | K selects the tag and first refusal, projection owns the output |
| needs_control, supplies_value, bound_value, managed_text, written_text, textarea, reads_control, unread_control | web_nodes_events and web_nodes_control_flags | K folds route-aware handler ranges and site facts |
| turns, discrete_control, controlled, scoped_ids | web_nodes_page_flags | plan owns cached decision after K reduction |
| input_attributes, extra_attributes | web_nodes_input, web_nodes_extra | projection receives ordered attributes |
| runtime | web_nodes_type_at, web_nodes_subtype and web_nodes_runtime | K edits private activation draft, caller commits bytes and prefix count |
| props MountedIds, names | site and path spans, web_nodes_mounted | projection retains mounted views for the build |
| Printer, Target, Disposition, SiteValue, disposition, accepts | numeric tags, web_nodes_prop, web_nodes_accepts | K property table and target checks |
| is_presence, omitted, editor_scope | web_nodes_presence, web_nodes_omitted, web_nodes_editor | K decisions |
| hatch, hatch_word, inert_binding, dataset, binding, literal, has_prop | web_nodes_binding_kind, web_nodes_binding, web_nodes_string, web_nodes_literal and web_nodes_hatch_word | plan loans code and bindings |
| ACTIVE_SITE_WORD, data_name | WEB_NODES_ACTIVE, web_nodes_data_name | K validates and reserves data words |
| SCROLL_OFFSETS, offsets, live | WEB_NODES_SCROLL, web_nodes_live | K emits selected script from plan facts |
| attribute, attribute_at, expression_scoped | web_props_print, web_nodes_scalar, web_nodes_attribute_at, web_nodes_expression, web_nodes_scoped | K owns value checks, bytes and scoped deltas |
| image_url, media_url, href_url, href_url_for | web_nodes_url | sanitize supplies scheme status, K maps sink refusals |
| exact_link_window, merge_noopener | web_nodes_window, web_nodes_noopener | K maps sentinels and normalizes rel tokens |
| default_loading, record_hero_preload | web_nodes_loading, web_nodes_preload | K chooses hints and appends to projection's two-slot table |
| viewport_meta | web_nodes_viewport | K selects per-document metadata or first site error |
| image_runtime, media_runtime, href_runtime | web_nodes_asset_runtime | K assembles guards and URL tables |
| symbol, RASTER_TINT | web_nodes_art, web_nodes_symbol, WEB_NODES_TINT | K selects borrowed schema or icon art |
| stepped_range, range_min | web_nodes_range | K validates and selects minimum expression |
| destructive, part_rule, surface_paint | sibling destructive and paint modules | sibling owners retain ink and paint logic |
| idref arms, site_scope, repeated_site, repeated_id, instance_id | web_nodes_arms, web_nodes_scope and web_nodes_sites_build, web_nodes_instance | K uses web_view_up and traverses shared plan edges and emits scoped names |
| IdText, concat, Declarations | constant or prefix/suffix spans, web_nodes_concat, web_nodes_declarations and web_idref_read | plan owns frozen declaration index |
| ComponentCopy, share_dialog_copies | copy chain spans, web_nodes_copies | plan shares immutable mapped origins |
| DialogTarget, site, scoped, command_target | site and scope flag, web_nodes_command | K checks command visibility |
| target_site, reference_target, alert_id, expression | web_idref_read, web_nodes_reference, web_nodes_alert, web_nodes_reference_expr | K resolves candidates in site order and formats errors |
| props idref, site_scope, target_site reexports | same idref functions | no second owner |
| regressions_tests fixture | oracle only | Rust owns temporary app and Build |

No generated binding retains a borrow. Synchronous writers borrow validated
UTF-8 and caller capacity, returning the written length or -1 for capacity,
-2 for malformed text and -3 for invalid tags. Discard scratch on failure.
No operation publishes a partial document.

Run ./check.sh with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set as in PORTING.md. The named benchmark for
./check.sh bench is repeated link normalization on the same input corpus.
Measure alternating optimized calls, check bytes, report elapsed nanoseconds
and peak process RSS. No timing gate.

## Evidence modes

The default check regenerates the isolated oracle from the pin and
compares it with committed vectors, builds with Lean on both targets,
runs all 1,175 wasm rows and exercises all three native test arms.
Use ./check.sh mutate for a separate kmutate pass on each top-level file.
WEB_NODES_MUTATIONS controls the per-file sample size (default one).
A small sample cannot establish mutation completeness. Set
WEB_NODES_CHANGED to a space-separated list of top-level filenames for
an incremental sweep. Leave it unset to sweep every implementation.

Use ./check.sh stock for the additional test-only module that calls
the actual crate tables, attribute printer, ID edges, URLs and link helpers. Use ./check.sh linked
for the scratch adapter and dependent. Use ./check.sh full for both
and the full web suite. The adapter uses a separate rlib with the compiler-generated bindings.
It forwards table lookup, style filtering, headings, element selection,
binding lookup, symbol lookup, inline runs, control and page flags,
input and option attributes, live flags, data names, viewport metadata, preloads, activation,
scalar attribute, URL, link, ID edge, concatenation, parent-arm,
component-copy, keyed-template, scope visibility, declaration matching
and scoped instance operations. Its
Rust caller still owns the plan, extraction of lowering and binding
facts, caching and publication. Dataset paint checks, site dispatch,
complete refusal context, plan element construction, dialog commands
and portions of live expression selection remain in Rust integration.
K has separate public operations over borrowed facts for those paths.
The isolated checks cannot establish equality of whole builds.

## Implementation and scaffolding

Use the file order in order. It includes private kernel schema readers,
which need the same compilation unit as the symbol lookup. The Oracle
stages the web shared types, sanitizer and image path readers as sibling
modules. The K release build reads no Rust files. For a typed scalar,
pass text or the original integer or double bits to web_nodes_scalar.
Use web_nodes_scalar_error for the domain cause after refusal. Consume
detail and output only when the operation succeeds, except for a stated
error field. Slices are call-local. The dialog map owner keeps only the
copy identifiers returned by web_nodes_copies, indexed by plan site.

The oracle code outside the adapter has 1,706 lines including the K
replay checks. Adapter sources have 949 lines including 211 lines of
Python for scratch assembly and test execution. The two primary vector files
hold 1,175 rows. early.tsv holds another seven pre-projection inputs. None of these counts toward production coverage.

## Two regressions before node projection

The library re-runs each selected case in a fresh process with
NODES_DETAIL enabled. Each invocation records first table accesses
and calls into the tagged adapter operations. Two regressions have no
node trace. The stock probe also harvests their inputs into early.tsv
by compiling the test's resource source and the original PlanBuilder
loop. The separate K test replays the bytecode through web_expr_read,
and the resource facts through source lookup and census admission.
These operations use the original sibling implementations. Rust checks
the source range and still runs the original assertions. Do not
count the two cases as calls through the nodes library.

Use ./check.sh full for the combined audit. It runs the stock probe,
the primary and upstream replays, the linked group with ignored tests,
the two integration binaries, exact-web-routes-check and the full
exact-static-web suite. Detailed Cargo logs and traces are stored under
the web_nodes subdirectory of CARGO_TARGET_DIR. A nonzero Cargo run
is a failed check even when the same tests failed on the stock build.

The linked checks use the real, resolved scratch path for temporary
files. The full web run sets one test thread. The Caltrain test creates
a fresh, dependency-free project and embeds the Cargo command at compile
time. locked.py supplies its one-entry lockfile and adds --offline and
--locked to the nested build. The P2 test uses a literal /tmp prefix.
tmp.mjs directs that single mkdtempSync call into TMPDIR. All files,
builds, assertions and exit statuses are real. No Rust test edits.

With compiler 3214567e the oracle checks the version 2 test report,
including the identity and completion status of the requested file,
every test result and all three arms. The primary projection and the
upstream visitor are separate test files and run in separate commands.
A rejected or invalidated entry fails the check.

## Plan view

The standalone build stages ../shared/plan_view.lsrk unchanged. The
scratch adapter uses ../shared/adapter/plan_view.rs. Node, binding,
handler and region indices are absolute. The absent value is u32::MAX.
web_nodes_parent returns that sentinel at the root. web_nodes_arms
writes arm indices outermost first. web_nodes_scope returns the arm
plus one, zero for the default scope, or a negative error.

Run ./check.sh quick for both Lean builds, Wasm and three-arm replay
and the plan differential. It writes web_nodes/quick.json under
CARGO_TARGET_DIR. The differential compiles the pinned binding, hatch,
route literal, parent, arm, handler and control reader bodies against
the plan crate. Six negative variants bypass the K result in the
corresponding reader. The generated bytecode corpus exercises hatch_word, direct property strings and input types.
It does not establish generator coverage for the other parsers.

Run WEB_NODES_CHANGED="events.lsrk idref.lsrk plan.lsrk props.lsrk"
./check.sh mutate on one line for the changed-file sample. The shared
view has no K record declaration. Its public queries take slices. The
host converter rebuilds the view on demand, which is an allocation and
timing risk on large plans. The declaration map, dynamic lowering and
projection transaction still belong to the host in this experiment.
