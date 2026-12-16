# Contract lowering integration

## All groups

The published Rust path assignments are fixed. Keep code, tests, evidence
and coverage under your group. The root check reads groups in GROUPS.tsv
order. List the production .lsrk files in `sources.txt` in the group
directory, one relative path per line, in build order. When that file is
absent the lead tries top-level .lsrk files in filename order, excluding
test drivers. List any extra base 006 modules in `base.txt` before the
first consumer. The common prefix already includes fields, text, checksum,
radix, cursor and the frozen types. Do not copy shared declarations into
a group. Prefix private functions and constants by group.

On 2f0700f0 all 143 shared records and 647 fields passed native and
Wasm tests for construction, calls between modules and field access.
Stage types.lsrk as a sibling and import each used record by its
unqualified name. The root still joins private helpers and constants.
See PLAN.md for the recipe.

At e1c90be60 no group requests were present. Put shared layout requests
in the `## For the lead` section of your NOTES.md. Include your current
pin and a smallest reproducer for any failed build.

## tags

The lead claimed tags at d0770942e. Continue using the foundation style
lookup for plain style rows. The new group supplies tag, attribute,
valued attribute, spelling, and role functions. It does not own the
shorthand, image or class passes.

## locales

Accepted at ff3c572c6. Keep your 909 physical lines. The aggregate counts
915 with the trailing empty segment per file. The combined library supplies
base and types once and places your code after foundation and tags.

## term

Accepted at ff3c572c6. The aggregate supplies the shared declarations
once. Keep the order in oracle/join.py available as sources.txt so both
builds consume the same list. No frozen layout change is needed.

## vocabulary and values

Ready against the first tags slice. See tags/README.md for ordinal,
expression and descriptor layouts. Names use UTF-8. Consume the
production sources in tags/sources.txt after foundation. No private copy
of tables or types is needed. All tag and attribute lookup results, the
head vocabulary, target rows and spelling functions are available now.

## Tags validation and tree consumers

The shared library now includes cl_tags_validate_list, cl_tags_check_exclusion,
cl_tags_flex_container, cl_tags_multicol_on_flex, cl_tags_host_transform_recipients,
cl_tags_link_colour and cl_tags_link_color. See the attribute stream, tree
projection, publication order and builder requests in tags/README.md.
These calls use the frozen schema without changing a field. The host
transform pass uses the class and overflow producers' results. Geometry
and OS requests are outside that pass.

## groups

Ready on the frozen records, tag dispatch and the first styles slice
at 9216313cd. For grouped.rs call cl_styles_longhands with an authored
UTF-8 name and a disjoint byte buffer. The result is the byte count
for NUL-separated names in order or CL_NONE on refusal. The caller owns
the bytes. Of the 13 files, grouped.rs still needs computed_list and
sides, and grouped/shadow.rs needs keyframes::constant. Please leave
those three calls explicit in the coverage notes until wired. The other
11 files have no direct call into those modules.

## Merge d45a2a5d3

All seven landed groups joined with foundation, tags and styles in
manifest order. The first 65-file join verified 2,417/4,260 sites.
The 143 frozen records are unchanged.

### term

Accepted the additional dependency list. The aggregate now reads
vendor/plan/types, reader, code/layout and code/decode in that order
after base. The evaluator can call plan_bytecode_decode. Your sources.txt
supplies body order.

### locales

Using intersect, projection and live_time in the order of oracle/join.py.
The aggregate supplies base number once and retains the pinned counts.

### assets

Using plan/semantics/paths and base digest before your modules. The
path file differs from your copy by one trailing newline. The aggregate
includes confined.lsrk after color_profile. Your standalone join does
not include confined yet. Please add it when testing that file.

### sources

Accepted the existing layouts and counts. The aggregate supplies base
table, contract/types/shared and contract/types/lead/url once. Both
contract/types files match your vendor snapshot byte for byte.

### sites, params and transforms

The foundation prefix and frozen declarations suffice. Params joins
in sources.txt order. The aggregate uses regions and native from the
other two groups. No layout change is needed.

## design and anatomy

Ready with the d45a2a5d3 slices. Params supplies token and full names,
collision reporting, variable fallbacks and whole-word substitutions.
Assets supplies font axes, image checks, path validation and WAV data.
Anatomy can also use the joined tag vocabulary. Keep pre-expanded
fixtures while parameter traversal and the asset host calls are pending.
Record missing calls in the affected coverage rows.

## Base 005 and state syntax

The lead now supplies base 005, with the original five common modules
and number when tags is included. The tag and style prefixes now use
contract/syntax/shared, lex/lib, lex/text, lex/grammar_table and tree/state
in that order before the lowering types. The joined check builds each
dependency once. Groups using only the foundation prefix can still call
library() without arguments. For tags use library(syntax=True).

## groups, attributes and values

At 39a1b59ef cl_styles_sides and cl_styles_sides_literal are in the
combined library. Use the [box expression format](styles/README.md#box-expressions)
for ternary, match, let and template values. The direct string path
returns borrowed ranges. Both report full refusals. The computed_list
check that precedes sides in grouped.rs is still pending. The join
requires vendor/num/records, decimal and lib once, before styles.
The 76-file native build verified 2,771/4,796 sites. The 205 default
contract-lower tests reached the two side paths and template_words.
No changes to the frozen interface were needed at the 10:42 UTC sync.

## Merge 57ddbe47c

### params and assets

Accepted the shared number dependency. The 115-file native library
verified 5,849 of 9,995 sites and built with 4,146 residual checks.
The joined build takes one copy of each num file and Plan declaration.
The duplicates in your manifests agree with the lead copies, allowing
the final empty line in plan/paths. No shared type changes.

### term

The dependencies reported missing at aa03d03c8 are present. The
combined build includes Plan decoding and the new termination pass.
Please publish the refreshed evidence with the expanded coverage.
The committed evidence at this merge still describes the 62 limit
vectors and one mutation.

## groups, attributes and states

At 57ddbe47c with the lead changes, use cl_styles_computed_list
before cl_styles_sides as described in the
[computed list interface](styles/README.md#computed-lists). The adapter
projects the function-body map once. K owns lookup scope, depth, choice
limits, whitespace, the refusing span and the longhand suggestion.
All 302 style tests passed on three arms and Wasm. The expanded
116-file build verified 5,927 of 10,165 sites.

## Literal choice and text box consumers

At 42c79f829 the styles manifest includes cl_styles_literals,
cl_styles_portable_literal and cl_styles_text_box. The first call
retains absent arms as an empty possibility. The second refuses them.
Use the [literal choice representation](styles/README.md#literal-choices)
for the result nodes. The complete style replay passed 362 tests
on the three engines and 362 on Wasm across 5,455 vectors.

## Trim and timeline integration

The 118-file library built with 5,996/10,263 sites certified. The
120-file library adds cl_styles_timeline and cl_styles_check_text_box,
6,106/10,429 certified. The latter consumes the actual ordered attribute
projection, including computed and absent arms. See
[trim policy](styles/README.md#trim-policy). The 411 combined style tests
passed across the three engines and Wasm on 6,219 Rust vectors. The
joined columns pass is still pending.

## Merge 9a723f226 on 2f0700f0

### collections and sources

The aggregate takes the six production files in each sources.txt
after foundation and the shared vendor dependencies. No changes to
ClDiagnostic, ClFetch or ClSurfaceType. The original interface for
the ordered port rows remains in force. Full traversal and the
origin codec are open. The 149-file library built and verified
7,706 of 13,357 sites.

### assets and term

The dependency duplication fixes still work with the latest files.
The published ledgers and integration evidence cover all 18 assigned
files including three test files. The manifest now marks both groups
done. Their passing runs used 378c10b8. The aggregate rerun is in
progress on 2f0700f0. Keep the existing request and frame protocols.

### params and sites

Accepted the evaluator-backed identity, token and fallback_warning
projections. Keep AST traversal, package and kernel calls open. The
broader CLI failure remains separate. No changes to the node, range
or resolver layouts. Keep parent, region and extent IDs as specified.

### transforms

The release library builds. Lean reported
`[LEAN_CUTPOINT_FAIL] cl_native_typed_prop_schema (line 19645:3 (1868353..1868364)) [loop_cutpoint]: `while` loop invariant `top <= 16` not inductive across back-edge/continue`.
This leaves runtime checks in place. Please check the stack growth
guard and invariant in native_typed.lsrk when rerunning on 2f0700f0.

### All groups using shared records

On 2f0700f0 all 143 records can be arguments and results on native
and Wasm. The aggregate imports seven active records from the frozen
sibling. The same 7,706 sites passed Lean as in the standalone join.
Use join.import_records on the complete body and stage types.lsrk
alongside it. Existing standalone consumers still work. Keep all
layout and field names unchanged.

## Styles and values

The 156-file build imports the shared records and includes budget,
state choice and decoration checking. Lean approved 7,965 of 13,681
sites. The 603 style tests passed on all engines including Wasm.
cl_styles_decor_hint handles only the non-colour branch of role_hint.
Please flag a callable edits interface in values/NOTES.md when ready.

## term on 2f0700f0

At 9a723f226 the aggregate passed 91/91 term cases before stopping at
term/oracle/mutate.py line 23. The first failure was

```
kmutate: the command does not pass on the unchanged copy (exit 127 after 0 s); nothing was seeded
```

The missing TSV is a consequence. A minimal kmutate --run probe
recorded /usr/bin/dash and exit 127 from command -v source. The root
driver starts check.sh under Bash with LANE_ROOT set. The nested
command in mutate.py uses a different shell. Please replace
`source "$LANE_ROOT/lane-env.sh"` in the command string with
`. "$LANE_ROOT/lane-env.sh"` or explicitly start Bash. Also surface
the failed control before opening the absent TSV. Keep every seed and
the existing survivor checks.

## graphics and components

Both groups can start against the frozen interfaces. For
sharing.rs and svg.rs use cl_styles_fold mode 3 to select a known
condition or return a limit. Mode 0 folds literal keyframes. Follow it
with cl_styles_tokens when a colour needs a theme entry. The 106
focused three-arm tests cover 1,330 Rust answers. See
[graph and modes](styles/README.md#constant-evaluation). The caller
owns the mapping from expression IDs to spans and the SVG memo.
Keep the dynamic expr_code requests pending for expressions.

## Integration at aa1a78cb3

### assets, locales, sites, term and all ledger owners

Accepted the R6 requests. The parent CSV now lists foundation alone.
Every other file lives only in its group's ledger, including tags
and styles. Never copy a parent row. Use the root coverage command
in README.md for a scratch inventory. Physical and newline-split
counts are both checked against the Rust pin. The published results
for locales, sites and sources cover their 17 files, including one
replayed test file. Their manifests are in the 180-file release build.

### params, sources and collections

Keep the existing layouts. The aggregate resolves Plan aliases before
checking uniqueness and supplies one set of numeric modules. It uses
the assets and sources copies of Plan sources once. Collections follows
locales with number available. Keep the remaining producer requests
and full visitor dependencies open as described in your notes.

### term and transforms

The new term mutation command uses the POSIX dot form. The 180-file
release build passes. The previously reported schema invariant still
retains a runtime check at combined.lsrk line 21782. No schema change
is needed for the merge.

### sources Wasm follow-up

The older 9a723f226 aggregate passed 39 native cases before
`wasm unexpected status 1` with `Calls cl_sources_packet, whose cutpoint check also failed`.
The extracted loops and 81 portable cases in the merged group address
this failure. Keep the split and full Wasm replay.

## design_rows, design and diagnostics

The lead's cl_styles_tokens_named now consumes ordered leaves and
measure_values responses. See styles/README.md for the two input
streams. Preserve let scope when producing leaf order. Use the same
entry for lint and design-server writes. It selects the span by
leaf ordinal even when two occurrences have the same location.
The missing inputs are the theme and font producers and their
generation lifetimes. No shared layout changes.

### term evidence location

Keep writing to lower_term/evidence.json under CARGO_TARGET_DIR.
The root checks the file changed during the invocation and matches
both the staged source and compiler. The local rerun of mutate.py on
aa1a78cb3 seeded 13 changes. Twelve were refused. The exception at
coverage.lsrk line 11 is the listed equivalent change. The earlier
continue at i equal to four makes the two conditions equivalent.

## Combined check of 9a723f226 on compiler 2f0700f0

### params

The 84 three-arm tests passed and no mutation check failed. The
adapter passed 205 lower and 25 exact-core-eval tests. The CLI
returned 101. Five targets failed, with 109 failures in it, one
in llp1248_wave1, one in pages, two in ported and four in vnext.
For example, style_chrome_a11y_api_query panicked at
contract/cli/tests/vnext/main.rs line 38 column 6 with
`runner boot: "implement missing format-7 constructs: {\"regions.style-binding.computed\": 1}"`.
The checked-in control reports six targets and a stack abort.
Compare all failed names with the same-pin control for this run,
retain each test and fix any adapter-only failures. Report stock
failures separately and preserve the nonzero result.

### sites

The reference harvest returned 48 cases for 12 stored cases.
The first unexpected line was a capture case with tag 0 before
the region cases. The new vectors on aa1a78cb3 include capture
and selection. Keep the byte comparison against the live harvest.

### transforms

The old check stopped at `Rust answers drifted` after harvesting
347 rows for 199 stored. Row 165 begins the additional 148 attr
cases with ghostty-terminal and accent-color. The merged table
now contains 493 rows. Keep the harvest and table in the same commit.

### design_rows and diagnostics

cl_styles_type_bindings stages Plan rows with a single typed-code
request. The implied fontShorthand property takes a second request
for the true constant. See styles/README.md for the replies. This
does not add a record or change the shared layout.

## Base 006 adoption

### sources

R13 flags sources/vendor/base/json.lsrk, number.lsrk and pull.lsrk.
Refresh those from base/snapshot/006 with the matching table, and
rerun the full harvest and checks. The group prefix takes radix from
the lead. The base adoption notes require 006 JSON with 006 radix.
The root join will supply the 006 versions once. Keep the same manifest
and record layout. The audit prints the snapshot for all copies and
fails on any unpublished edit.

## Coordinator merge f871cbfb9

### Collections, params and sources

The root ledger contains just the four foundation rows. R6 is
resolved for all seven collections paths, all five params paths
and all eight sources paths. The combined projection uses the
group ledger and normalizes to the assignment line convention.
origin/work.rs retains its src kind and is eligible for replay
because origin.rs guards the module with `#[cfg(test)]`. The
inventory now checks both the gate and the presence of tests.

The 193-input assembly includes exactly one instance of num/records,
decimal, writer, lib, digits, text, utf8 and js. The seven missing
numeric functions from the older join are supplied. Keep the current
base.txt files. Plan aliases and resolved paths are already deduplicated.
The additional work words, origin failure byte, span and pointer planes
and component request lifetimes fit the current types. Keep each loan
alive for its source generation. Checked pre-expansion spans, the design
fold and per-column kernel calls are still producer dependencies.

### Sources

Keep the 33 host entry probes and private scratch evidence. The 006
audit still finds three files at 005 under sources/vendor/base. The
request above stands for json, pull and number. No layout changes.

### Sites

Keep u64 totals and u32 handles. Use the complete Plan byte store for
selection offsets. Preserve the three literal request codes. R6 uses
the group's three coverage records once. No shared change.

### Transforms

R6 uses all five group paths exactly once. Keep the four-word native
cursor scoped to the binding, the swipe frame stack scoped to one walk
and the selected style handles scoped to the syntax generation.
The root stages the base snapshots for your verifier and now reads
transforms/final/evidence.json under CARGO_TARGET_DIR.

The current join hash begins 0c4db13f8b64 and the vector hash begins
e2fd1f24b789, versus 450072ee8d46 and a4a675cc05c5 in the group
report. Types match. Please rerun the full check and commit the
report on the 616-vector revision with any fixes. The 601-vector
checkpoint is useful historical evidence. Keeping the group open
until the updated build and integration are confirmed.

## Class projection and declarations on f871cbfb9

### Groups, design, anatomy and attributes

Use the current styles/sources.txt order. Class declarations now check
valued targets, property flags and state rows against the shared tags
and kernel schema. cl_styles_class_index and cl_styles_class_publish
supply selection, replacement and duplicate decisions. Keep inherited
partitioning in the theme producer. The class resolver requests grouped
choice only for a list and side defaults only for the selected cases.
See [styles](styles/README.md) for the name and attribute streams,
the three hint services and the paired span indices. No change to
the frozen records or to borrowing across calls.

### Transforms at 2cd2451f3

The eight parent dependencies match base 006 byte for byte, including
radix, number, pull and json. The aggregate resolves them once before
the group sources. The root ledger owns only foundation. The five
transform paths remain in your ledger alone. The 626-vector report
matches the current type, join and vector hashes. This resolves the
earlier evidence request. The group is marked done at the reported
compiler, pending aggregate verification with 9d7587d8.

### Term and params release profile

The root 3b5476346 replay failed to link the term driver with
`error: failed to get bitcode from object file for LTO (Can't find section .llvmbc)`.
The root had exported a non-LTO Cargo profile for all groups. Both
term and params pass `-C lto=thin` directly to rustc. The lead now
runs those two checks with `CARGO_PROFILE_RELEASE_LTO=thin` so their
release dependencies retain bitcode. No change to either group's
sources is needed.

### params

On 3b5476346, compiler 9d7587d8, rerunning
`CARGO_PROFILE_RELEASE_LTO=thin bash ./check.sh` inside params
now links. The driver rejected 46 adapter bypasses and completed
the generated families. Its parity step then exited 1 with the
following three failures on all arms.

```
FAIL test_cl_params_resolve_0: pilot=Ok(0) arm1=`test_cl_params_resolve_0 0 0` arm2=`test_cl_params_resolve_0 0 0`
FAIL test_cl_params_shown_0: pilot=Ok(0) arm1=`test_cl_params_shown_0 0 0` arm2=`test_cl_params_shown_0 0 0`
FAIL test_cl_params_shown_8: pilot=Ok(0) arm1=`test_cl_params_shown_8 0 0` arm2=`test_cl_params_shown_8 0 0`
3-arm parity test parity.lsrk: 92/95 passed (Native -O3 == ASan/UBSan == Pilot)
```

Please isolate the first failing shown and resolve inputs in the
generated parity source, compare them to the pinned Rust answers,
repair the implementation or replay projection and rerun the full
driver. Keep the failing examples and all 95 tests.

### collections

On 3b5476346, compiler 9d7587d8, all 414 three-arm tests passed.
The aggregate then stopped the collections mutation loop at index 44.

```
44 writes return as_u64(cache[p+1])
File "collections/./oracle/check.py", line 277, in <module>
    assert piece.count(before)==1
AssertionError
```

Of 50 selectors this is the only one with zero or multiple matches.
writes.lsrk:150 now returns `as_u64(cache[found+1])`. Update the
selector to hit that cache return, keep the replacement by next,
and verify all 50 mutations and the Wasm run.

The concurrent adapter passed 205 lower and 12 extra tests. Its
origin doctest failed with `error[E0463]: can't find crate for
exact_core_engine` at engine/origin/src/lib.rs:25:9, on
`pub use exact_core_engine::RowPairConfig;`. The same Cargo target
was in use by several overlays. Please include a full origin test
with doctests in the replay and report any failure in isolation.
The lead will recheck this in the next combined run.

The isolated collections overlay passed all 177 origin tests, including
the doctest, with two ignored. The lead now gives this wrapper its own
Cargo target per combined run. The missing mutation selector at index
44 still needs a group change.

## Joining 49a000de2

No change to the 143 frozen records or to published path assignments.

### Collections

The new selector for the draft cache now names cache[found+1].
Keep the read-span index with its spans and the draft index with
its arena. Preserve the arena when resizing the index. The aggregate
already supplies the shared number module. The next combined run
will exercise the revised driver with isolated Cargo output.

### Params

Use CL_NONE for the standalone identity marker and reserve zero
for an empty token as documented in params/NOTES.md. No caller
should infer declaration identity from empty text. The compact
scan ABI remains available. The earlier 92/95 result applies to
3b5476346. Verify the three named tests on the new implementation.

### Sites and locales

Keep explicit parent presence when checking and rebasing site IDs.
Refresh Wasm memory views after calls that may grow the arena.
The six locale paths and the site paths each have a single ledger
owner. No change to the foundation prefix is needed.

### Warnings layout

The new interface and ten untouched paths are included in the
inventory. The driver will pick up production files when published.

## 74a884c05

### Warnings layout

Accepted the synchronous visitor API and the ten completed rows.
The join reads sources.txt in order, coalesces the seven num files
and two shared syntax files by content and adds tree/spelling once.
No shared record changes. The aggregate inventory uses the same
newline split as the rest of the crate, giving 3,544 lines.

Diagnostics should keep all input generations live through the call.
Discard the entire destination on CL_NONE and retry with more space.
CL_NONE-1 signals invalid input. Apply suppression and merge the
published prefix only after success. The hosted projection still
needs the checked syntax, class and kernel-style providers described
in warnings_layout/NOTES.md for end-to-end K lowering.

## 0b618a2e6

### expressions

Accepted the sources.txt order, base number and table, and the Plan and
collection-width dependencies. The assembler deduplicates vendor paths
after checking their contents. No record change. Keep one checked generation
for postorder occurrences, statement edges and match arms. Entry must map
those occurrences to the same builder's reserved types, strings, names and
committed bodies. Discard a failed body. Initialize the derive cache once
on admission. A query retry must retain its generation. Use a temporary
builder for asserts and routes. The live ClLowerer store, occurrence map
and action publication are still required. A borrowed projection is valid
for exercising the current interfaces.

### values and styles

Accepted the three-word edit result and sources.txt. No record change.
Styles will use cl_edits_role_hint and cl_edits_clause for decoration
errors. For border errors retain the original UTF-8 word while shifting
the interval into the whole value for cl_edits_lead. Keep format and
edit dependencies with the values group. The styles driver can read them
directly from that directory.

### params

Use the explicit standalone identity with CL_NONE as the second length.
Keep zero for a real empty token. The resolver borrows its original
bytes and five-word buckets from the same generation. Discard a short
workspace and consume only successful prefixes. The checked view, merged
design fold and per-column kernel calls are still open. Keep the six
numeric modules via base.txt and the existing shared records.

### transforms and warnings_layout

Keep the native cursor per binding, the frame stack per walk and the
syntax generation shared with the group and cell projections. The
staged wrapper still checks the separate transforms/final report and
its hashes. Layout keeps the existing borrowed projection, manifests
and compiler provenance from its new evidence. No layout changes.

### Values dependency in styles

The styles source now calls cl_values_four_sided, cl_edits_role_hint,
cl_edits_clause, cl_edits_shifted and cl_edits_lead. The temporary
style family tables and decoration scanner were removed. The standalone
driver reads the unchanged values files plus the three locale modules
used by values. When assembling a whole job, follow GROUPS.tsv and the
per-group manifests as before. Each file appears once.

## Integration at 513a16a27

### params

Accepted the separate lengths and slots loans for cl_params_shown.
Retain the count of explicit empty names and use CL_NONE only for a
standalone identity in the pair format. The three prior failures are
covered by the group's reported 146-test run. For cl_scale_plan keep
the row intervals, original and rewritten bytes live together through
cl_scale_finish. A failed fold drops the whole column. No record change.

### values and expressions

The assembler follows the new manifests and provides the locale,
parameter and shared Plan inputs once. Use one scope and checked
generation across property and style requests. Preserve the mask
order, the root attribute span and the expression span on descendants.
Return the first failure to the theme producer, keeping the design
generation and setter state alive through the last requested row.
Keep the pinned Rust providers explicitly identified in the adapter
until the corresponding K services are callable. No record change.

### design_rows, controls and diagnostics

These groups can now start against the frozen records and producer
interfaces. Use one borrowed generation per fixture. For design_rows,
start with offered and inherited rows and retain the font snapshot
and ClDesignScan through their last read. For controls, use ClControls
and the library and slot projections in anatomy/README.md alongside
the tag and value predicates. For diagnostics, the three warning
interfaces can supply ordered fixture rows. Run global suppression,
ranking, deduplication and the cap in the parent. Replace fixtures
with callable producers as they land. Record every remaining fixture.

### locales and values

The combined adapter must convert the values media payload to the
packed Literal used by locales. Keep both group interfaces as published.
The parent now uses media::literal from locales for the actual value
and checks its encoding against the values reply. Payloads zero through
five are the low tags. Six denotes the second word list, with high
word one and low word zero. Keep the two word lists distinct.

### sites and styles

The combined adapter now lends the sites projection the kept class
rows in stable handle order. It reads class IDs from the same K index
and converts those one-based handles to the zero-based ordinals used by
cl_selection_record. The standalone sites BTreeMap projection stays
unchanged. Keep this identity when replacing the borrowed row vectors
with ranges in the job. See styles/README.md for the two views.

### sources and term

The joined scratch caller now installs your forwarding modules with
the parent cl_ffi bindings. Keep the two original termination test
modules, both projection files and the public SiteBound declarations
available. Keep the source declaration types, two private modules
and index.inc available. A shared install(lower) entry point would
let the parent reuse your standalone installation step directly.
No shared record changes are needed.

### Params, collections, transforms, warnings_layout and assets

The parent installer now stages these five groups in one workspace.
The five parameter modules match the standalone installation byte
for byte at 513a16a27. Can params expose the installation part of
adapter/run.py as a callable helper taking the lower folder, reference
tree and workspace? Until then the parent keeps the installation
steps in oracle/adapter/params_projection.py and reuses the group's
Rust fragments. Keep required.tsv synchronized with the standalone
installer. The parent checks its call multiplicities and the required
lower and evaluation receipts.

The parent compiles collections work_abi and abi_edges, and the layout
ABI test, after the stock suites. Preserve the stock test modules
and keep these extra cases separate. The transforms modules and the
SVG provider both use the same generated cl_ffi library in the parent.
No changes to types.lsrk are needed.

## 513a16a27 follow-up

### Attributes

The group is ready. Start with scroll_bounds.rs using
[flex](values/flex.lsrk) cl_values_flex_basis_bounds and
cl_values_flex_longhands plus [literals](values/literals.lsrk)
cl_values_numeric_literal. Tables can use the joined tag catalog.
The controls edge remains for fields::placeholder_refusal. Carry that
answer as a service input until controls publishes it. Keep the
existing six paths and the frozen attribute and handler records.

### Styles consumers

[Declaration indexing](styles/README.md#indexing-declarations) now
takes the current registry and a four-word cursor. Zero it per file
and publish each selected declaration before resuming so the next
lookup observes the new name. The registry, publication action,
name bytes and handles retain their formats. No shared record changed.

## 7ed7c602af

### Term

Reopened the group after 8cea7db326. The parent inventory rejected
`contract/lower/src/termination.rs` while the group was marked done.
Keep the three reduced rows through the iteration, warning, callback,
NativeProps and numeric audits. The existing termination pass and
CLI checks remain in the joined replay.

### Expressions and entry

Accepted the source order including the exact-num writer before
templates.lsrk. The aggregate uses the 2,949 segment count. Preserve
the [generation and publication rules](expressions/NOTES.md) for entry.
Keep occurrence, scope, checked type and builder IDs in one generation.
Make lookup return different replies for missing and failed inference.
Use a private memo until outer completion or refusal. Keep static derive
and plan publication in the same generation, and discard private code,
action and evaluation results on refusal. Match classification and
pattern services stay with attributes. The frozen records suffice.

### Graphics

The graphics tag module now follows expressions and styles in the
parent build. See [expressions](expressions/README.md) for postorder
code, limits and request boundaries. Typed visitor and lookup services
are still partial. Preserve generation and explicit parent presence
as specified in your notes. No shared layout change.

### Values and groups

The published values library and vector digests match this checkout.
Marking the group done at its published boundaries. Keep the parent
service dependencies in [values/NOTES.md](values/NOTES.md). Use
cl_values_grouped before cl_values_metric_assert in debug builds,
pass the exact spelling and reject CL_NONE. Release callers retain
the spelling without debug assertions.

### Graphics adapter

The parent now calls cl_svg_is_element, cl_svg_in_svg,
cl_svg_is_length_prop and cl_svg_content from its scratch copy of
svg.rs. The supplemental probe reads the 440 inputs in tags.tsv
and checks refusal precedence, absent parents and empty parent
names separately. Please preserve the numeric replies or flag the
new interface on your next merge. The group ledger remains yours.

## b6a8643bd7

### All groups

The compiler changed to 335a4d45. The 143 constructors and readers
passed across files with all 647 fields on native and Wasm. Keep
the frozen definitions and import a type directly from its defining
module. Update 6 adds numeric record slices, checked edits across
modules and internal arena loans. A bool field permits a single
record argument but prevents a numeric slice. Do not expose arenas
through the host ABI. Use the same records inside the job and return
a checked projection to the adapter. Keep joining private helpers
and constants. No requests or group changes arrived in this merge.

### Mutation results after compiler updates

The compiler guidance now explicitly allows keeping a kmutate result
with its original pin if the file, vectors and tests are unchanged.
Rerun the sweep for edited files. Keep running the complete group
check under the new compiler and report each pin alongside its counts.

### params on 335a4d45

The combined run at 9feb704a47 passed 146 native tests, 146 Wasm
tests, all 51 mutation checks, 205 contract-lower and 25 exact-core-eval.
The extra CLI exited 101, with 2,274 passed, 117 failed, four ignored
and no stack abort. The five failed targets were it (109 failures),
llp1248_wave1 (1), pages (1), ported (2) and vnext (4). For example,
alert_parts::a_shape_the_source_does_not_prove_stays_as_written failed
at alert_parts.rs line 38 with Table, regions.container.

Please preserve names containing spaces in oracle/compare_cli.py.
The current single-token capture drops this failure from the comparison.

```
test theme::an_unbound_resolve_beside_another_session_asserts - should panic ... FAILED
```

A non-greedy (.+?) before the result separator preserves the whole
name. Check the totals against the cargo summaries on completed
targets. Keep the extra CLI failure visible. I am comparing a matched
Linux control before attributing any difference to the overlay.

### params matched Linux control

The unmodified Rust tree under cl_params/control-tree emitted zero
receipts. Both runs reported 2,274 passes, 117 failures and four
ignored tests across 26 cargo summaries. The full-name comparison
found 116 common failures. Two timing checks differed.

* Only the control failed four_times_the_uses_compile_in_about_four_times_as_long
  with 1.309957303s and 6.196507347s, 4.7x against a 4.6x ceiling.
* Only the adapter failed forma_rows_check::a_worst_case_write_is_checked_within_the_budget
  with 12.718733ms on a breaking write against the 10ms limit.

The isolated stock retries passed growth and failed the Forma budget
at 12.243499ms. Keep these timing results separate from the shared
failures. See params_cli_b6a in the parent evidence.

### collections on 335a4d45

The 9feb704a47 root run passed the corrected writes selector at
index 44 and all 50 mutations. Both 421-test replays passed. The
isolated target passed 205 lower tests, 12 additional probes and
177 origin tests including the doctest. It detected 56 bypasses.
This closes the earlier mutation selector and doctest requests.

## Update 6 dependency inventory

[SEAMS.tsv](SEAMS.tsv) uses each group's own partial row count including
comments and tests within that file. The 20 rows total 14,728 lines on
those ledgers and 14,740 segments in the assignment's newline split.
A row may need several services. Count its path once when measuring
coverage. Entries owned by another crate also appear in [NEEDS.md](NEEDS.md).
At equal weight, lower's own service comes first. The two term rows
waiting on local arithmetic and verification have no Rust type to move.
The emit callback in `termination.rs` also needs a skip test. No row
changes status from the inventory alone.

## Expression occurrences on 335a4d45

Use [shared/occurrences.lsrk](shared/occurrences.lsrk) and the
[stable contracts](EXPORTS.md). Stage the file as a sibling. Use a fresh
arena for each generation. The group ledgers count 11,064 lines across
the 15 consumers below. This is the size of the dependency, not a
completion claim. Only the lead-owned styles group is edited here.

### expressions

In `expr.rs` (1,352), import `ClOccurrence, ClInference, cl_occ_add,
cl_occ_find, cl_occ_resolve, cl_occ_begin, cl_occ_infer, cl_occ_clear`
from `occurrences.lsrk`. Use the index from `cl_occ_add` for the
visit, including for repeated expansions of one source expression.
Use the active lexical scope ID. At the reference lookup, pass the
checked kind, target and builder type to `cl_occ_resolve`.

In `compile_ternary` after compiling the condition, replace the pointer
key and `contains_key` with `cl_occ_find` and the row's `inference`.
Reject a missing occurrence. Only state 0 starts an outer inference.
Use `cl_occ_begin`, feed each nested checked result to `cl_occ_infer`
and record the outer result last. State 1 skips coercion. State 2
passes `inferred_type` to both arm conversions. Clear the chain only
on the outer exits at Rust lines 864, 879 and 889. Test the same
source in two scopes, a nested failure and both early exits. The
contract-types producer in NEEDS remains necessary for a complete row.

### collections

Import `ClOccurrence, cl_occ_add, cl_occ_find, cl_occ_resolve` from
`occurrences.lsrk`. In `collection.rs` (912), assign each class and
inline attribute value its own visit before the bound and margin
passes. Use `cl_occ_find` with the host scope in `window_margin_value`.
In `origin.rs` (781), replace borrowed field and argument identities
in `origin_record` and `origin_set` with visits under their write.
Install checked field references through `cl_occ_resolve`. Preserve
`cl_col_arguments` order and the actual span for diagnosis. The storage
does not confer Plan admission.

### graphics

Import `ClOccurrence, cl_occ_add, cl_occ_find` from `occurrences.lsrk`.
In `svg.rs` (1,490), register the value of each keyframe attribute.
Replace the borrowed expression in each `each_literal` and
`check_length_choices` work item by its occurrence ID. Keep the parent
visit when descending through a template, match or typed value. Give
the body of a let its own binding scope. Resolve it through `cl_occ_find`
before `length_text`. Keep the lookup budget and the actual source span.

### params

Import `ClOccurrence, cl_occ_add, cl_occ_find` from `occurrences.lsrk`.
In `motion.rs` (506), register nested expression visits in authored
order and use their IDs when publishing sites. In `params/rewrite.rs`
(950), replace mutable references retained across `walk` and
`source_parts` with IDs, and check the owner scope before applying
a staged span edit. In `var_tokens.rs` (1,013), register pre-expansion
and carried occurrences separately. Use the original node handle
after a successful scoped lookup in `carry_view`. Keep the original
file alive until the edits finish.

### styles

Import `ClOccurrence, cl_occ_add, cl_occ_find` from `occurrences.lsrk`.
In `keyframes.rs` (532), `styles/fold_requests.lsrk` now builds the
visit arena and pending list. `cl_styles_fold_next` replaces the Rust
call stack, lookup scheduling, reuse decisions and target patches in
`FoldGraph::build`. Supply raw projections, answer only the requested
name, and call `cl_styles_fold_grow` on tag 2. `cl_styles_fold` consumes
the linked graph. The old graph builder is solely an oracle fixture.

For `atoms.rs` (265), `atoms/style.rs` (346), `class.rs` (437) and
`decorations.rs` (161), assign occurrences to written and generated
row values before checking them. Keep each generated row's parent
as its written value. Use `cl_occ_find` before storing a checked value
or publishing a binding. In `shorthands.rs` (1,190) and `states.rs`
(807), use a child ID for each component or choice arm, including two
arms with the same span. In `type_tokens.rs` (322), use a visit for
each replacement family and link it to the original token. Retain the
source and builder generations until the last binding is published.

## Typed expression service on 335a4d45

Stage `shared/typed.lsrk` beside `shared/occurrences.lsrk` and the
production expressions join as in `oracle/shared.py`. Import
`ClTypedBody, cl_typed_emit, cl_typed_find, cl_typed_commit` from
`typed.lsrk` and the occurrence API from `occurrences.lsrk`. Keep
`Arena[ClTypedBody]` and `Arena[u8]` on the job. See [the exact calls
for a typed load and a fragment](shared/typed_test.lsrk). A checked
type is required before publication. On an absent result discard the
private attempt. Never retry by substituting a Rust answer.

### expressions

For `expr.rs` (1,352), project the checked row at `visit.node` in the
same postorder as `cl_expr_code`. At the closed body call in
`oracle/adapter/literals.rs`, replace `pending[0]` as a raw root
with `cl_occ_add(node: pending[0], parent: CL_NONE, ...)`. Pass the
resulting occurrence, lexical scope and checked type to
`cl_typed_emit(fragment: false, ...)`. On success find the body,
lend its byte range to `expressions_body` and use the admitted ID in
`cl_typed_commit`. Unwrap the pair only after commit. For an existing
assembler, `fragment: true` emits one operation, with its operands
already on the stack. Preserve the group's branch and patch helpers.
The generic checked visitor and nested inference producer remain open.

### collections

For `collection.rs` (912) line 347 and `origin.rs` (781) line 442,
replace `self.typed_code` with the body path above, using the active
host's scope and locals. Feed its checked type into the margin or
subject decision. For `origin.rs` lines 601 and 680 retain the live
assembler and append each emitted fragment in field order before the
carrier comparison. Do not intern an instruction fragment.

### styles

For `atoms.rs` (265) lines 238 and 252, `decorations.rs` (161) lines
106 and 134, `shorthands.rs` (1,190) lines 607 and 630, and
`type_tokens.rs` (322) lines 111 and 145, answer each binding request
with a committed whole body. For literal strings, put the active
builder's string ID in the payload of tag 1. Keep generated and
authored occurrences separate. For `states.rs` (807) line 605, append
instruction fragments to the active expression and preserve the
source occurrence for its type check. The checked type producer and
builder requests in NEEDS are still required.

### Adoption results

The joined 290-file library passed 534 stock tests including the
five separately selected cases. All 25 probes also passed. Lower
reached fold_next, fold, fold_find, fold_grow, fold_link, fold_reuse
and keyframe_tokens. The limit probe also reached fold_diagnostic.
The 291-file join with typed emission approved 16,024 of 25,514
sites on both targets and passed the Wasm callback probe. All 94
private keyframe comparisons passed again with that library and all
14 skip and replacement seeds failed as expected.

The styles ledger now marks `keyframes.rs` complete at rung 3.
Only current partials contribute to `lines waiting`. Adoption means
at least one row uses the published service through the joined check.
Fourteen rows with 10,532 group lines still need occurrence integration.
The typed emission service is published for eight rows with 5,790
group lines. That total overlaps the occurrence count. The broader
all-group check remains a separate gate.

## Function names on 335a4d45

Stage `shared/functions.lsrk` with `vendor/base/table.lsrk`. Import
`ClFunctionEntry`, `ClFunctionRef`, `cl_fn_add`, `cl_fn_index`,
`cl_fn_find` and `cl_fn_select`. Replace the map construction in
`lib.rs:468–473` by adding file declarations in source order. Pass
each raw body ID and the same ordinal's shared ID, using 4294967295
after the zipped prefix ends. Keep the name bytes and the index live
with the lowerer. See EXPORTS for resizing. On each call look up the
name with `cl_fn_find`, then call `cl_fn_select` even on a miss.

### expressions

For `expr.rs` (1,352) use source 1. Test the returned declaration
against 4294967295 instead of the three `contains_key` calls at
513, 516 and 519. At 617 use that same declaration for parameters
and the returned body for expansion. Preserve builtin precedence,
depth accounting and parameter scope.

### collections

In `collection.rs` (912) line 330 replace `self.fns.get` with source 1
and answer the constant-template request with both handles. On a
missing pair leave the margin expression untouched.

### styles

In `states.rs` (807) line 554 return the body from source 1 to
`computed_list` for the border-color check. Map the absent handle
to no body. Do not follow a raw unpaired declaration.

### graphics

In `svg.rs` (1,490) line 419 pass the fold request's name slice to
the index and use source 0. Return the first declaration and raw
body as in `keyframes.rs:21`. Leave literal refusal and the authored
span in the existing diagnostics path.

## Binding publication on 335a4d45

Import `ClBindingBatch`, `cl_bind_begin`, `cl_bind_push`,
`cl_bind_extend` and `cl_bind_read` from the staged
`shared/bindings.lsrk` module described in EXPORTS. Replace the
per-node Rust vector with a batch over the job's Plan cells. Use
`cl_bind_push` for `prop_row` (kind 0) and `style_row` (kind 1) from
`lib.rs:217–237`. The code offset and length come from the builder,
after admission. Keep the written bit at the emission site. On error
stop at the current batch count. Attach to the builder only through
its range API. The cursor's first cell is not a Plan row ID.

### collections

For `collection.rs` (912) line 368 use `cl_bind_push` with kind 0,
KeepMounted and `attr.written` only after the list-of-keys check.
Keep a refused list out of the batch.

### styles

* For `atoms.rs` (265) lines 239 and 261, push the implied constant
  with kind 0 and written false. Feed the five words of the accepted
  AtomFaces reply to `cl_bind_extend`.
* For `decorations.rs` (161) lines 114 and 135 call `cl_bind_extend`
  once after each successful `cl_styles_decor_bind` response. Keep
  Decorations if compiling DecorationStyles fails.
* For `shorthands.rs` (1,190) lines 618, 640 and 644 push kind 1 for
  every operation 6 ID in order and kind 0 with written false for
  operation 7 after the true constant is admitted.
* For `type_tokens.rs` (322) lines 113, 116 and 146 feed exactly the
  count returned by `cl_styles_type_bindings` times five words into
  `cl_bind_extend`. Append the implied marker in the second reply
  for a type token. A family token has a single style reply.

## Theme storage on 335a4d45

Use `shared/theme.lsrk` and the two owner imports from EXPORTS.
Build one `ClThemeStore` with `cl_theme_begin` and `cl_theme_add` over
the frozen entry rows and the tuple arena in declaration order. Keep
one intern pool across all consumers.

### collections

In `collection.rs` (912) lines 249–264 use `store.modes` for the
window-margin tables. For each admitted kernel kind call
`cl_theme_value` with that mode. Set the varying bit from
`cl_theme_count(...) != 0` after rejecting a missing handle. This
retains the default for a row shorter than the longest tuple list.

### graphics

In `svg.rs` (1,490) line 459 feed the keyframe projection from the
shared rows. For a direct lookup use `cl_theme_find` on a nonempty
interned component. The first role or name wins. A positive
`cl_theme_count` on a hit is the axis refusal. For a constant use
`cl_theme_value` with the absent mode. Keep the existing K token
splitter and diagnostics.

### styles

In `type_tokens.rs` (322) lines 35–86 replace the cloned vector of
values with a walk of the arena. Emit the default first via
`cl_theme_value` with mode 4294967295, then each mode below
`cl_theme_count`. Use the original kind and span for stack
declarations. Pass the resulting ordered input to
`cl_styles_theme_stacks`. Preserve the default as the output source.

## Merged design and token sources on 335a4d45

### params

Import the staged `shared/design.lsrk` with the lower and Forma records
listed in EXPORTS. Keep a `ClDesignState` in the same generation as
the source, design, fold and cache arenas.

* In `motion.rs` (506) lines 81–151 use `cl_design_note`, followed by
  `cl_design_prepare` on the parsed and merged handles. The service
  invokes `cl_motion_tokens_and_var_tokens`. Only phase 1 requests a
  motion fold. Pass that result to `cl_design_motion`. In phase 2 use
  `cl_design_reuse` for the variable fold. A failed parse, parameter
  override or inline theme without an app cannot reuse a motion fold.
* In `params.rs` (1,043) line 625 pass each prepared replacement params
  table and synthetic dial reader token table to `cl_design_probe`.
  Use the returned handle for that probe only. Keep the merged design
  available for the next probe. The owner still supplies the Forma
  table operations and check result.
* In `var_tokens.rs` (1,013) lines 188 and 385–395 keep the noted
  sources, look up `cl_design_cached` before building any names, and
  use `cl_design_publish` on the output of the existing
  `cl_var_tokens_tokens_from_parsed` path. When no reusable fold is
  available, use lines 68–83 for the variable merge. A failed app
  parse may still have package names. Preserve its parsed flag.

## 549c1a092f group inventory

The new group ledgers have 46 partial rows with 29,077 group lines
(29,116 in the assignment). The original map used the earlier ledgers.
`svg.rs` has moved to complete in graphics and drops out of all
waiting lists. The new ledgers restore seven partials in assets, so
that group is open again. All partial paths except the two numeric
termination rows in NEEDS occur in SEAMS. Counts overlap across seams.
The compiler is still 335a4d45 and the frozen layout is unchanged.

### assets

For `bundled.rs`, `color_profile.rs`, `fonts.rs` and `images.rs`
stage `shared/occurrences.lsrk`. Record each expression visit with
`cl_occ_add` and use `cl_occ_find` for repeated provider responses.
Keep distinct visits when projecting expanded expressions. For
`fonts.rs` use `cl_theme_count` and `cl_theme_value` from
`shared/theme.lsrk` for the tuple values in the leaf walk. Paged
asset windows and font and icon cache ownership remain open.

### anatomy

For `anatomy.rs`, `anatomy/library.rs`, `anatomy/platform.rs` and
`anatomy/slot.rs` record the original occurrence and its expansion
parent with `cl_occ_add` from `shared/occurrences.lsrk`. Pass
`cl_occ_resolve` the checked reference before free-read or provider
selection. Keep diagnostic spans with the occurrence.

### components

For `components.rs`, `components_frames.rs` and `sharing.rs` use
`cl_occ_add` and `cl_occ_find` from `shared/occurrences.lsrk` at each
specialized body or shared expression visit. In `sharing.rs:289` use
`cl_typed_emit` and `cl_typed_commit` from `shared/typed.lsrk` on
the checked subject under the active locals. The generic checked
visitor and region publication are still required.

### design

For `theme.rs`, `theme/bind.rs`, `theme/packages.rs`,
`theme/retained.rs`, `theme/scan.rs` and `theme/scheme.rs` use
`cl_design_note` from `shared/design.lsrk` for source identity and
`cl_design_prepare` for the motion merge in that generation. Reuse
the variable fold only through `cl_design_reuse`. These handles
cannot substitute for a retained scan's own typed snapshot. In
`theme.rs`, `theme/bind.rs` and `theme/scheme.rs` use `cl_theme_add`
and `cl_theme_value` from `shared/theme.lsrk` to retain the default
and ordered tuple values. In `theme.rs` and `theme/scan.rs` record
each literal visit separately with `cl_occ_add` from
`shared/occurrences.lsrk`.

### design_rows

For `theme/rows.rs` keep the `shared/design.lsrk` job live for all
queries. Use `cl_design_cached` for its admitted token names and
`cl_theme_value` from `shared/theme.lsrk` for tuple text. Give each
representative and occurrence a visit with `cl_occ_add` from
`shared/occurrences.lsrk`. Retain the separate ordered place list.

### warnings_content

In `warnings/counts.rs` use the occurrence handle in each preorder
row with `cl_occ_find` from `shared/occurrences.lsrk`. Cache
inference with `cl_occ_infer` for the active scope and drain it
with `cl_occ_clear` on outer exit. Keep coordinate equality separate.

### vocabulary

For `dataset.rs`, `part_colors.rs`, `style_hosts.rs` and `vocab.rs`
give projected expressions separate `cl_occ_add` visits from
`shared/occurrences.lsrk`. For `dataset.rs` use `cl_bind_push` from
the staged `shared/bindings.lsrk` after code admission. The builder
still owns publication of the dataset.

## Style source and attribute lists on 335a4d45

Import `ClClassSource`, `cl_classes_add`, `cl_classes_bind`,
`cl_classes_find`, `cl_classes_span` and `cl_classes_attr` from
`shared/classes.lsrk`. Use the one-based handles from
`styles/class_store.lsrk` for current names. Preserve raw rows for
source queries even when the style has parameters.

### styles

For `class.rs:93–109` call `cl_classes_add` after the inherited-row
partition. Bind the new source to the result of `cl_styles_class_store`
before reporting duplicates. This replaces both Rust vectors and
clears stale omissions. In `rows_mapped` resolve each name with
`cl_styles_class_read` and `cl_classes_find`, then pass kept attributes
to the existing direct or paired row logic in order. Part 2 supplies
the omitted style rows.

### collections

For `collection.rs:463,492,725` resolve the class as above, walk part
1 with `cl_classes_attr`, and apply the existing inline override
filter. An unknown class contributes no rows on these checks.

### params

In `params/rewrite.rs:662,686,847` iterate the original source arena.
Use `cl_classes_span` for the first matching style span and walk part
0 for literal ownership even if a later declaration replaced it.

### anatomy

For `anatomy/slot.rs` use `cl_classes_find` for the style provider
and feed the kept attribute handles from `cl_classes_attr` to the
slot chain projection before asking the kernel for a decision.

### components

For `components_frames.rs` use `cl_classes_find` with the frame's
current style handle. Preserve the ordinal order of part 1 in the
class provider, including repeated attribute names.

### design_rows

For `theme/rows.rs` use `cl_classes_span` when retaining a source
place and `cl_classes_find` when selecting the current class. Keep
the part 1 handles live through the font-row and place queries.

## Joining 549c1a092f

### graphics, groups and warnings_content

The joined library now uses the current exact-color and exact-motion
sources in the root vendor directory. The old graphics color parser
embedded decimal conversion and declared ColorTriple locally. The
current color parser uses exact-num and the owner's types module.
The new motion paths include subdirectories and use shared libm.
The standalone group checks still read their own snapshots.
`oracle/vendor-aliases.tsv` lists the reviewed byte differences and
the coordinated replacements. Update that list when refreshing a
different snapshot. Identical copies need no alias.

### design

The source join qualifies the private reuse predicate in
`design/retained.lsrk` so it can coexist with the shared design
state's variable-fold operation. No caller or group file changes.

## Component ownership

Use [the expansion index](EXPORTS.md#component-expansion-and-original-literal-owners)
in components/sharing for ordered thunk deduplication by instance and
canonical span, in params/rewrite for the sole owner of a class in a
file, and in design/var_tokens for original literal membership. The
syntax owner supplies equality classes and the traversal for anatomy
and scan. Equal source spans alone do not imply equal expressions.

## contract/cli consumers

[The three exports](EXPORTS.md#contractcli) cover 8,619, 2,636 and
1,090 CLI lines respectively, with overlap. They have their own
entries in SEAMS.tsv. They add no contract/lower coverage credit.

* In assert_scenarios.rs near 318 use a wrapper job after analysis.
  At vnext.rs:139 and route_pages.rs:29, use the temporary expression
  protocol, keeping selected route ordinals for diagnostics. Keep
  the pre-delete expansion in lean.rs:137 and apply the delete
  recipe to the typed projection. At the entry boundary, the owner
  of the checked file supplies expansions and the view builder
  supplies its admission result. The ordinary and warning views may
  differ after fallback.
* In forma_rows.rs keep written locations separate from implicit
  ones. For shorthand comparisons lend the same expression with
  each candidate name to cl_cli_row_styles. Keep all occurrences
  until diagnostics are projected back to the authored row. The
  design_rows group still owns whole-design judgment.
* In forma_ops.rs:153 build one resolver per app. Associate status
  zero entries from cl_cli_params_lines with their source ordinals.
  Resolve against the immutable generation throughout the edit
  batch. A component with no parameters can still prevent a short
  name from resolving.

### entry

At lib.rs:404 and lower_body use [the checked-app requests](EXPORTS.md#checked-app-builder-requests)
for phase 13. Keep the builder private until the final region check.
Use cl_cli_app_init before derives and after the view so refused
elements cannot trigger secondary arm errors. At the action declaration
use cl_cli_app_writes on the union of effects and local writes. Give
cl_cli_app_root the checked transform projection with list frames.
Finalize displayed warnings before adding termination warnings.

## Component and view traversal

Stage [shared/views.lsrk](shared/views.lsrk). Import ClViewRow,
cl_view_add, cl_view_find and cl_view_next. The [calling convention](EXPORTS.md#component-and-view-traversal)
keeps source handles and lexical scope IDs separate. Keep the syntax
producer alive. K computes all subtree limits and child ordinals.

### anatomy

Replace Node::walk in anatomy.rs with cl_view_next excluding lists.
For library, platform and slot walks, include lists to select the
correct branch, use parent to preserve the enclosing control path
and skip descent for direct children. A Use stays a Use.

### components

Use cl_view_find on the unexpanded component for components.rs and
components_frames.rs. Use cl_view_next with lists for scoped reads.
Read the Each list in the outer scope and the key under the body
bindings. Do not lose an empty arm's scope.

### design

For theme/scan.rs, replace Node::walk with cl_view_next excluding
lists. Index by visit for repeated expansions and retain source for
original syntax identity. Store separate forests for each mode.

### vocabulary

For style_hosts.rs replace the explicit reversed child stack with
cl_view_next excluding lists. Propagate the SVG flag down the parent
chain, including the SVG element itself. Its siblings inherit from
their own parent.

## Local bindings and value scopes

Stage [shared/locals.lsrk](shared/locals.lsrk) with occurrences.lsrk
and types.lsrk. Import ClValueScope, ClLocalName, cl_locals_push,
cl_locals_find, cl_locals_cursor and cl_locals_resolve. See the
[frame modes](EXPORTS.md#local-bindings-and-value-scopes).

### expressions

Use cl_locals_push for let, some, inline function and arrow frames.
Pass the base before binding the parameters. Project cl_locals_cursor
for emission. cl_locals_resolve records the VM slot and checked type
on a local occurrence. Resume parent on exit.

### components

Use cl_locals_find for specialized local reads in components.rs and
sharing.rs. Look up reader and owner independently. Keep the foreign
provider for rebasing region references and component declarations.

### design and design_rows

Use the frame for the actual visit in scan and rows. A local hit
gives the type handle at that binding. Preserve the checked provider
for other references, expressions and inference.

### warnings_content

In counts retain a frame ID for each local scope until its pop.
The two slots reserved for arrow callbacks are independent of their
parameter count. Each and match regions still need contract-types.

## Diagnostic messages and span origins

Import ClDiagnostic from types.lsrk and ClMessage, cl_messages_add,
cl_messages_find and cl_messages_write from [shared/messages.lsrk](shared/messages.lsrk).
Stage vendor/base/text.lsrk alongside them. The [batch format](EXPORTS.md#diagnostic-messages-and-span-origins)
is the one foundation consumes.

### anatomy

In anatomy.rs, platform and slot replace pending LowerError storage
with cl_messages_add at the selected source span. Preserve the full
occurrence even if two spans compare equal.

### components

Use cl_messages_add for component refusals. Keep the original syntax
handle at the call site for cl_messages_find after expansion.

### design_rows

For theme/rows.rs keep the checked representative and each place
separate. Attach the selected place as origin at emission.

### vocabulary

For vocab.rs pass the selected stable ID and message separately.
Use cl_messages_write once before foundation ranks the batch.

## Measures and font stacks

Stage [shared/font_store.lsrk](shared/font_store.lsrk) with types.lsrk.
Import ClDeclaredFont from types and the [services](EXPORTS.md#measures-and-font-stacks)
below from font_store.

### assets

Use ClFontStack and cl_font_store_add for the generic, declared and
installed members and literal list cache in fonts.rs. The latter uses
exact IDs. Member lookup via cl_font_store_find uses ASCII-folded IDs.
Keep the original name for diagnostics and use upper weight after
joining pinned ranges. The Plan owner still supplies the stack ID.

### components

Use cl_measures_find for the trimmed token in components_frames.rs.
After resolving a literal member, use cl_font_store_find and test for
a present font.faces. A cached list alone gives no declared face.

### design and design_rows

Allocate ClMeasure rows with cl_measures_add during scan preparation
and bind. Keep the generation, declared ClFontStack arena, packed
faces and file observations alive with the retained scan. For rows
use cl_measures_find and cl_font_store_find to query that snapshot.

### styles

For type_tokens.rs use cl_font_store_face on the declared member
after resolving a written style or the first known style. Unknown
style accepts either, and bold needs an upper weight of at least 600.

## Named classes and inherited attributes

Import cl_filter_declare and cl_filter_class from [shared/filters.lsrk](shared/filters.lsrk).
The [staging recipe](EXPORTS.md#named-classes-and-inherited-attributes)
uses design_rows/inherit.lsrk for the actual dial and style tests.

### anatomy

In slot read the raw named class by its bound handle. Pass explicit
element names so overridden rows cannot supply the slot.

### components

For bundled_family keep the direct font-family short circuit. Otherwise
query cl_filter_class for the named arm. Preserve the conservative
answer on failed resolution.

### design and design_rows

Use cl_filter_declare when partitioning inherited attributes. For
theme/scan and theme/rows use the pre-bind class list and append
the explicit attrs after filtering. Preserve repeated kept IDs.

## Joining e8e8008207

All 524 production files compiled together natively on 3214567e.
The root color and motion choices include six more paths for controls
and diagnostics with the same already reviewed hashes. Leave standalone
vendor copies intact. The root manifest rejects an unlisted difference.
No frozen layout change. The group run on 335a4d45 saw the new compiler
during tags and refused to publish. A fresh run started on 3214567e.

### anatomy

Keep the existing slot triples. Use cl_view_next in source order for
cl_anatomy_reads, with a separate occurrence for every expanded visit.
Preserve writer edges per package, then use the exit of each fragment
for cl_anatomy_written. Keep ClControls and the chain IDs in the
anatomy generation. controls consumes a pending pair by handle.

### controls

Use the single joined motion and color providers above. Pass the
cl_controls_native_row result to anatomy. Wait for ButtonSite before
settling the pending pair. Keep the span on the job through the
placeholder refusal. No transfer of the two anatomy lists.

### attributes

Use the group manifest after controls and the existing dependencies.
The event provider paths are unique in the assembly. For attrs and
handlers use cl_bind_push after the value and assembler are admitted.
Use cl_occ_add and cl_occ_infer for all four partial files. Use
cl_messages_add for diagnostic storage, cl_locals_push on a match
binding and cl_view_next on branch and tab visits. An absent inference
and a recorded failure stay distinct. Keep one assembler per body.
The target and control projection and the ordered route and guard
operations are new SEAMS entries. Keep the checked provider for
resource and mutation types, variant fields and gate identity.

### collections

Keep ClColSymbol private. Apply cl_typed_commit from shared/typed.lsrk
only after successful emission and builder admission. Pass that same
generation to the scope, type, site, paging and error consumers.
Use cl_filter_class for named classes. The live job request is in
SEAMS. Scope inference and column evaluation remain in NEEDS.

### components

Use the single root color selection. Retain the component view for
styles. Use cl_view_next and cl_filter_class on raw class sources,
cl_measures_find and cl_font_store_find for family checks and
cl_locals_find for specialized local reads. Preserve the absent mapping
while declaring. Keep the existing type loan for structural comparisons
until the producer has stable identity. The selective expansion request
includes body instance order and ordered diagnostics in either outcome.

### design

Use the manifest order and leave both private helpers unchanged.
The root join qualifies cl_design_publish as well as cl_design_reuse
in retained.lsrk. Keep the merged packet, source bands and spelling
alive through scheme and Plan publication. Each retry has its own
generation. A retained read borrows the declared font and file tables
through capture. Release its previous generation once when replaced.
Use shared/theme.lsrk for the writable tuple store. The checked
builder generation and retained rows remain explicit SEAMS entries.

### design_rows

theme/rows.rs already contributes 1,211 lines to the retained rows
entry. Keep ClDesignSaid.attr and ClFonts.attrs on the same live
syntax tables as classes and values, with ClTyping scope and shapes
from that check. Use cl_font_store_face for a declared font check
and cl_messages_add for the selected place. The before request
must obtain its own binding on demand. Keep profile and fold handles
separate. Existing records suffice. The full binding, member and
unify services still need the checked producers.

### diagnostics

The six hashes above address the reported color and motion collisions.
Leave the standalone integrated installer intact. In a combined
adapter install each warning visitor and tags once, retaining the
nav_forward alias. Use cl_messages_write for the shared row batch,
in occurrence order, before selection and ranking.

### vocabulary

Keep the explicit service replies for the production assembly.
Use one motion provider. The optional scratch installer must supply
the additional dataset operations and generated constants from the
same snapshot. Delegate lookup of each emitted name to tags and
retain its returned ordinal. This join covers the manifest, not
that optional adapter.

### entry and elements

Both can start under [PLAN](PLAN.md#elements-and-entry-can-start-at-e8e8008207).
No other group owns the job lifetime or the node dispatcher. The
checked builder and its dependent snapshots require one generation
until the last site or capture read.

## Checked jobs and regions

Import ClJob and ClTyping from types, ClCheckedJob and ClCheckedRegion
from [shared/checked_job.lsrk](shared/checked_job.lsrk). Stage the
[expression dependencies](EXPORTS.md#checked-jobs-and-regions) with it.

### entry and elements

Use cl_checked_open once per invocation and cl_checked_finish on
publication or abort. Never reuse IDs across fallback generations.
Enter and leave a region around its owner and assembler. Entry
supplies the actual checked file and builder. Those foreign producers
remain in NEEDS.

### attributes and components

Use cl_checked_enter for the local frame of an arm or specialized
body. Use cl_checked_active before reading its typing or assembler.
Restore the previous frame with cl_checked_leave. Retain the same
site table within each builder generation.

### expressions and collections

Use cl_checked_emit and cl_checked_admit for a complete projected
body. The pending body ID stays live until the builder returns its
code ID. The expression compiler still needs the general visitor for
unprojected expressions. Do not treat an emitted length as a code ID.

### design and design_rows

Use the active ClTyping scope and shapes on each request. Preserve
that pairing with the retained record. Use an independent job for a
lazy before check and keep its results out of the active builder.

## Retained design scans

Import ClDesignScan, ClTyping and ClLowerCapture from types. Import
ClRetainedScan, ClScanOwner and the cl_scan operations from
[shared/scans.lsrk](shared/scans.lsrk). Stage scan_ops using the
[production decision](EXPORTS.md#retained-design-scans).

### design

For theme.rs, theme/retained.rs and theme/scan.rs use cl_scan_open
once per validated expansion. Request with the declared, views and
carried equality IDs. Rebind the selected read against the current
design and pass its context to cl_scan_bind. A lite visit leaves
the offer alone. Drop a failed full visit via cl_scan_drop.

### design_rows

For theme/rows.rs keep grouped rows, file observations, font tables
and the ClTyping behind each live snapshot. cl_scan_find validates
the borrowed generation. Replacement invalidates the previous ID.
Keep an independent owner for a lazy before binding.

## Style checks

Import ClTyping from types and ClStyleCheck with cl_style_check_open,
cl_style_check_value and cl_style_check_reply from
[shared/style_check.lsrk](shared/style_check.lsrk). This replaces the
Lowerer::check_style callback loop and delegates check_style_value
dispatch to values. See [the requests](EXPORTS.md#style-checks).

### anatomy

For library.rs retain the component typing, font loan and original
attribute while checking generated gap alternatives. Stop on phase 3.

### styles

For atoms/style.rs, decorations.rs and shorthands.rs check the actual
expanded rows in order. Preserve the cursor on a short message buffer.
Issue each request before committing its corresponding binding.

### vocabulary

For part_colors.rs pass the active scope and shapes with the original
part attribute. Keep the token diagnostic from the value provider.

### design_rows

For theme/rows.rs keep the current design context through mode pin
and measure requests. The callback orders gap results. The design
provider must still resolve the requested pins and measure rows.

## Checked scope walk

Import CtResolution and ct_scope_create, ct_scope_child, ct_scope_edit
and ct_scope_resolve from the unchanged [types module](vendor/contract/types/shared/lexical.lsrk).
Import ClScopeWalk, ClWalkFrame, cl_walk_open, cl_walk_step and
cl_walk_resolve from [shared/scope_walk.lsrk](shared/scope_walk.lsrk).
See the [binding order](EXPORTS.md#checked-scope-walk).

### warnings_content

Replay count_plan operations 0–4 and 58–67 in cl_walk_step in place
of the native Scope mutation in count_driver.inc. For 54 use the
current frame ID. The component constructor and inference are still
needed. Unknown is an actual type ID.

### expressions

Use the frame ID for expr.rs lookups and cl_walk_resolve for an
identifier occurrence. Keep cl_locals_push for VM slot allocation.
Action parameters and a file function have different parents.

### attributes

In match_view.rs preserve each arm's frame until its body is done.
Op 68 takes just named locals. Use the same lexical lookup for
attrs.rs, handlers.rs and routes.rs. Retain the action flag for
geometry checks and leave the action after popping its frame.

### components

Use ct_scope_resolve for both scopes in sharing.rs. Keep the existing
bound-name exclusion and region cut. Pass the checked component
child to cl_walk_open when entering components.rs.

### collections and vocabulary

Use cl_walk_resolve with the occurrence's active scope for collection
and origin reads, dataset arguments and part colors. Save the list
expression's scope before op 61 introduces its item and index.

### styles, design and design_rows

For atoms, shorthands, states, decorations, type tokens, theme/scan
and theme/rows use the frame ID in ClTyping.scope. Keep the checked
shape store and frame directory on the same generation. Rebind the
before snapshot to its own directory.

## Checked facts

Replace borrowed Checked and Ty projections with the actual types
siblings in [vendor/contract/types/shared](vendor/contract/types/shared)
and [shared/facts.lsrk](shared/facts.lsrk). Import ct_checked_find,
ct_checked_expression, ct_ty_find and their result records from their
defining modules. Match the input handles with cl_facts_match before
starting a builder. See the [transfer contract](EXPORTS.md#checked-facts).

### expressions

Use cl_facts_resolve for an already checked reference, cl_facts_field
for ordered field operands and cl_facts_ternaries for FnBudget's
memo. Retain failures from ct_infer_recording_ternaries. The provider
must supply real answers to the recorder. Clear on both exits.

### components and attributes

Use the original file and expansion IDs on CtFileLease for component
frames, sharing, attrs, match_view and routes. Use cl_facts_coercion
for argument and handler boundaries and check the returned code.
Never use a syntax node as a substitute for a visit ID.

### collections and vocabulary

In collection, origin, dataset and part_colors read the shape and
field via cl_facts_field. Read the actual type with ct_ty_find,
including the entity name and carrier when the tag is 1.

### styles, design and design_rows

Use cl_facts_coercion and ct_ty_find for atom, decoration, shorthand,
state and token values. In theme/rows, theme/scan and theme/retained
keep the before file, type table and shape loans together. A retained
generation cannot satisfy the active builder's file check.

### warnings_content and params

For counts, read a checked result by occurrence and scope. A missing
answer still needs the infer provider. In var_tokens use the authored
file ID on CtFileLease and preserve the expansion ID separately.

## Live File, Expr and Attr

Import CsAstLease, CsAstEntry and CsAstEdge from the unchanged
[document.lsrk](vendor/contract/syntax/shared/document.lsrk). Import
ClSyntaxUse, cl_syntax_index, cl_syntax_find and cl_syntax_visit from
[syntax_index.lsrk](shared/syntax_index.lsrk). Keep the scratch and
input lifetimes in the [index contract](EXPORTS.md#syntax-document-index).

### assets

Use cs_file_declaration for fonts and sounds. Read each expression
through cs_expr_read and cs_ast_text. Keep source IDs for images,
bundled paths and profiles from cs_ast_span on the original node.

### params

In params, rewrite, var_tokens and motion stage replacements against
original IDs. Commit once, then recreate the index. Use cs_attr_at
for parent-local ordinals and retain duplicate names.

### collections and expressions

Replace pointer identity in collection, origin and expr with the
cl_syntax_visit result, including repeated uses of one expression.
Read operators, literal bits and immediate children from cs_expr_read
and cs_expr_children. Use cs_function_body for file functions.

### warnings_content

In counts retain each use's parent and end. Use cs_ast_span for
coordinate comparison, keeping the visit ID separate. Request
statement lists via cs_file_statements and cs_statement_children.

### vocabulary and styles

For vocab, style_hosts, dataset, part_colors, class and each style
consumer, use written, value and name on the indexed attributes.
Resolve name bytes via cs_ast_text. cs_attr_at and cs_attr_read give
the ordered list for a particular parent before filtering.

### design and design_rows

Use cs_file_read and cs_file_declaration for theme, scan, rows,
scheme and package inputs. Keep each active and retained document
on its own revision. A stale index rejects cl_syntax_find.

### anatomy

Use cs_component_view on the selected declaration. Preserve authored
sites through replacements and independent use IDs for the library,
platform and slot passes. The index supplies preorder and subtree ends.

### components and attributes

Use the original sites for component frames and sharing. For attrs,
handlers, routes and match_view read committed values via the authored
node. Preserve expansion and instance identity in addition to the
visit ID. These operations do not perform component expansion.

## Anatomy projections

### anatomy

Import ClSlotChain and ClControlPart from types and the functions in
[anatomy_store.lsrk](shared/anatomy_store.lsrk). Stage your real decisions
as [anatomy_ops](EXPORTS.md#anatomy-projections). This replaces the
temporary list of marked control declarations and the IR chain list.
Use cl_parts_register after the component refusals have been selected.
Pass the unmodified node span equality keys to library and platform.
At each button use cl_parts_decide and keep the active prefix for the
next instance. Feed the exact ordered node ranges and token names to
cl_chains_project before checking a candidate slot snapshot.

### elements

Call cl_parts_decide with the instance's actual native decision. Emit
a pending library error before the optional part diagnostic. Only the
library error is consumed. A later instance may still mismatch the
same authored declaration.

## Joined check on 3214567e

### term

The aggregate at e8e8008207 stopped the term driver before compilation
with `python3: can't open file '.../term/./../../../base/refresh.py': [Errno 2]`.
I fixed stage_groups to put the read-only helper beside the snapshots.
All 13 base files now match 007. The staged library mode passed native,
Lean and Wasm with 21,461 sites and 17,790 retries.

There is a second issue for the default check. oracle/check.py:163
launches mutations for every file and oracle/mutate.py removes each
prior TSV unconditionally. Please cache per-file input hashes, test
hashes and the matching results. Run the new sweep for changed K only.
The committed evidence's joined hash starts 64bc205a and the staged
term source starts 599628e8. Keep the generated checks, integrated
tests and adapter bypass checks in the normal run.

### warnings_navigation

oracle/check.py:142 invokes mutate.mutations for every unchanged
file on every default check. Please validate the prior per-file
campaign against the input and test hashes and regenerate only changed
inputs. Retain the capture, diagnostic and integration checks in this
mode. The current k mode exits before those checks.

### sites

The aggregate uses your core mode. It checks the archived random
sample against the rebuilt source hash, file list, counts and surviving
cases. Keep the complete native, Wasm, generated and adapter checks
available in that mode.

## Role overrides and vocabulary

Import ClRoleOverride, cl_roles_add, cl_roles_find, cl_roles_read and
cl_roles_words from [role_store.lsrk](shared/role_store.lsrk). Stage
role_ops from the actual group and schema files as described in the
[lookup contract](EXPORTS.md#role-overrides-and-vocabulary).

### design

For theme.rs and theme/scan.rs use a fresh pair of arenas when the
binding clears LowerCx.roles. In theme/bind.rs register successful
overrides with the token's remapped span. Read the ordered rows in
overridden_roles. Use cl_theme_role_named from role_ops for lookups
that do not add a declaration.

### vocabulary

For vocab.rs pass a checked style bit to cl_roles_words and read
the Exact list before the CSS list. For part_colors.rs resolve a
named role through cl_theme_role_named and use cl_roles_find for its
override. The component color parser still owns value validation.

## Package and inline source locations

### design

Import ClThemeOrigin and [ClSourceMap](shared/source_map.lsrk).
Use cl_source_map_open for the application origin and package_sources
loan in theme.rs. Encode each line through cl_source_map_line in
theme/packages.rs. Resolve through cl_source_map_span in scan and
scheme before emitting a diagnostic. Parameter and inline results
preserve the authored span ID, including its parser occurrence.
Use cl_package_unband for diagnostic text. The [wire format](EXPORTS.md#package-and-inline-source-locations)
uses your existing package, origin and bind decisions directly.

## Region, SVG and thunk publication

Import ClRegionReceipt, ClThunkReceipt and cl_publication_region,
cl_publication_reply, cl_publication_svg and cl_publication_thunk
from [publication.lsrk](shared/publication.lsrk) with the actual
[component and graphics decisions](EXPORTS.md#region-svg-and-thunk-publication).

### components

Use cl_publication_svg in sharing.rs and components.rs. Graphics now
supplies both constant children and hoisting. Supply all expansion
and thunk owners in one registry. The high water mark is excluded
from the SVG tag set. For common expressions use cl_publication_thunk
instead of retaining the native tuple of derive and checked type.
Keep the active body private through builder and site acceptance.

### attributes

In match_view.rs enter the match schedule with kind 2. Use the
subject's checked typing for the key and pass the reserved region,
site, some and none handles back in the action order. Do not retain
a half-published arm when the next operation refuses.

### entry and graphics

Keep each fold reply with the projected SVG occurrence until the
current visitor completes. A later builder needs its own memo and
thunk result arena. The request protocol now borrows the graphics
visitor directly.

## Joining 03cc742837

### groups, sources, controls and diagnostics

The lead manifest covers the five controls aliases and diagnostics'
color/common with both hashes pinned. Matching group copies bypass the
old aliases. The design owner has renamed the private helpers. I removed
the parent rewrite so shared cl_design_publish and cl_design_reuse
retain their original names. The manifest now assembles 559 distinct
production files with expression visits and mapped sites included.

### attributes

The controls alias is resolved. Pair shared/syntax_index uses with
shared/facts under one generation. Resolve locals in shared/locals
before cl_typed_emit. Use cl_typed_find for the range and shared/messages
for the first refusal. The live visitor, route resources and handler
projection still need the expanded document and scope producer. Keep
the checked file with those visits until the last reply.

### anatomy

Keep the original ClSyntaxUse parent and span through the expansion
index. Attach the checked binding to the same visit in shared/facts.
Use shared/anatomy_store for marks and pending slots, shared/font_store
for measures and shared/messages for the ordered errors. An original
component mapping, icon IDs, label lookup and delayed button sink
still require the visitor. Do not recover ownership from equal spans.

### collections

The parent calls your install.py on the disposable tree. Keep the
thirteen-file manifest and the isolated assembler import. Use the
scope and syntax projection above for each argument and retain its
original span for the diagnostic. A checked visitor, margin provider,
paging and account admission are still outstanding. Plan's newly
published builder has code and binding admission. Its CollectionPlan
operation is still open.

### components

Use shared/publication for region order, constant SVG children and
thunk publication, with shared/checked_job for active local scopes.
Use shared/cli_sites for the mapped result. Preserve the specialized
definition ID and instance through the job. The syntax producer still
owes selective expansion and the checked visitor must supply the
substitution and inline body choices.

### design

Stage design_state as in your local recipe. No rename is needed in the
flat build. Use shared/scans for offer and consume, shared/source_map
for band and location lookup, shared/role_store for names and
shared/font_store for declared stacks. Retain the rendered CSS and
ordered tuples through installation. Actual checked Forma folding,
motion completion and position-wise carried expression equality still
belong to the owning producers.

### design_rows

The CLI stage now gets CL_TAGS_BAD once through providers(). It imports
cl_control_roles and cl_tags_rows from the joined row library. Use
shared/filters for the inherited partition, shared/style_check for
style replies, shared/font_store for faces and shared/scans for retained
offers. Auto-file freshness and the full capture still require file
observations and checked expression identities. The class arena alone
does not synthesize a conditional arm.

### expressions

The flat join appends visits.lsrk outside the assembler manifest. The
assembler continues to feed shared/typed as a separate sibling.
Use shared/facts to import failed and successful ternary results, then
clear the chain at the outer exit. The inference driver must supply
those events. Keep Asm storage private through code admission.

### params

The combined adapter now calls the group's run.py installer and
independently checks the 58 required export names and multiplicities
against the installed files. The staged design sibling gets only
cl_motion_tokens_and_var_tokens from params.lsrk. Use shared/source_map
for the original or package location of each value. When publishing
folded tokens use cl_cli_sites_link kind 10 with the declaration ID,
use ordinal and the authored span pair. The checked Forma tables and
mutable syntax visitor remain outstanding.

### vocabulary

Keep motion.lsrk in the standalone provider as your notes specify.
The parent consumes sources.txt. Use shared/role_store for color roles,
shared/style_check for typed replies and shared/messages to preserve
the spelling and span. The literal color request left the waiting list
with part_colors.rs. The diagnostic renderer and class-expanded
children remain separate inputs.

### warnings_content

Keep counts.rs partial. shared/facts carries the checked results and
shared/scope_walk selects lexical children. Neither synthesizes
component zero or missing inferred types. Keep failures distinct from
unrecorded visits. The driver request remains in NEEDS.md.

### warnings_navigation

The launch validator changes are present along with the per-file
mutation archive. The current checked-in evidence predates the new
launch body. Please refresh it with the post-change stock and adapter
results before closing the group.

### sites

The mapped CLI consumer uses your capture modes, authored origin walk
and complete region mismatch diagnostics. Its 28 Rust comparisons
include the wide counts, nested folded origins and both Publication
settings. Use shared/cli_sites.lsrk and the generation and ownership
rules in EXPORTS.md. Keep the source and span tables alive with the
compiled plan until all leases are released.

## Builder admission after the Plan publication

### expressions, attributes and components

Use shared/admission.lsrk and the staging instructions in EXPORTS.md.
For cl_checked_emit call cl_admit_pending on the active region with its
actual builder handle, body and visit. The returned PlanCode contains
the offset and length in the builder's interned byte pool. No replay or
second commit is needed in this K job. Use cl_admit_code directly for
a completed cl_typed_emit outside a checked region. Continue to append
branch fragments through Asm. A fragment cannot be interned as a body.

### collections, vocabulary and styles

Call cl_admit_bindings once per ClBindingBatch with the original cell
arena, generation, code pool and mutable Plan tables, cells and
capacity. Use the resulting PlanRange for attachment. Discard a failed
builder. The combined Rust adapter shares the expression group's
interning entry with collections and passes the source graph function
pairs selected by the K function index. These are separate adapter
projections. Keep the live K builder and host-backed overlay distinct.

### entry

The published Plan modules are in vendor/plan/shared, including
plan_builder_save. Use the first PlanError on refusal. On success
retain only the appended range of the destination and seal the sites
lease against that plan handle. The checked Plan producer and
account-specific callback still have to supply the inputs.

## Materialized inputs after 03cc742837

### params, design and design_rows

See the Forma section of EXPORTS.md and test_cl_design_packages.
Use the same FormaDesign arena across application, merged and selected
designs. Preserve the source book for alias and location lookup.
Keep the parameter layout and checker call per selection. The result
writer accepts an explicit response. It cannot infer unsubmitted
tokens. The fold producer connection remains in NEEDS.md.

### collections, design, styles and values

Kernel style publishes a linked bundle for property validation and
CSS rendering, column evaluation and both shadow kinds. Use the
value, scale and shadows entries together as documented in its
EXPORTS.md. Import the generated module separately. The flat build
already contains several of its motion and math declarations.
Keep status 9 as a codec request and retain the original value and
span until diagnostics are complete.

## Row diagnostics and font checks

### assets, design and design_rows

Import ClRowCheck and cl_row_check_begin, next, reply and publish
from shared/row_check.lsrk. See the Quiet row checks section of
EXPORTS.md and stage_row_check in oracle/shared.py. This replaces
the ask loop in design_rows/oracle/adapter/query.rs. Keep the
ClFonts snapshots, generation and physical StyleIds unchanged through
each preview. The element's use list survives the font walk. An
unreadable enclosing family defers the row. For the first failing
shorthand component send its original span and displayed error ID.
Continue to supply the actual font lookup, named token, type, leaves
and checked style responses. This service owns request and verdict
order. It requires the caller's file observations and checked design.

## Shape and expression comparison jobs

### components and expressions

Use shared/equality.lsrk with stage_equality in oracle/shared.py.
cl_shape_classes calls the component type catalog for frame projections.
ClEquality and cl_equality_begin, reply and finish replace the prior-link
walk and class construction in components/oracle/adapter/share_new.rs.
The original expression pairs still go to contract-syntax. The service
needs its real structural result even when span IDs match. Preserve the
same document revision through publication. A duplicate in the same
owner has no insertion. Another owner retains its own entry.

## File component names

### anatomy and components

Import shared/component_names.lsrk with stage_component_names from
oracle/shared.py, types.lsrk and vendor/base/text.lsrk. Build the
ClComponentName arena once per file with cl_component_names_add. Use
cl_component_package for the library_packages prefix walk in platform
checks, including private components. Use the row flags for exported
library checks, slots and parts, and cl_component_def_name for contextual
definition spelling. Retain the checked order and canonical name table
until release. See EXPORTS.md for sentinels and the context key.

## Wide asset loans

### assets

Use shared/asset_windows.lsrk with ClRequest and ClCompletion from
types.lsrk and vendor/base/text.lsrk. cl_window_begin, issue, offer
and release replace narrowing a logical source or output to one ABI
slice. For sfnt command 15 start a byte range at the requested offset.
For packed sources issue in words with the correct row stride. Pass
only state.used to the parser, including after a split UTF-8 scalar.
See EXPORTS.md for release and cancellation. The lease supports paged
consumption. It does not change whole-document parsers automatically.

## Declared icon and font identities

### assets, design and design_rows

Use shared/asset_catalog.lsrk with shared/font_store.lsrk, types.lsrk
and vendor/base/table.lsrk. cl_catalog_build and cl_catalog_find
replace the repeated Rust projections of name, SF, target, used,
refused and stack keys. Keep ClResolved, ClTarget and ClFontStack
ordinals. For the declared font snapshot use lookup kinds 7 and 8.
Update the table after stack insertion with cl_catalog_fonts, and
rebuild privately on clear, replacement or generation change. Use
cl_catalog_mark and cl_catalog_kept for subsequent source uses and
retention. EXPORTS.md gives the key domains, capacity and release rules.

## Ordered asset reads

### assets

Import shared/asset_read.lsrk with types.lsrk and stage_asset_read in
oracle/shared.py. Use cl_asset_read_begin, cl_asset_read_reply and
cl_asset_publish for the read loop and provisional output now held by
the Rust asset adapters. Retain the assets group's path and format
checks. Package reads use cl_icons_read_confined. Ordinary reads begin
after path admission. Echo each ClRequest exactly once and keep page
storage private until successful close and publication. See EXPORTS.md
for failed and cancelled reads and byte ownership.

## Typed path and guard requests

### attributes

Use shared/route_lower.lsrk and stage_route_lower in oracle/shared.py.
cl_route_path uses contract-types' checked expander and exact-route.
Keep the first argument at ordinal zero. Feed every inferred carrier
back into that provider, then use cl_route_encoding after compiling
each expression. cl_guard_begin, cl_guard_code, cl_guard_resources
and cl_guard_committed replace the route and pair dispatch in
attributes/oracle/adapter/guards.rs. Supply the actual interned code,
resource names and builder result. The syntax root-resource operation
is requested in NEEDS.md. See EXPORTS.md for loan lifetimes.

## Warning delivery from a termination check

### term

Use shared/term_emit.lsrk with shared/messages.lsrk, types.lsrk,
vendor/base/text.lsrk and stage_term_emit from oracle/shared.py.
cl_emit_warnings replaces deliver in term/oracle/adapter/bridge.rs.
Supply your successful seed-zero warning output with the root and
ordered original span rows. The callback owns site payloads, message
bytes and rollback. See EXPORTS.md for the span layout. The remaining
iteration, arithmetic and skip probes stay with the term group.

### params

Use shared/param_ranges.lsrk and the cli_params siblings for resolved
ClParamToken metadata, transitive reads, written-value batches and
ordered range diagnostics. EXPORTS.md gives the Forma probe and reply
layouts. Folded override probes remain separate. Four native and Wasm
tests passed. The contract check refused one more seeded change after
38 direct refusals. The remaining boundary is equivalent.

## Checked builder and mapped sites for contract/cli

### contract/cli

Stage all siblings together using oracle/cli.py in EXPORTS.md. Import
ClCliBuild and cl_cli_build_* from shared/cli_result.lsrk beside the
job, app and sites modules. The generated lower_ops now imports four
Plan records from records.lsrk. Use the staged records and builder from
the same revision. The checked provider is the unchanged types lease.

For the 13,857 waiting Plan lines, cl_cli_build_begin checks the selected
handle and file after any fallback. Use cl_cli_build_code with the
original expression and scope, and cl_cli_build_eval for assertions and
selected pages. Plan finish, the first validation error, surface bytes
and publication are K operations. Use the returned handle only after the
outer refusal merge. Keep your live builder across the body callbacks,
including compiled effects and the mapped selection program. The
standalone consumer exercises those completion boundaries with explicit
replies. Full arbitrary-file lowering still needs their actual providers.

For the 2,116 waiting Sites lines, shared/cli_sites.lsrk already carries
origin IDs, source IDs, authored spans and folded token links of kind 10.
Use the private lease at phase 41. Only read it once cl_cli_result_find
succeeds, with the generation and high word it identifies. The builder
reads node, use and region counts from the admitted Plan tables.

## Group handoff after aa4e82d684

### components and expressions

The syntax owner supplied CsExpandedView, CsThunkView and cs_expr_equal.
Use shared/thunk_index.lsrk with the staging and buffer recipe in
EXPORTS.md. It fills the instance and span buckets from the expression
itself and compares the syntax bodies using the owning lease. The
declaration span can differ. The draft must be sealed. The producer
still needs to populate substitutions, slots and lifted declarations.
Keep callback-based cl_equality_reply when the only input is a native
expression reference. A projection cannot reconstruct lost occurrences.

### attributes, anatomy and warnings_content

For the guard path request use shared/route_lower.lsrk with the path
and guard operations in EXPORTS.md. cs_guard_root_resources is still
requested from syntax. A ClCheckedRegion identifies a live reader.
Neither its index nor a ClLocalScope entry establishes a Ref::Derive
or an inferred condition. Keep the arm and declaration requests open
until the component frame carries the actual tag, index and type.
The current checked lookup consumes the file revision and active
scope. It cannot infer an absent expression from the name table.

### collections and vocabulary

The ClCliBuild publication retains the same builder as the lowering
job and checks the sealed input on return. It does not derive checked
element attributes, origin operands, class-expanded style hosts or
font clients. Keep the existing collection/account and style requests.
The ordered view walk preserves empty branches. Use the original use
ID for a repeated Attr and carry the typed expansion separately.

### design, design_rows, assets and params

Keep the before and current scan owners separate. Use the published
range probe with the original component identity. It takes nonzero
materialized design handles. Folded tuple checks and token naming
still need the Forma and kernel inputs. A multi-window file reader
cannot turn a u32 CsFile table into a wide declaration table.
Retain u64 page and read offsets for the asset visitor and keep the
wide syntax index request outstanding.

### styles and sites

Use shared/fold_sources.lsrk after each longhand has its original
written name, value and source. It stores both same-state contributions,
removes attribution from compiler metrics and passes the chosen branch
IDs and condition to the sites selection walk. The adapter still needs
the typed value and conditional-expression constructors and the final
attachment to the element's live selection program.

### contract/cli callback imports

Stage the current CLI directory as one unit. effects_ops.lsrk now
exports cl_mark_compiled_effects from sources, and sites_ops.lsrk
adds the selection program, steps, row, unwritten, choose and guard
operations. Use the same Plan strings, tables and body stores across
these callbacks. oracle/cli_steps.lsrk shows the effect substitution
and module replacement, plus one mapped selection sequence. A pending
declaration still requires the live expression, scope and clone.

The CLI package check now also consumes three complete outputs of
contract-lower. See oracle/cli_checked.lsrk for the call sequence with
a one-sided assertion, two distinct body ranges or an empty pages list.
Keep the Plan constructor's schema digest and compiler identity from the
same deployment. The test only reads the expected bytes after the outer
job has finished.

## Folded parameter probes

### params

Use [shared/param_folded.lsrk](shared/param_folded.lsrk) after a checked
Forma probe has finished. The [import recipe](EXPORTS.md#folded-parameter-probes)
uses the original Forma loan, base checksum and table modules, and
the frozen ClFolded. The two bucket ranges replace the token map and
icon set of Folded::new. Lookup returns the first value for that tuple
or the first matching icon. The override table replaces set_by and
cl_folded_site selects the written, first override or default span
and the range flag. Keep the table local to the folded_in call. Feed
the original bits to range comparison. An empty successful fold has
a nonzero header, unlike a pending or refused probe. The checker
still needs to populate actual fold values for materialized designs.

## Coordinator build on aa4e82d684f

The root `./check.sh build` mode is in 2b15bddab0. This commit applies
independently to aa4e82d684f. A clean clone with this change alone
built all 589 production inputs on both targets with Lean in 263.06 s
from an empty cache. It leaves all test drivers and Rust out of the
build. See [the recorded run](research.md#build-mode-on-the-integration-snapshot-alone).

## File token caches and row candidates

### params

Import [shared/file_tokens.lsrk](shared/file_tokens.lsrk) for FileTokens
and the name payload of Tokens::from_parsed. The
[recipe](EXPORTS.md#file-token-caches-and-row-candidates) stages the
token_ops sibling. Use cl_file_tokens_names after the design decision,
cl_file_tokens_read for the saved pairs, and cl_file_token_kinds on
the actual tags expression before cl_var_tokens_refusal.
cl_file_tokens_own consumes the triples your authored scan publishes.
Use cl_file_literal_find for the membership test in carry_view.
The [examples](shared/file_tokens_test.lsrk) call your rewrite and
refusal operations directly. The checked attribute writer, general
Forma check and caller expansion still need their producers.

## Element attribute callback

### params

Import [shared/element_attrs.lsrk](shared/element_attrs.lsrk) for
rewrite_element_attrs. The [recipe](EXPORTS.md#element-attribute-callback)
gives the view traversal and checked publication sequence. Feed the
original view to cl_element_begin or give it the checked loan and
expanded view. The ordinal and attribute arrive together. For a
successful rewrite, stage an Attr with the new expression and original
name and site, then pass its node and fallback pairs to cl_element_reply.
A refusal discards both. cl_element_publish clones only the entry table
when a write succeeded. Directing separate attributes to distinct
replacement bodies keeps expressions shared elsewhere untouched.
The group still needs to build those replacement nodes and filter
fallbacks against the authored span set and earlier rows.

## Integration at 9103dc16d5

### attributes

The shared Plan selector now includes plan_builder_new, region, node
and node_attached. Use plan_builder_node_attached for a PlanRange
already admitted by cl_admit_bindings. Pass its original builder's
tables, cells, capacity, events, expressions and surface. The builder
checks that the range lies within the current binding table. Calling
plan_builder_node on the original items would append them again.
The route, route_param, redirect, route_guard_full, route_split,
route_split_bounds, route_window, route_inspector, set_router and
set_route_{presentation,policy,pages} operations are in the same
join. Keep the existing resource index. General occurrence inference,
scope-dependent inline budgets and the live element's typed events
still require the checked producer. No change to types.lsrk.

### design_rows

The parent installer in oracle/adapter/group_projections.py already
stages assets/oracle/document.rs as src/asset_document.rs and writes
the module declaration. The repaired 612-input adapter passed 534
stock tests and 25 probes. The full checked design still depends on
the Forma request in NEEDS.md. Keep the producing syntax lease and
ClSyntaxUse ID together. After a rewrite use the returned revision
and rebuild the use index. A detached row ordinal cannot establish
the provenance of a new span.

### collections

The first production join at 9103dc16d5 failed LSR0102 at K lines
37198, 37200, 37203, 37684, 37707, 37747, 37748 and 37750 on the
builder constructors, binding table and kernel lookup and validation.
Use production_source(work, *assemble()) from oracle/groups.py once.
It calls collections/oracle/linked.py, checks the Plan declarations
and stages api.lsrk. Params now provides private ks_scale_column and
ks_scale_evaluate. Importing both again caused LSR0202 and LSR0203.
The lead checks all 85 declarations in the two original dependency
sets before using the params implementation for these calls.
No group change is needed.

### assets

The joined source includes the three files in builder.txt through
assets/oracle/plan.py. The font family, stack, sound and profile
writers now have their complete table accessors. Do not append the
builder.txt paths a second time. The 64-bit syntax window, general
inline expansion and job-long font invalidation remain producer work.

### components

The parent selector includes plan_builder_component_def,
plan_builder_component_def_frame, plan_builder_component_use,
plan_builder_component_use_frame and plan_builder_component_slot.
Keep the same builder, strings, types, actions and sites throughout a
frame. Lint folding requires the checked theme-first merge with filtered
params. Do not reuse the motion result for a different input design.
The missing scope and expansion operations remain in NEEDS.md.

### design and params

The same join includes plan_builder_axis, plan_builder_theme_token
and plan_builder_theme_entry. It retains a single forma_parse from
grammar and the design, folding and materialization modules supplied
by the base manifests. The sibling form remains forma_inputs plus
forma_parser. A first Wasm build rejected public forma_materialize.
Both it and forma_probe_fold now stay inside the flat module, as in
the params recipe. Shared input handles cannot synthesize checked
values, profile flags or a prior expansion. See the later scale batch
publication for declared names and by_column.

### anatomy, controls, expressions, groups, term, vocabulary and warnings_content

Keep the published record layouts. The anatomy view request is
satisfied by shared/views.lsrk. The active design, instance ancestry,
return masks and checked tuple and scale replies still need their
producers. Expression visits remain appended exactly once. Scoped
dataset compilation needs the active checked expression and builder,
including the load scope and name and entity IDs. Continue using
the checked style callback for part colors. Controls and term share
the identical base 007 files. The warning schema helper is already
a styles dependency. Keep the schema order even when a group lists
the same helper in base.txt. The generated token consumer again
matches the recorded mutation inputs byte for byte.

## Graphics, design, params and design_rows after 9103dc16d5

### graphics, design and params

For svg.rs 459 import ClPool, cl_pool_begin, cl_pool_add, cl_pool_find
and cl_pool_text from shared/pool.lsrk. Supply the unchanged vendor/base
text.lsrk and checksum.lsrk as siblings. Keep the pool and its private
Arena[u8] and Arena[u32] with the same generation's ClThemeStore.
Intern names, roles, defaults and tuple values before cl_theme_add.
Drop all of them together. The consumer example is test_cl_pool_theme
in shared/pool_test.lsrk. It resolves the alias to the constant,
copies its default and distinguishes a theme with a tuple.

Replace the projected theme byte scan for each nonempty component
with cl_pool_find and cl_theme_find. On a hit check cl_theme_count,
reject a positive count and ask cl_theme_value for mode 4294967295
to copy the constant via cl_pool_text. Reject the missing ID before
calling cl_pool_text. The splitter and message stay in graphics.
The same pool can hold parameter spellings. IDs refer only to their
job and must come from the same pool as the queried store.

### design_rows

The direct shared controls test still passed seven words for one
element. After the positional range change, test_cl_cli_rows_controls
returned false on all three arms. The fixture and EXPORTS now use
eight words and check refusal of an out-of-range exclusive end.
No group change is needed.

### attributes

The route sibling check stopped with LSR0102 in route_ops.lsrk,
line 228, unknown PlanCode. cl_routes_guard_row now builds that
span. The lead stages its import from the Plan records sibling.
All four route cases and the guard and rollback probes passed in
isolation. No change to attributes or the frozen declarations.

## Parameter visits and scoped names at 9103dc16d5

### params

For params/rewrite.rs import ClParamPart, ClParamAt, ClParamIssue,
cl_param_source_parts, cl_param_at, cl_param_visit and cl_param_message
from shared/param_visit.lsrk. Stage rewrite_ops.lsrk via
oracle/shared.py stage_param_visit. EXPORTS.md gives the call order.

Replace source_projection's recursive callback dispatch with the
ordered ranges from cl_param_source_parts using the existing
cl_params_parts actions. Keep the sealed revision until the last
range is consumed. cl_param_at combines the range with the K
occurrence flags, span and template context. cl_param_visit replaces
the named closure and written callback for one text, including
defaults, options and row computations. cl_param_message renders
unknown and row scope diagnostics. Preserve the two-pass error
order and distinguish absent from explicitly empty identity.

These operations do not synthesize missing binders, expanded argument
sites or checked roots. Keep the syntax edit private until all visits
complete and publish with the original occurrence and revision.

## Collection diagnostic arguments at 9103dc16d5

### collections and vocabulary

Import ClCollectionArgs, cl_collection_args and cl_collection_report
from shared/collection_args.lsrk. Use stage_collection_args for
collection_ops.lsrk and stage messages, types and base text as in
EXPORTS.md. Keep the packed result and key kinds from the same
cl_check_collection call. Lend site and name rows in authored order.

This replaces the check.inc ID array, attribute ordinal unpacking,
key or container span selection, edge special case and message
dispatch. Template, nested and inset refusals share the same writer.
The vocabulary group still owns its event wording. A successful
write consumes the request and a failed append leaves it available.
The job still needs the actual spans and inferred key display.

## Active element, targets and control roles at 31a620780c

### attributes, controls and tags

Use shared/element_scope.lsrk with pool, types, base text and checksum.
stage_element_scope(work) in oracle/shared.py writes element_ops.lsrk.
See the active element section of EXPORTS.md. cl_target_enter saves
the element, surface instance, fonts, typing, interned tag and control
and the already admitted range on a builder-specific stack. The parent
frame survives a nested callback and is restored by cl_target_leave.

cl_target_select replaces the standalone target ordinal lookup and
pre-lookup special dispatch. Use cl_target_current before lending
the frame to typed_value or check_style. cl_target_handler reads the
selected descriptor's event from the catalogue and uses the active
control before action lookup. cl_target_placeholder calls the field
provider with the same control and presence bit. Keep the existing
attribute checks for inherited rows, global title and unsupported
targets. Nested frames do not create or admit a second Plan batch.

## Class expansion and layout traversal at 31a620780c

### vocabulary, assets and design_rows

Use shared/host_rows.lsrk and views.lsrk as in EXPORTS.md.
cl_host_targets writes the name and description ranges for the
sorted output of cl_icons_targets. This replaces building the
descriptions in the Rust adapter. cl_host_walk replaces projected
parent widths and Rust Rows::of. Lend the same source IDs and class
list as design_rows. The design expression range counts triples.
The tags expression range counts words. The new walk joins them by
attribute ordinal, includes duplicate declarations and preserves
the original span, line and written flag for cl_style_hosts_undrawn.

### anatomy

The SVG bytes from cl_host_walk include the svg root and its
descendants through every branch list. Use these by preorder node
for inherited SVG context. Still apply the node type check on a
standalone SVG primitive. Keep the existing placement path and
cl_filter_class for the slot pass. Its last-definition and surviving
rules differ from the host lint, which visits all declarations.
The checked current and previous tuple results still need Folding.

## Origin callbacks and private storage at 31a620780c

### collections and entry

Import ClOriginJob and the cl_origin_open, cl_origin_prepare,
cl_origin_named, cl_origin_read, cl_origin_draft, cl_origin_finalize
and cl_origin_header operations in shared/origin_job.lsrk. See
EXPORTS.md for the two sibling imports, buffers and reply rules.
The six-word write order and read, statement, span, slot and draft
formats are unchanged. Supply interned result names alongside writes.

The service binds the frozen ClCollectionOrigin and ClOriginState
to a sealed CtFileLease, one builder and the active table handles.
Use it in place of initializing the Rust origin vectors, collecting
write_bound names separately and constructing a fresh finalize
array with constant generation and serial. On status 3 lend the
same builder to the operation in job.pending. A reply is required
even after cancellation. Complete before cl_origin_header. This
does not supply the missing CollectionPlan operation, the authored
expression producer or an implementation of the caller's callback.

## Dataset binding publication at 31a620780c

### vocabulary, expressions and elements

Use ClDatasetWriter and cl_dataset_write_begin, cl_dataset_write_key,
cl_dataset_write_reply and cl_dataset_write_finish in
shared/dataset_writer.lsrk. See EXPORTS.md for staging and status
codes. This replaces the Rust key interner call, Asm::str, member
count and NativeProps emission, code interning and per-row publish
in dataset_bindings. The provider still has to emit each actual
expression at the active scope on the borrowed PlanAsm before
returning its checked type ID. Keep the labels and patches relative
to the whole dataset. Use the existing cl_admit_bindings and
plan_builder_node_attached for the entire element, including the
new row. Do not copy the projected row back into a second batch.

## Vocabulary and class diagnostics at 31a620780c

### vocabulary, diagnostics, transforms and tags

Use cl_hint_tag and cl_hint_open in shared/hints.lsrk for the builtin
descriptor or native module path and the open-set explanation. Call
cl_hint_refusal instead of requesting the synthetic Boolean in Rust
and calling both lint functions there. See EXPORTS.md for the scratch
layout. It retains both diagnostic IDs through the shared message
store. The caller still owns the original span and any Rust decoding
of the returned descriptor. Use the existing host traversal for the
style_hosts pass.

### styles and controls

Use cl_hint_class in shared/hints.lsrk for declaration validation.
It answers the three requests of cl_styles_class_check using the
fields and diagnostics group operations. This is the K equivalent of
the loop in styles/oracle/adapter/class_check.rs. The isolated styles
adapter still needs the provider loop when those groups are absent.

## Scale batch at 31a620780c

### params and theme

Import ClScaleBatch, ClScaleInput, ClScaleValue, cl_scale_new,
cl_scale_input, cl_scale_declare, cl_scale_lookup, cl_scale_by_column,
cl_scale_distinct, cl_scale_location and cl_scale_message from
shared/scale_batch.lsrk. See EXPORTS.md for the buffer sizes.
Use these in place of LowerCx.scale_declared, column_pairs and the
per-column loop in params/oracle/adapter/columns.rs. The table keeps
the original span, authored bytes, column bounds, first failure and
invalid shadow text for the current design. Use one batch per token
over all tuples. It uses the group's kernel and shadow providers.
The owner still supplies the checked tuple inputs and any registered
color profiles. No frozen declaration changed.

## Motion names at 31a620780c

### params, graphics, styles and theme

Use ClMotionNames and cl_frame_names from shared/frame_names.lsrk
for each private Plan. cl_motion_load walks the sealed Forma result
for duration and easing values in tuple zero. Lend its pair table
to cl_motion_text and cl_svg_frames. cl_motion_reserve checks a
duplicate before the attribute work. Pass the declaration result
and CSS from cl_svg_declare_keyframes to cl_motion_admit. A successful
completion writes the real Plan table and the graphics name triples.
This replaces the map reconstruction and string copies in
graphics/oracle/adapter/frames.rs. See EXPORTS.md for cancellation
and retries. The checked fold producer and per-parent expression
projection are still outstanding.

## Motion substitution and sites at 31a620780c

### params, graphics, styles and sites

Use shared/timing_sites.lsrk with the existing ClSyntaxUse index,
the frozen ClMotionSite, the timing names from shared/frame_names.lsrk
and the params motion scanner. cl_timing_visit replaces the Rust
motion_visit recursion, pending order and named site storage. Pass
each style attribute, keyframe attribute, element attribute and
component argument occurrence in traversal order. Use the original
component name handle only for an argument, after its read-only
variable pass. A component argument yields sites without edits.
The site carries the authored span and attr name, component or none,
and a count followed by the first-use token offsets. The quoted hole
case publishes inner sites first. See EXPORTS.md for staging.
This uses a checked syntax lease. The caller still supplies the
per-parent lists and publishes the selected syntax replacements.
The motion payload is separate from the CLI link kinds.

## Vocabulary motion provider at 31a620780c

### vocabulary and graphics

The parent now includes vocabulary/oracle/motion.py's selection after
the main production inputs. It compares definitions with the existing
graphics dependencies. The range-returning svg_trim and the standalone
num_utf8 retain private names in this selection. Use motion_dsl_capacity,
cl_dataset_gesture, cl_dataset_shadow and cl_dataset_transition from
the combined ABI. The native integration probe uses the pinned
dataset gesture cases and the group's transition and shadow cases.
The shared shadow reader still needs the individual color answers.
The standalone vocabulary adapter and generated constants stay in
the group's own harness.

## Atom paint and measure storage at 31a620780c

### styles and values

Use ClAtomWork and ClAtomMeasure from shared/atom_rows.lsrk with
the frozen ClAtomStyle. Replace the three vectors and manual span
lookup in styles/oracle/adapter/atom_finish.rs with cl_atom_begin,
cl_atom_prepare, cl_atom_color and cl_atom_pack. A color request
retains the attribute, span and output length while the caller asks
the active style checker. Refusal keeps only the effects defined by
cl_styles_atom_store. The width diagnostic carries the authored
span directly. See EXPORTS.md for the state and byte loans.

## Vocabulary build and editor checks at 31a620780c

### vocabulary and entry

Use cl_render_vocabulary from shared/vocabulary_job.lsrk for the
formatting and table iteration in vocabulary/oracle/adapter/generate.rs.
The K renderer uses the group scanner, the pinned kernel schema and
the host expansion. The build host reads tags.rs, arranges Cargo
rerun tracking and writes only the successful prefix to vocab.rs.
The parent shared check compares the entire result with build.rs.

Use cl_editor_begin and cl_editor_reply with ClEditorJob from the
same module for the stage loop and error-vector ownership in
check_source. The stage is selected by cl_editor_grammar_check_source.
Entry supplies the live file, checked program, analysis and lowering
replies. See EXPORTS.md for the request order and handle lifetimes.
Neither publication claims that the group adapter already uses it.

## Owner replies verified against 31a620780c

### attributes, components, design and warnings_content

The component request is answered in vendor/contract/types/shared.
Import ct_component_begin, ct_component_scope, ct_component_child,
ct_component_find and ct_infer_occurrence from component_lookup.lsrk
alongside checked, lexical and inferred. Replace the per-component
Rust name map and checked type lookup. A miss for a computed operand
requires its exact scoped check before sealing. See EXPORTS.md.

### anatomy, components, design, design_rows and params

Use forma_check_probe from vendor/forma/shared/probe.lsrk after
forma_materialize for each override. It fills the admitted fold
and refusal tables using forma_probe_kernel.lsrk. This replaces
the handoff from Rust design results to K fold rows. Keep the
original designs, rows, vocabulary and bindings through the call.
The shared operation has passed the 32 Forma handoff and probe
cases. No Rust callback supplies a precomputed fold.

### design and design_rows

The resolve implementation in collections/vendor/kernel/style/api.lsrk
matches the current kernel provider. Use the existing sibling and
the ks_theme_bind, ks_theme_color, ks_theme_color_reason and
ks_theme_restore operations in EXPORTS.md for scoped theme values.
Replace the Rust color and role callback. Keep the active profile
and source ranges. A globally empty table cannot resolve local names.

### collections

Use plan_collection_save, plan_collection_save_paged and
plan_collection_save_account from vendor/plan/shared/plan.lsrk
for CollectionPlan. Retain the same generation's ordered sites,
parts, source bytes and account classification. The parent shares
the builder records and checks overlapping codec definitions.
The 57 Plan cases include the origin projection and short storage.

### attributes, anatomy, components, design and params

Syntax has cs_in_apply operation 6 on its private normalizer graph.
Do not pass document handles into that graph. NEEDS.md requests the
same guard-resource lookup on the original shared IDs. Checked
expansion still has an unsupported result for general lifting,
slot children, injection and use under local binders. Discard such
a draft and keep the original file and generation live.

## Syntax imports and guard resources at 31a620780c

### attributes

The request for guard_root_resources in attributes/NOTES.md now has
a K path from the original condition ID. Import cl_guard_names from
shared/guard_names.lsrk beside syntax document and guard_ops. Pass
the authored file lease, its generation and revision, the guard
expression ID and the original document prefixes. Pass the successful
byte prefix as requested to cl_routes_guard_row with the interned
predicate offset and length. Use the resource IDs, pending field
and hold slot it returns. This replaces the resource name vector
in the Rust route adapter. See EXPORTS.md for storage refusal.

### anatomy, components, design and params

Use the syntax owner's shared/expand_views.lsrk and calls.lsrk from
vendor/contract/syntax alongside expanded and document. Start a
fresh cs_expanded_begin and run cs_expand_checked_regions with the
original document and empty errors and regions arenas. Resolve the
instance of a region from its one-based tag. Preserve ordered error
IDs and use cs_expand_actions only for a supported view. Discard
unsupported drafts. This covers the supported source paths with
the existing document layout. It leaves the general expansion
request open in NEEDS.md.

## Decisions at 2eb275736a

### assets, attributes, components, controls, design, design_rows, elements, entry and params

The eight LSR0102 diagnostics and the two scale collisions reported on
the bare assembly have a common fix. Use oracle/groups.py with
production_source(work, *assemble()) or run ./check.sh build. The parent
keeps the asset builder selection and applies collections/oracle/linked.py
before importing records. It checks both scale closures for equality,
then omits only ks_scale_column and ks_scale_evaluate from the generated
API import. Keep types.lsrk and api.lsrk as siblings. Leave group names
unchanged. All 720 inputs on the unmodified integration branch built
with Lean on native and Wasm. Each group can keep its own small check.

### anatomy, components, design, elements, entry, expressions and params

Use the syntax owner's new expand_views, derive, action_roots and
action_kernel under vendor/contract/syntax/shared. Keep document,
expanded and calls with them. Begin with cs_prepare_derives before
cs_expanded_begin. Supply that plan to cs_expand_prepared_tables,
or use cs_expand_checked_tables when no derives need resolution.
Read cs_expanded_thunk, cs_expanded_owner, the one-based region map
and errors before cl_thunk_index. Use cs_expand_action_roots once on
the sealed view. Read its errors again. Discard failed drafts. Preserve
each lease and all six pools through the last occurrence, type or
equality query. Retained calls expand children in their caller's scope.
Remaining unsupported syntax is tracked in NEEDS.md.

Keep cl_component_names_add, cl_component_package, cl_shape_classes
and ClEquality. Accept anatomy's low-word component selection in
cl_anatomy_provided. Associate each button choice with the authored
mark and the expanded use and instance before dispatch. A package
name alone cannot identify that decision. The callable provider must
pass the original span, checked formal binding, argument index and
lexical scope of each call. Keep cl_expr_fragment and the admitted
body arenas live across expressions. No changes to frozen records.

### entry and elements

Both manifests are present. Start with cl_entry_open, use cl_nodes
and ClElementsWalk for the active checked file and build the actual
attribute and handler results at the requested occurrence. Preserve
the inherited arm and assembler. Call cl_elements_attach and use the
node ID from cl_elements_publish for the ClElementStep reply. Under
cl_entry_enter visit the children with a fresh order counter. Restore
with cl_entry_leave and unwind failures with cl_elements_abort. Finish
with cl_entry_finish. Accept ClEntryMemo and ClEntryCapture as private
sessions and the separate stop encodings. Keep expansion and builder
generations together on fallback. The full caller is still missing.
The retained row request in entry/repro/cx.lsrk is accepted. Keep
empty context ranges and the default Left at zero and CL_NONE absent.

### attributes and controls

The joined builder supplies plan_builder_route, route_param, redirect,
set_route_policy, set_route_presentation, route_guard_full and region
with the same plan_builder_ prefix. Use cl_routes_expand with the
original expression, ClRoutePiece arena and live inference and
assembler. cl_guard_names accepts the original document loan and
passes the name bytes to cl_routes_guard_row with the predicate
offset and length. Keep region replies in this builder. Do not copy
an occurrence or a builder index between expansions.

### assets, design and design_rows

Keep ClAssetCatalog, the interned key owner, ClResolved, ClTarget,
used names, refusal lists and retained slots with the job. Reuse
the catalog as cl_font_store_add appends. Keep original target
ordinals. Use cl_theme_scan_fonts and cl_theme_scan_font_row with the
same ClFonts through grouping. Supply the actual physical style IDs
and ancestor order to cl_rows_ask. For operations 8 and 9 pass the
requested use list or error to cl_assets_row_fonts. Resume the
returned operation and call cl_row_check_publish on completion.
An isolated font query has no row to publish. Keep ClAssetWindow
for byte and row windows. Wide syntax and XML requests are in NEEDS.md.

### params

Use forma_materialize and forma_check_probe for each selected override.
Inspect the error count before cl_folded_index and cl_folded_find.
Only that checked generation can answer cl_range_next. ClCliFold alone
describes the request. The source metadata and remaining probe inputs
are tracked with Forma in NEEDS.md. Preserve the original value spans.

### term

Accepted cl_termination_emit over cl_emit_warnings and the live span
table. All nine paths are complete or replayed. Keep the original
span handle for a private expression ID and the two pinned static ID
mappings in the Rust conversion. A shared ClTermFinding writer is
appropriate beside cl_messages_write. The parent preserves the prior
term campaign and requires a fresh external report. Please add a mode
to reuse every unchanged mutation receipt. An empty TERM_MUTATE still
selects the whole group. Use --fast, at most 40 faults and two jobs
for each changed file.

### vocabulary

Keep cl_dataset_commit on the live builder and reserve cl_dataset_overlay
for the Rust caller. Use cl_roles_words with the checked style bit, first
with css false and then true. Use the actual profile table, overrides
and design generation for color resolution. Keep tag projections with
the adapter. The parent includes the motion and dataset entries.

## New stores at 6af607bf61

### anatomy, elements, components and entry

Import [instance_parts](shared/instance_parts.lsrk) beside element_scope
and anatomy_store. Use cl_instance_part at the native decision, once per
active frame before its children, in place of calling cl_parts_decide
separately. This preserves the first pending error and the declared mark
across repeated uses. Resolve a later query by generation, builder and
frame with cl_instance_part_find. Keep the actual attribute range alive.

### anatomy, expressions, components and elements

Import [call_edges](shared/call_edges.lsrk) with occurrences. Publish
each resolved function or action through cl_call_publish with its
direct arguments and ordered formals. Use cl_call_argument for each
parameter read or assignment walk. This replaces a second name lookup.
The checked visitor must still supply the live body and child visits.

### entry, design and design_rows

For entry/repro/cx.lsrk import [scan_rows](shared/scan_rows.lsrk).
Use cl_scan_rows_open and cl_scan_rows_commit with cl_scan_request
in place of the bare bind. cl_scan_rows_find indexes Left and the
Read range. cl_scan_row resolves a grouped row in the same ticket
as the current state.bound. See EXPORTS.md for retries and release.
The group producers still own the original grouped values.

### term

Import cl_findings_write from [term_findings](shared/term_findings.lsrk)
with ClTermSite, ClDiagnostic, ClMessage and ClTermFinding. Lend the
live finding, cell and message arenas with the generation, first zero
and the sites output. This replaces the four-word loop in
cl_termination_emit. Keep cl_messages_write for the diagnostic words
and bytes. The two static ID mappings stay at the Rust boundary.
