# Contract lowering in K

Exact3 fa6a2bcc. The 28 directories in [GROUPS.tsv](GROUPS.tsv) partition
186 files and 76,949 lines including tests and build code. The count follows
the assignment's newline split. Each directory has one writer. The lead
writes foundation, tags, styles, shared, types.lsrk and the aggregate files at this level. Put
each other group's source, join order, oracle, check, evidence, coverage
rows and research in its own directory. Integrate by Rust path. Preserve the
unmodified Rust tests. A group can start with constructed input rows when
its required interfaces exist. The last group runs the whole pipeline.
Cross-cutting integration tests stay with their owning group until all
cases replay, including those needing entry. No credit for declarations.

Attributes can start with scroll bounds using values/flex.lsrk and
values/literals.lsrk, and with table projection using the tag catalog.
The controls edge remains for the placeholder refusal in attrs.rs.
Elements needs the attribute and component dispatch interfaces. Entry
needs the element dispatcher. Those two groups remain downstream.

## Frozen interface

[types.lsrk](types.lsrk) SHA-256
`72979f9865be29dfa11487b1738c4e216240cefb59a460e29fa20abddaf9c638`
defines the 143 frozen projections. Update 6 additions live under
[shared](shared), with one defining module per record and a stable
[export list](EXPORTS.md). Published layouts stay fixed. A changed
layout needs a new record. The flattened build keeps arena functions
internal. The sibling tests exercise the public imports directly.
Native and Wasm consumers import individual names on 2f0700f0, 9d7587d8, 91ed8193 and 335a4d45.
Stage the frozen sibling in scratch and use
`from "types.lsrk" import ClOperand`. Record arguments and results
can cross that boundary. The three-module probe calls a constructor
and a reader in another module for each record. All 143 declarations
and 647 fields passed on three arms and Wasm. Keep private invariants
behind checked functions. Never expose an unchecked row as a live job.
The root driver imports the live records, then joins exact vendored
dependencies in build order, groups in table order and test functions.
This still resolves private helpers and constants across fragments.
A group's private work
frames stay local. Model cycles between expression, element and component
visits as work stack operations dispatched by entry. Reuse earlier
functions by name. Do not fork a dependency's record file.

Use Cl for types, CL_ for constants, cl_ for functions and test_cl_ for
tests. The table omits cl_. Prefix private helpers by group. Use the
README names for public items. For a stateful internal call pass the
job's relevant storage explicitly, then input IDs in Rust argument order.
Pass each written cursor or arena with edit. Return ClProgress or a
scalar projection. Predicates can return bool. Never hold a loan across
a suspension.

* ClStore describes one K generation. The owner holds arenas of ClRowHeader,
  u64 cells, u32 edges, ClRange and u8 text. Header fields are type ID,
  first cell and cell count. Types 1 through 12 are the initial declarations
  in file order. Other IDs are in the file. One cell per field in order,
  narrow integers zero extended, signed fields as raw width bits, booleans
  0 or 1. Float payloads retain bits. Sum tags are zero based in the
  listed order. Payload points to contiguous cells in the indicated order.
  A field with a keyword suffix _id retains the Rust field's meaning.
* Row references are local u32 indices. 0xffffffff is absent. Wrap optional
  scalars in cells if their full domain matters. Lists and text use range
  IDs for edge or UTF-8 byte start and length respectively. Maps use
  key/value rows, retaining iteration order where observable. Validate
  UTF-8 and ranges on admission. Bound length by subtraction. Byte totals,
  generations and work use u64. A synchronous interface can use disjoint
  borrowed slices with identical layout. Diagnostic selection uses nine
  u32 words per ClDiagnostic in field order, byte ends exclusive.
* External AST and plan fields reference the original Cs and Plan stores
  by ID as specified by their own frozen files. A temporary projection
  borrows a generation. Never transfer its handles between jobs. No AST
  identity by address. Keep source ID, line, byte column, end and expression
  occurrence separately even where diagnostic comparison drops two fields.
* ClProgress status 0 succeeds, 1 refuses with a diagnostic, 2 needs
  capacity, 3 awaits a completion, 4 canceled, 5 invalid projection.
  Value is a row ID or absent. Completed counts committed steps. Charge
  visits at the reference charge points even on refusal. Preserve remaining
  work for an ordinary return. Cancel drops unpublished suffixes and drains
  live resources. Retry from the last publication with fresh scratch.
  On a trap abandon the job and treat charge as unknown.

## Ownership and publication

| K owner | Storage, publication and release |
|---|---|
| Input generation | The caller lends checked syntax, types, analysis, profile, options and roots until synchronous return. The job retains an owned copy for any suspended work. Only the producer releases the generation after the final reader. |
| Entry job | Owns ClJob, ClLowerer indices, name maps, ClLowerCx, scopes and work stack. Prepare optional selective expansion, fall back to a checked inline expansion if needed and discard old candidates. Restore context on success and refusal. Drain requested capture once, including stop modes. Release all maps, stacks and unused offers at exit. |
| Design and assets | The job owns package bands, targets, icon paths including failed observations, declared fonts, themes, folds, role sets, inherited rows and scan candidates. Design passes have exclusive edit loans. Move retained scan, synthetic roots, rows and leftovers to ClLowerCapture. Its recipient releases them after preview or reuse. |
| Builder | The job owns one private Plan builder. Expression assembly owns local and patch stacks per body. Reserve declaration IDs before compiling bodies. Publish each body after resolving patches. Node visits append sites and rows in source order. Finish the builder, mark module effects and surface, compile selection and check region counts before transferring plan and sites together. Failure discards private tables. |
| Origin | Owns work counts, selected descriptors, reads, writes, status, drafts and entity tables. Finalize the candidate account once at its requested boundary, then validate and encode. Transfer collection plan with bytes on success. Release scratch and failed envelopes locally. The result owner drops successful ordinary or collection plans and maps. |
| Diagnostics | The job owns ordered warning and error rows and their text. Preserve earlier refusals before fatal ones. At entry merge asset errors first and unnamed controls last, deduplicate before the cap of 20, then rewrite names. Warning rank is stable within a class. A caller requesting warnings owns the returned list independently of plan success. Termination analysis drops its graph after publishing bounds and remedies. |
| Host requests | A pending ClRequest records generation, serial, op, leased handle, path, flags and range. Ops 1–7 mean open, metadata, read, resolve link, canonicalize, close and account finalization. One outstanding request. Host only executes it and echoes generation and serial with errno, count, handle and bytes in ClCompletion. K validates identity, decides confinement, short reads, retry and release. On cancel finish outstanding work and close each acquired handle once. Preserve first failure through cleanup. |

## Build order and interfaces

Needs lists implementation prerequisites. Independent producers can test
against typed fixtures first. Their callers bind the finished functions at
assembly. In particular the tags group can start with non-style targets,
collections with an isolated descriptor and warnings with a borrowed tree.

| Directory | Lines | Needs | K operations and state |
|---|---:|---|---|
| foundation | 799 | — | compiler_identity(), operand(n,width), next_local(count), distinct_errors, warning_rank_rank(id,message), warning_rank_one_scheme_line, style_names_lookup(name) and style_names_renamed_token(value,rows). Own diagnostic selection, spelling tables and stable rank. |
| tags | 1,717 | — | tags_tag(name), tags_attr(name), tags_style(name), tags_rows(attr), spelling_similar_in and roles_check(expr). Return target tags and row IDs in schema order. Bind style lookup during assembly. |
| locales | 915 | — | formats_record(tag), formats_records(tables), declare_strings, live_time and media checks on node IDs. Own CLDR inheritance, locale slots, media literal policy and frame validation. |
| term | 3,698 | — | termination_bounds(plan), termination_check, termination_plan_warnings_mapped. Own bounded evaluation stack, graph, visited scopes, cache and ordered remedies. |
| assets | 2,894 | — | icons_home_of, icons_shipped_targets, image_svg_paths, icon_svg_read, declare_sounds, declare_fonts, declare_color_profiles and image checks. Own file requests, path observations and resource rows. |
| sources | 1,834 | — | header_secrets, send_using, resource_args, declare_module_sources, declare_timers and tools. Own name indices, signatures, launch traversal and request rows. |
| params | 3,726 | — | params_tokens, params_rewrite, params_resolve, var_tokens_rewrite, scale and motion_tokens. Own rewrites, collision spans, marked uses, candidate names and fallback notes. |
| sites | 1,328 | — | sites_record, sites_check_regions, selection_record and selection_program. Own node and arm ordinals, omitted rows, written spans, instance paths and authored choices. |
| collections | 3,587 | — | check_collection_port, origin_new, declare_origin, origin_encode. Own flow, account work counters, finalization request and selected envelope. Use entry for full replay. |
| transforms | 2,779 | — | expand_row_deletes, lower_chrome, lower_a11y_merge, module_tags, is_module_tag and native_typed bindings. Own rewrite frames, event payloads and rewritten tree. |
| warnings_layout | 3,544 | — | warnings_width, warnings_scroll_bound, warnings_transform, warnings_rows and sibling visitors. Own ancestor stacks, repeated region context and geometry candidates. |
| warnings_navigation | 2,680 | — | warnings_root_replace, warnings_screens, warnings_header_bar and sibling visitors. Own route, state-read, header placement and launch indices. |
| warnings_content | 2,293 | — | warnings_names, warnings_counts, warnings_sounds and sibling visitors. Own text-style set, label, name, reference and plural analyses. |
| expressions | 2,949 | foundation | expr_code(expr,scope,locals), expr_command_args, declare_shapes, stmts, compile_assert_plan and compile_route_pages_plan. Own assembly, fn budget, patches, locals and static derives. |
| vocabulary | 2,161 | tags, foundation | vocab_tags(), vocab_attrs(), vocab_compile_attr, editor_grammar_generate_textmate_grammar, editor_grammar_generate_treesitter_grammar, data_words, hatch_words. Own candidate extraction, defaults, host masks and grammar bytes. Bind editor check_source to entry last. |
| styles | 4,060 | tags, params, foundation | style_values, declare_styles, state parts, declare_decorations, declare_keyframes and declare_atoms. Own shorthand projection, class survival, token projection, folding budgets and atom scopes. |
| values | 3,231 | tags, foundation | values_check, edits, box_transform, containment and overflow. Own value admission, literal typing, replacement text, overflow and position decisions. |
| design | 3,645 | params, assets | declare_theme, theme_vocab, theme_scan, theme_packages_merge, theme_packages_references and theme_bind. Own package bands, design scan, folding, retention and synthetic roots. |
| design_rows | 2,340 | design, values, styles | rows_check, rows_first_failing, theme_inherit and control_roles. Own offered rows, grouped reads, font snapshots, inherited omissions and role diagnostics. |
| anatomy | 3,201 | tags, params | anatomy_described, anatomy_check, anatomy_slot_check_slots, anatomy_slot_reach and check_anatomy. Own platform summaries, control parts, slot chains and library membership. |
| groups | 3,216 | tags, styles | grouped_check, grouped_declaration_arms, grouped_cell, cells and row_look. Own list contexts, section counts, title selection, native row and shadow decisions. |
| controls | 3,288 | tags, anatomy, values | controls_accept_tokens, controls_media_accept, fields, buttons, menus, alert_parts, headings and tips. Own control policy, button context, menu placement and default bindings. |
| graphics | 2,421 | assets, styles, expressions | svg_hoist, svg, symbols, symbols_ink and symbols_tint. Own depth, branch hoisting, SVG animation rows, symbol use, colour and target warnings. |
| components | 3,178 | expressions, transforms | components_prepare_with_expanded_tier, components_frames and sharing. Own admissions, template maps, captures, specialization keys, sharing budget and SVG fold memo. |
| attributes | 3,527 | controls, styles, values, expressions, sources | attrs, handlers, tables, scroll_bounds, declare_routes and match_view. Own explicit bindings, navigation context, loop bindings, route metadata and match scopes. |
| elements | 1,499 | attributes, components, graphics, sites, groups, design_rows | nodes, element_step and region dispatch. Own work stack, ancestor restore points, children, arm lists and ordered node publication. |
| diagnostics | 2,571 | foundation, warnings_layout, warnings_navigation, warnings_content, term, tags | warnings, warnings_with_text_styles, lint, lint_unused and variants. Own traversal schedule, suppression, style uses, cap and merged order. |
| entry | 3,868 | elements, diagnostics, collections, locales, vocabulary | lower, lower_all, lower_at_tier and all variants, package queries, lower_body, lower_with_sites and finish_lower_result. Own job lifetime, capture, fallback, final validation and publication. |

## Dependency boundary

Use the Cs document, Ct checked generation, Ks projections, Forma and
Plan schemas in vendor unchanged. Load the top-level copy of each
dependency once even if two snapshots carry it. Translate statuses at the
caller. For example KsResult 1 is capacity and maps to ClProgress 2.
Analysis succeeds with an empty Analysis marker and the checked generation
kept alive. A fixture of borrowed rows is sufficient for standalone group
checks. Each writer records where full lowering still needs the producer.
The delivery and filesystem interfaces use one pending operation and an
ordered completion history. When replaying requests, keep completed byte
ranges and the first error through cleanup. A suspended reader must never
run a completed operation twice.

## Joining foundation

The lead and group writers use the same order. From this directory,
`python3 -B oracle/join.py` writes base fields, text, checksum, radix, cursor, frozen declarations and
foundation as a single module to stdout without a Rust tree. For a build
that already includes the first two, append `python3 -B oracle/join.py
--body` instead. All K code lives in the committed .lsrk files. Use the
generated ABI for hosted tests. Keep shared K callers on the original
function names. No ABI pointer survives a call.

* `cl_operand(n, width, edit result)` requires one u64 slot. Status 0
  publishes the value, 1 publishes the maximum, 2 and 5 leave the buffer
  alone. Widths are unsigned 8, 16, 32 or 64. `cl_next_local(count)`
  returns the assigned slot in the high word and new count in the low
  word. High word CL_NONE refuses and leaves the count alone.
* `cl_err` and `cl_err_one` take the ID, message, five span words, byte
  storage and nine row words. On success each publishes one row.
  `cl_err` returns 2 for capacity and 5 for invalid input. `cl_err_one`
  returns CL_NONE on either failure. `ClLowerError` is the indexed form.
  `ClDiagnostic` flattens its two ranges and span for a synchronous call.
  `cl_merge_refusals` takes a shared byte pool, row words, fatal split,
  limit and output ordinals. `cl_distinct_errors` uses the end as split.
  `cl_keep_first` ranks the same format. A count of CL_NONE discards all
  staged output. Equal errors compare ID, source, line, column and text.
* `cl_warning_rank_rank` returns 0 through 3, or CL_NONE on invalid text.
  `cl_warning_rank_one_scheme_line` takes the closing line, concatenated
  sites and exclusive byte ends, then two disjoint buffers for insertion
  and final text. Returns final length or CL_NONE. Provide at least one
  site. The display and local-limit functions use the same length result.
* `cl_style_names_lookup` returns the declaration ordinal or CL_NONE.
  `cl_style_entry` writes three leading bytes for name length, origin
  length and AttrTarget tag, then one count byte, StyleId bytes, name
  and origin. `cl_style_names_renamed_token` returns a pair ordinal or
  CL_NONE. `cl_rename_entry` writes old and new lengths then both strings.
  `cl_press_refusal` writes the diagnostic and returns its length, 0
  for acceptance and CL_NONE on bad input or insufficient space.


## Group build input

Use `./check.sh build` for the production join only. The fleet driver
uses the same group list, frozen imports and release target arguments
as the combined check. It builds a native archive and a Wasm module
with Lean, skipping ABI generation, test probes and Rust. Its scratch
manifest lists the inputs and hashes all three sources and both outputs.

The root check reads GROUPS.tsv in dependency order. A group runs its
own check.sh with the Rust tree, compiler and scratch locations inherited.
List ordered production files in group-relative sources.txt. A base.txt
can name additional modules from base snapshot 007. Names are relative
to vendor/base. The shared prefix already supplies fields, text, checksum,
radix and cursor. Keep tests under oracle. The standalone text returned by oracle/join.py and groups.assemble()
is retained for group consumers that append their own bodies. The
root check calls groups.production_source on the result of groups.assemble.
It stages the collection kernel style API as api.lsrk, adds the Plan ID
helpers, checks that the two overlapping scale functions match the
params definitions and uses one definition of each. It then calls
join.import_records on the complete text. Append consumers before
selecting imports so the list covers every use. Stage types.lsrk unchanged
beside api.lsrk and combined.lsrk for both targets. The old LSR0203 and Wasm refusals in
BLOCKERS.md describe the previous compiler.

The lead stages the Plan builder imports that it actually finds in
shared production files. For the collection save functions and the
Forma probe it checks overlapping declarations before reusing them.
Four Forma math and UTF-8 helpers and their callers need distinct
names. Keep them private to the join. Import component_lookup with
checked, lexical and inferred. The kernel API already contains all
217 declarations used by the linked theme resolver. Use the same
source bundle for consumers. See EXPORTS.md for sibling imports.

### Landed group order at d45a2a5d3

After the common base modules, supply plan/types, plan/reader,
plan/code/layout and plan/code/decode for term, plan/semantics/paths for
assets, and contract/types/shared and contract/types/lead/url for
sources. The dependency list is relative to vendor. Include number,
digest and table from base only once. Then use the frozen records
and manifest order. Group sources.txt takes precedence over the
initial orders recorded in oracle/groups.py. A new top-level module
without a manifest follows the initial order. Tests belong in oracle
or a file matching the test exclusions. Include all landed production
files even before an individual module has earned a rung.

A group can list a vendored dependency under its own vendor directory
in sources.txt. The joined build uses one copy of each vendor-relative
path. Plan paths and sources in group vendor trees correspond to
plan/semantics/paths and plan/semantics/sources in the lead snapshot.
Styles adds Forma types, core name, lex, conditions and grammar and
values/measure for token names. Subsequent copies must match after import removal and
final newline normalization. The 549c1a092f merge brought old color
and motion copies in two group trees. Use the root vendor files for
these two modules. The group's standalone check retains its snapshot.
Motion moved modules into subdirectories. Lower uses its existing
flat names. [The replacement list](oracle/vendor-aliases.tsv) pins
both sides of each reviewed difference. The old color decimal parser
has no replacement file because the current parser uses exact-num.
An unlisted difference or changed replacement stops the join.
The design group has private reuse and publish helpers with the same
spellings as shared job operations. Qualify those two private helpers
during flattening. Public sibling names and signatures stay fixed.
The e8e8008207 merge adds controls and diagnostics snapshots matching
already reviewed color and motion hashes. Pin their paths too.

### Elements and entry can start at e8e8008207

All six elements dependencies have production slices. Begin the node
walk with shared/views.lsrk and the frozen ClElementStep. Handle tags,
control context and child requests in that order. Keep explicit
requests for unresolved target, expression and Plan services.

Entry can start against ClLowering, ClLowerCx, ClLowerCapture and the
frozen ClElementStep while elements starts. Implement the checked job
lifetime, package queries and refusal merge independently. Lend the
same generation to every request. Defer a successful result until
the real elements dispatcher and builder complete. A placeholder
reply cannot be used to claim a replay or a successful lowering.

The groups, graphics, controls and diagnostics ledgers now have
complete or replayed rows at rung 3 throughout. Their group checks
remain part of every combined check. Navigation still needs the
higher rung.

### Components and graphics can start at 656e49ae2

Use the frozen expression IDs for dynamic code requests. The
[constant evaluator](styles/README.md#constant-evaluation) is available
for sharing and SVG. Begin with the frame admission and sharing walks,
or SVG hoisting and keyframe projection. Keep the expressions dependency
for dynamic code generation and leave those calls open until the
corresponding producer lands. No change to ownership or path assignment.

### Base provenance

Use the shared base 006 files for every new production dependency.
The crate check runs oracle/base_snapshots.py over every direct and
nested vendor/base K file, including the group copies. It compares
the bytes with the same module under ../../base/snapshot, reports
the most recent matching snapshot and rejects unpublished changes.
The paths embedded by upstream crates may include an older numeric
directory. Use the byte comparison for the version. The joined
library always reads its base modules from the top-level vendor/base.

The aggregate stages a private stage/contract/lower and sibling
stage/base/snapshot, stage/base/refresh.py and the upstream numeric
sources under the invocation's work directory. The sites core driver
replays the native and Wasm cases, fixed refusals, generated corpus
and both adapter suites. Check its archived mutation campaign against
the joined source hash and owned file list. Every
group sees the original relative layout. Term and transforms emit
their reports directly under CARGO_TARGET_DIR. Accept a report only
when its file stamp advanced and its source and compiler hashes
match. For transforms compare the staged types and vector hashes too.
Other groups supply a fresh evidence.json inside their staged copy.

### Plan builder and source maps

The expression assembler and binding codec use the same Plan records
as the active builder. For sibling builds run stage_admission after
the two source joins in oracle/shared.py. Check every shared layout
against the imported Plan module. For the aggregate, select the
builder operations named by shared/admission.lsrk and shared/cli_result.lsrk.
Check all
common declarations against the original Plan modules before including
only the missing ones. The duplicate helpers may carry a leading
@export_abi only in the enclosing join. The full Plan modules remain byte-for-byte
copies under vendor/plan/shared.

The admitted code offset is the code ID stored per checked body.
Attach accepted bindings in batch order. Each lowering generation
keeps one immutable source and span table with the compiled plan,
ordered nodes, bound and omitted styles and mapped token links.
A failed generation releases its private builder and source tables.
See EXPORTS.md for the builder and mapped sites contracts.
