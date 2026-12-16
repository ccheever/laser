# Checked source edits

The session ABI is frozen in [types.lsrk](../types.lsrk). A handle in
SesEdit or SesSite is local to the operation owner. No reusable OS
resource or borrowed slice crosses that boundary.

| Rust surface | K counterpart | Owner and lifetime |
|---|---|---|
| Refusal and its five variants, message, diagnostic, no_selection | SesRefusal, ses_refusal_write, ses_edit_diagnostic | Keep the first failure and its optional range until the caller copies the diagnostic. |
| held, SelectedSite, selected_site, StyleTarget, From, valid_offer | SesSite, ses_edit_held, ses_edit_site_refs, ses_edit_site_step, ses_edit_site_text, ses_edit_offer | Borrow current selection, caller, expected spelling and revision from one held generation. |
| Edit with path, before, after, diff, at, argument_replacement and declaration | SesEdit | Own both preimages, overlays and cut until the writer commits or drops. Retain the old bytes for inverse edits. |
| apply, changed_lines | ses_edit_recorded, ses_edit_apply_cut, ses_edit_apply_text, ses_edit_changed_lines | One edit builds the candidate and ordered removed and added lines before publication. |
| check, check_in_capture, check_target | ses_edit_preflight, ses_edit_timing | Borrow capture and plan only during proof. Publish the checked candidate. |
| locate, locate_in, locate_in_capture, locate_in_capture_with_design, locate_in_with_design, locate_at, locate_at_with_design, replay_at | ses_edit_open, ses_edit_locate, ses_edit_before, ses_edit_authored_node | Borrow source graph and component indexes per lookup. Reject a second possible match. |
| Edit::relative, compile_range, place, entry_only | ses_edit_relative, ses_edit_compile_range, ses_edit_place, ses_edit_entry_only | Borrow overlay, map local span and refuse an external declaration on a single-file host. |
| mapped, mapped_with_design, mapped_source, mapped_source_with_design, mapped_source_in | ses_edit_compile and ses_edit_dispatch | Borrow edit or supplied bytes for compilation. Caller owns the validated plan. |
| restored_token_value, compile_refusal, input_refusal | ses_edit_restore, ses_edit_compile_refusal, ses_edit_input_refusal | Return owned value or diagnostic with public path and repair. |
| Compiled, component_targets, argument_edit, excludes_id, literal, IdSlots::new, Calls::new | ses_edit_candidates, ses_edit_component_target, ses_edit_argument_prepare, ses_edit_argument_finish, ses_edit_excludes, ses_edit_literal, ses_edit_domains, ses_edit_capture, ses_edit_get | One source graph owns authored calls, literal indexes and use projections until proof. |
| stage, stage_text, stage_text_for, Staged, commit, WriteError, From, Drop | ses_edit_stage and ses_edit_commit, continuation and cleanup | One writer holds the claim until rename or release. Check the original bytes at staging and again at commit. Drop an unpublished temporary before releasing its claim. |

[Coverage](coverage.csv) records the
implemented portions. The test module stays in Rust.

## Private entry points and helper ownership

The helper names on the right in this table have the prefix
`ses_edit_`. A single K operation can serve several Rust entry points.
The adapter forwards optional inputs and borrows, then copies the
selected result into the Rust return type.

| Rust implementation | K operations | Responsibility |
|---|---|---|
| parse, nodes, Targets::read, Targets::only, may_name | recorded_failure, walk, may_name, pick, explain | Read projections in authored order and report ambiguous locations in that order. |
| SourceFiles, locate_in_with | files, rank, open, read_file, before, mapped_site, admit, locate, publish | Order tree handles, resolve the selection and publish one candidate or the first failure. |
| literal, style_text, expectation_refusal | styles, offer, css, format, expected, expectation | Request style writes and report a stale spelling with its coordinates. |
| apply_to, header_end, element_attrs, remove | element, property, header, apply_cut, apply_text, remove | Select one property, cut and removal ordinal. |
| offset, byte_range, line_start, line_end, removal_range | offset, line_start, end, removal | Convert spans to original byte extents and trim deletion ranges. |
| proves_edit, same_except_property | proof, structure | Request parsing and removal in order, then compare the remaining structures. |
| declaration_at, element_at, replay_at | authored_node, recorded | Restrict replay to one admitted declaration or literal. |
| compile, mapped_source_in | compile, dispatch, timing | Order the overlays, select a compilation operation and preserve diagnostics. |
| same_start, nodes_at, value_instruction, single_value | nodes, value, single | Find nodes at a mapped start and read one instruction only. |
| id_excludes, reads_style_name, numeric_argument | id_excludes, reads_style, numeric | Decide exclusions using the slot domain, style reads and parsed expression kind. |
| check_preimage, source_write_error, file_error | reply, file_error | Compare the expected image and choose the path, failure class and message. |

## Stage protocol

The K implementation in stage.lsrk lends a seven-word private continuation
to the driver. Start once on zeroed storage. Each request carries the
current operation and serial. Only a matching completion advances it.
After a short write the cursor selects the remaining tail. Drop sends
cancel at the staged boundary. Commit rereads the source before issuing
rename. A missing source and a changed preimage both mean Moved. An
absent candidate during rename means Failed. Cleanup errors leave the
first diagnostic intact.

Run `./check.sh` here to regenerate the Rust oracle, exercise the host
adapter, replay the frozen cases and reject each seeded fault. Use
`./check.sh k-only` for the replay and both builds without Rust sources.
The independent registry and platform file handles belong to the host.

## Byte ranges and diffs

lines.lsrk accepts one-based byte columns. It trims a complete line only
when both sides of the removed attribute are Unicode whitespace. Inline
removal consumes ASCII spaces and tabs from one side. Candidate assembly
and signed diff rows take a half-open range. Every emitted row ends in
LF and starts with its sign. A short output span returns -1 and publishes
nothing. The adapter supplies the loan and decodes the final rows.

`./check.sh bench` measures 50,000 changes across eight lines, including
the owned line strings. The full check compares a million generated
edits with the private Rust functions and rejects skipped adapter calls.

## Component calls

Each lookup borrows one graph generation. Rust lends the whole parsed
node walk with file rank, line, column, kind and argument count.
K selects uses, saves the spans and argument extents in SesCallSite,
counts visits before deduplication and publishes ordinals into the
original walk. Rust retains the borrowed nodes for lookup and invokes
the requested callbacks. K sorts a permutation of the row
numbers in place, breaking ties by insertion order. Binary lookup
returns the last equal row plus one, or zero when absent. Release
the permutation with the graph. The original component test contributes
its 50 and 400 use sources. The oracle checks every returned borrow and
records the ordinal and the number of visits.

The implemented writer now uses [the shared source image](../EXPORTS.md).
ses_edit_capacity and ses_edit_image allocate ranges in an opaque loan
and store both versions and both paths. ses_edit_writer and
ses_edit_resource build the implicit holder and lease resource names.
The host carries the OS handles and projects returned byte ranges.
The differential harness tests the automatic holder against the live
registry as well as the explicit holder traces. It disables each ABI
call and independently replaces its result after the call has run.

## Written attributes in a live syntax tree

The separate K consumer in oracle/attribute_test.lsrk exercises
ses_edit_written from attribute.lsrk against Contract's unmodified
shared/document.lsrk and the lead's SesSourceFile arena. The capture
uses the syntax lease generation as a unique tree handle. In the
original node walk, match the mapped line and column of an element
and take its first written attribute with the requested name. A
non-element or stale capture returns 0xffffffff. A redirected
attribute keeps the original node ID. The name scratch loan needs
only the length of the requested property.

Run this group check or its k-only mode for three additional cases
on native, sanitizer, Pilot and wasm32 and two invalid native and
Pilot calls. This K-to-K consumer uses borrowed arenas on the default
stack. Its cases are separate from the 71 adapter cases. The check
compares the vendored file to the owner's source. This does not yet
replace parsing arbitrary edit text or resolving a live Plan in Rust.

To reproduce the recorded mutation sample, place attribute.lsrk,
oracle/attribute.py, oracle/attribute_test.lsrk, oracle/attribute_bad.lsrk,
vendor/contract/syntax/shared/document.lsrk and ../shared/source_files.lsrk
side by side in an empty scratch directory. From there run
`kmutate attribute.lsrk --root . --run "python3 attribute.py" --jobs 1 --max 48`.
Compare the two exhausted-list changes with mutation-survivors.tsv.

## Recorded declarations

`declaration.lsrk` reads the same source capture and syntax lease.
`ses_edit_declaration_at` checks the pool, generation and revision,
then maps a byte offset to one-based coordinates. The file is valid
UTF-8 on entry. End of file is a valid boundary. Starting inside a
multibyte character is invalid. Only LF advances the line.

`ses_edit_element_at` walks each component view in file order before
the optional members view. The Contract visitor walks the tree in
preorder. The first element at those coordinates returns its original
node ID. A use at the same position is skipped. Absence and a failed
loan return u32::MAX. An invalid traversal stops the whole search.
Use the same lease with `cs_ast_span` to read the authored span.
The independent K consumer exercises this path before a complete
parser and compiler connection is available. The edit row remains
partial.

The group check builds the fixture with
`python3 oracle/declaration_fixture.py`. For mutation sampling, place
its stdout in declaration_test.lsrk beside declaration.lsrk,
oracle/declaration_bad.lsrk, oracle/attribute.py and the two providers
above in scratch. Run
`kmutate declaration.lsrk --root . --run "python3 attribute.py declaration" --jobs 1 --max 24`.

## Header and instruction recognition

The Contract lexer supplies token order, source spans and cooked text.
K skips tokens before the selected head and finds the insertion point
before a final colon or opening brace. The adapter retries a short
scratch loan and maps an absent result to None. It never tokenizes.
Plan's bytecode reader decodes a single instruction followed by Return
and exact exhaustion, preserving float bits. The numeric predicate
accepts a number or one unary minus applied directly to a number.

Standalone builds check the copied Plan and Contract providers against
their owners. The joined build shares the identical reader and lexer
definitions with waits and checks. The large-stack replay embeds the
arena providers in its test module. The production library and shared
tests keep their imports.

## Compiler diagnostics

The host supplies the original error fields. Each related location is
an optional path encoded with a little-endian byte length. All ones
means absent. K chooses the first related file, the embedded absolute
path or the primary file as appropriate for the diagnostic. A request
of -2 asks for canonicalization of the app path. A short loan returns
-1 and a malformed field returns -3. K compares Unix path components,
renders invalid bytes lossily and selects the public repair. An
unrelated diagnostic keeps the entire compiler message.

## Choosing a test ID

The projection in oracle/adapter/expression.rs carries all three
children of each ternary and every template part. A tag and a
little-endian payload length precede each row. The resolver skips
conditions, inspects template boundaries and classifies a match as
literal or possible. K resolves both ordered buckets through the shared
target arena. It requests names only for the sites in the refusal,
then renders coordinates and the original escaped ID. The Debug
writer comes from kernel/style with num's scalar and byte writers.

The mutation runner takes a scratch copy of editing, shared and
oracle/replay_result.py. From that root run
`kmutate editing/binding.lsrk --root . --run "cd editing && python3 oracle/sample.py binding" --jobs 1 --max 16`.
The same driver accepts capture, header, failure, naming and choice.

## Compiled values and source nodes

The value reader shares the unmodified Plan unsettled-code resolver.
A derive projection lends offset, length, owner, unsettled bit and
type. Only the last resolved span is decoded. The 64-hop bound belongs
to Plan. A bad span leaves the instruction loan untouched.

The source map projects path offsets, sizes and start coordinates in
node order. K selects the borrowed file by Unix component equality
and records its mapped nodes in SesCompiled. A query returns all nodes
at the exact line and byte column in original order. Missing source
rows retain their ordinal. The Rust fixture uses the three-call
component program and replaces its random directory with one fixed
root in both the path table and the request.

## State domains

The plan and source graph lend slot declarations, initializer code,
write targets and state rows in declaration order. State rows identify
the file and start coordinates, followed by the enum range or a
sentinel. K matches declarations and populates the shared slot arena.
A written slot may still have a closed enum. An ordinary state can
only supply a domain through an unwritten, single-string initializer.
Late and persistent state stays unknown. The projection retains K's
ordered headers and text spans for the duration of the search.

The fixture extracts all nine programs from
`seeded_computed_test_ids_refuse_only_possible_collisions` in the Rust
tests. It adds late, persistent and missing source variants. Queries
exercise both string and slot references, missing slots and an absent
instruction. A captured slot table is discarded on any short output.

## Candidate proof and publication

The proof starts with an exact prefix and suffix check. K requests a
parse of the candidate, removal of its property, removal of the old
property and a coordinate-free equality check. Each request consumes
only the previous result. A set must preserve the literal spelling.
A deletion must remove an attribute that existed before. The syntax
provider lends the trees, removes the attribute identified by K and
clears source metadata on request. K compares the resulting field
sequences, including exact enum tags, list boundaries and string bytes. The proof cases include changes outside the
cut, a nested child change, a bad parse and insertion into an empty cut.

The candidate loan uses the shared SesEdit metadata and stores both
versions. K checks the cut boundaries, selects the entry or an imported
file and returns the old spelling with its public path. A relative path
keeps separators between the retained components. Rust lends Unix path
bytes and copies the result to EditPlace.

The compile request indexes a private path and text table. K drops
every previous overlay of the edited file, keeps other overlays in
order and appends the candidate. Plain and mapped compilation use the
same ordered pairs. The adapter passes the original entry to the
compiler and reports elapsed time through the existing Rust hook.

For mutation runs copy ../types.lsrk along with the editing and shared
directories and ../oracle/replay_result.py. The sample driver also
accepts resolved, domain, proof, place and publication.

## Collision checks at mapped sites

Contract's CLI resolver reads its eleven tables from the same Plan as
the mapped nodes and derives. Each site is a node ordinal with the
presence bit of its component mapping. K resolves non-component sites,
asks for the static test ID only for a valid view and checks the
binding against the requested ID and slot domain. Contract's K evaluator handles
the static ID from the same resolver view. Only a nonempty collection
with every node excluded returns true. The cursor identifies which
node needs a reply, so a failed match stops the walk.

The twelve Plan captures include 144 exclusion queries from the
original nine collision programs and three variants. The sample
driver accepts exclusion. Shared declarations from Contract are
copied unchanged under vendor/contract/cli. The staging script
uses cli_shared.lsrk for that import to keep the separate Contract
syntax definitions unambiguous.

## Literal bindings and theme reads

The same CLI resolver enumerates every instantiated view of a selected
node. K requires a written style binding for each one. The column and
line must match the selected attribute and the map must report its
exact name. The Plan value reader accepts a single number or a string
without a theme, role or scale read. The authored expression must also
be a string, a number or a number under one unary minus. The adapter
projects the binding flags and written origins for each site and
requested style, then lends the original Plan and source bytes.

The style reader uses the schema ROM, the style owner's theme and
scale scanners, its role matcher, and the original KsSpan. The
staging script selects the named definitions from unchanged provider
files. The private UTF-8 helper has a local name in the joined module
because waits still has a previous version. The standalone style cases
include the original length keyword, colors, comma delimiters,
embedded scale names and Unicode whitespace. The sixteen source
fixtures come directly from the compiler-reader regression in
edit_tests.rs. The oracle compares every fixture at its recorded
position, one column later and with the selected node absent.

The additional mutation subjects are style and literal. The seeded
generator compares Unix path prefixes, lossily displayed file names,
entry restrictions, overlay order and style names on generated inputs.

## Calls from unmodified Rust tests

The full group runner also builds the original edit unit tests twice
in a private Cargo tree. It first runs the stock crate, then installs
the K adapter and a generated binding crate keyed by the native archive
and Rust binding contents. Each successful binding return records its
entry and test thread once, without changing the returned value or the
output buffers. The runner compares the exact successful test names
and records any test with no observed call. These filtered runs measure
the adapter's reach. The unfiltered crate and dependent checks remain
part of the session runner.

## Component targets

The compiler lends the eleven Contract plan tables, their code and
string bytes, and source-map coordinates. Each authored ID carries
its file rank, line, column and encoded expression. ses_edit_candidates
walks the mounted nodes in resolver order, skips string declarations,
rejects disjoint authored IDs and records the alias name and code span
when available. Every six-word row requests details for one component
use. The resolver can need a larger view loan even when no candidates
survive. The adapter retries view and result shortages separately.

ses_edit_component_target reads the argument rows and the optional
static ID. The low word selects the literal or computed bucket, or
zero for an exclusion. The upper word selects a one-based argument
ordinal, or zero to keep the use head. Both alias spans and ordered
buckets are checked by the target replay. The eleven Rust fixtures
include four versions of the addressed Badge, an unrelated literal,
a mutable argument, a declaration literal and computed expressions.
The capture checks the plan and authored source in the same compile.

## Targeted mutation checks

The replay still runs all tests against the complete group before any
targeted sweep. For each changed function, oracle/seeded.py first
checks a smaller graph of the unchanged tests reaching that function.
The command must pass before any refusal on that graph counts. A
missing fast graph, rejected entry or surviving change falls through
to the complete group replay. Each refusal records the failing tests.
The cache key includes the compiler pin, all input K, vendor, recorded
vectors, test scripts and the exact generated program and test source.
Run python3 oracle/test_seeded.py for a small refusal and invalidation
check. The same definition selection is available to kmutate with
`--fast 'python3 oracle/sample.py SUBJECT --fast'`, alongside the
ordinary full replay for the file.

## Static component IDs and argument edits

The evaluator uses the projection from Contract and the engine's K
value stack. ses_edit_static_id resolves the requested node and call.
Its result packs the heap offset below the UTF-8 byte count plus one.
An empty string differs from a missing ID. The host can retry on
scratch shortage before borrowing the answer. No Rust ID evaluator
runs in the component or exclusion adapter.

The 22 argument captures include addressed uses, signed literals,
alias chains, computed arguments, removals and changed preimages.
K checks the declaration, reconciles authored style origins with
binding names, selects one call argument, quotes its replacement and
produces the refusal text. K decides whether to ask
for proof and withholds the signed diff when that proof fails. The
adapter lends the source map, syntax extents and parsed trees. A caller compares the
cut, resulting bytes, ordered diff or refusal and diagnostic range.

## Literal spelling and ordinary edits

K reads the lowerer's style index and codec tables. A finite numeric
value keeps its submitted spelling only when the Contract lexer consumes
one complete unsigned number after an optional minus. Otherwise the
base decimal writer spells the number. K requests CSS validation for
eligible strings. The adapter still calls the Rust style parser for that
request. The 129 typed cases check both acceptance and exact output.

On a parsed file K selects the element and written property, or the
last header line on insertion. It asks for compiler proof if needed,
checks the expected spelling, chooses the byte cut and writes the
replacement or refusal. On a stale spelling the diagnostic carries the
file, byte extent and character location from Diag. The 31 ordinary
edit cases compare the resulting edit, location and signed diff or the
complete refusal. The Rust adapter still lends syntax data and performs
the requested parsing and expression removal. K compares both projections.

## Selection and refusal diagnostics

A mounted answer belongs to the caller. K selects the borrowed mount
or a static reason for the four absence variants and stale identity.
The adapter interns each static error once for the Rust return type.
A refusal has one of the five tags in declaration order. The shared
writer retains the message, validates the optional range and chooses
the diagnostic rule. The sixth diagnostic input represents a missing
selection. K emits the message, ID, loss, repair title and each command
argument. The caller projects those slices to a Diag object and lends
the exact range when requested. Twenty-four diagnostic captures include
empty, multiline, non-ASCII and embedded NUL inputs. Six selection
captures cover the mounted, absent and stale variants.

## Component proof and publication

The declaration lookup returns a one-based attribute ordinal, with
bit 32 set when the property takes an unformatted test ID. The
argument job borrows the alias from the plan. It stores the chosen
argument ordinal, spelling extent, token length and candidate length.
The adapter may grow scratch on -1, -2 or -3. K distinguishes missing
data from a computed property, refuses removal after reconciling its
origins, compares the present spelling and checks the untouched prefix
and suffix. Only code 9 requests syntax proof. A failed proof returns
-7 with no published diff. The two proof outcomes and retry on short
diff storage are replayed with each accepted edit.

## Revalidating the selected site

The host loans UTF-8 paths, length-prefixed row keys and optional use
numbers. ses_edit_site_refs assigns ordinals by first occurrence within
each of the three domains. Missing keys differ from an empty list. Use
ID zero differs from absence. A malformed loan leaves the eight result
slots unchanged. K checks the supplied declaration before
asking for the source graph. It verifies the presented revision before
resolving a held identity. Only the matching place, keys and use may
advance. The shared SesSite capture selects the held caller or the
revision of the mapped caller. The adapter returns the original
source identity for a held caller, including its saved slice.

The 21 captured cases include a missing caller, unresolved declaration,
stale revision, identity mismatch, changed component use, empty and
missing labels and maximum node number. They compare the diagnostic
ID and message or the label and selected row. The Rust comparison also
checks the complete place, revision and selected caller. Resolving a
source revision still calls the authored graph.

A second replay checks the eight ordinals for each capture and eight
additional packets. These cover different key boundaries in the same
concatenation, repeated byte strings across domains, missing and empty
fields, and zero and maximum use numbers. All 24 sampled mutations
of selected_site.lsrk were rejected in the 1,330-answer replay.

## Original Rust tests

The release run filters exact-session to edit:: on the original
source and the linked scratch tree. The 743-vector run passed all 30
edit_tests.rs cases and the component test on both. The test names and
generated entries are in [the trace](oracle/history/743-tests.json).
The recorder logs successful returns once per test thread and binding.
The runner also checks the names against the original file and fails
if a test never returned from K. The trace measures reachability.
The [current audit](oracle/adapter/audit.py) also checks which Rust
bodies remain unchanged after installing the adapter.

The 692-vector component sample left six survivors. The focused run
covers short view and result buffers, alias failures, disjoint IDs,
truncated requests, malformed names and exact end offsets. Its 38
unchanged tests passed. Five survivors were detected and the remaining
strict start check is documented in mutation-survivors.tsv.

Five argument mutations survived the same 692-vector sample. Three
focused tests reject each mutation, including both possible changes
of the coordinate disjunction. They cover aliases at different byte
offsets, an empty unquoted string, malformed name loans, partial
attribute rows and trailing dots in the application path.

## Recorded edits

The direct Rust adapter runs apply and replay_at against both trees.
K filters the ordered candidate list to its admitted literals, keeps
duplicates ambiguous, and maps byte starts to authored element spans.
Mapped points use the same search with source line and byte column.
A caller can select the second of two identically labelled nodes by
place. The source prefix must end at a UTF-8 boundary. The syntax
provider supplies the preorder walk and parser error, if any.

The 33 added answers include five literal decisions, one parse error
and 27 positions. The adapter compares the complete edit or refusal.
The standalone cases check the selected node, each span word, literal
admission and refusal text. Earlier apply cases exercise the edit
writer independently. The 776 answers matched and all 839 standalone
tests passed on the three native arms and wasm32.

## Choosing a proof removal

For a parser-owned tree K walks a preorder projection. Each row has
a full span, a node kind, an exclusive sibling list end and the
attribute range. A match on a non-element without arguments ends
that child list. A matching element or component use ends the search
even when it lacks the requested written name. K returns the two
one-based ordinals. Rust executes the removal, fetches expression
extents and performs the requested span erasure and structural
comparison on the syntax provider's objects.

Thirty captures record exactly which attribute disappeared in the
original component fixture. The 806 answers matched through generated
bindings and 871 tests passed on native O3, ASan/UBSan, Pilot and wasm32.
The spelling tests cover every short output length and a logical
quote end above u32::MAX. Three of the five earlier spelling survivors
now fail. The other two give equivalent results on every capacity.

## Selecting a source

The graph adapter lends a captured set of contracts, syntax and
compiler objects. K checks a held revision before file selection,
chooses declaration lookup or ID discovery, asks for a pre-edit
compile to filter possible collisions and checks mounted sites.
The caller check precedes the declaration check. A successful
argument proof publishes its own edit. Otherwise K requests the
mapped element and checks that its path is inside the app. A written
property needs compiler admission even when it looks constant.

Forty additional location captures include four different component
bodies, stale names, revisions and ranges, an overlay and an authored
computed argument. The full adapter compared all 846 answers. It
compares the path, preimage, candidate, diff, source and replacement
coordinates and replacement, or the diagnostic and range. The K
replay checks the decisions on captured places and names. Provider
failures before contract enumeration are compared by the adapter.
Rust still supplies the authored graph, compile session, parser and
the operations on their owned objects.

## CSS offers

K chooses whether an offer needs a typed value. It uses the original
kernel style row policy for text acceptance and the style provider's
shorthand scanner. The caller lends a single StyleProps through all
attempts. K rejects color roles, asks for the platform metric text,
checks whether that unsets this row and requests a dynamic style write
only when necessary. Failed shorthand attempts preserve earlier writes
while K advances to individual parts. The external style implementation
still supplies platform metrics and the dynamic write operation.

The additional 96 CSS cases include failed writes, inherited rows,
empty text, color roles, comma and whitespace boundaries and nested
functions. The adapter matched 964 answers including 22 more typed
inputs. All 1,035 tests passed on each native arm and wasm32. The
older 692-vector sample left six ordinary-edit survivors. All six
fail the new boundary tests. Of eight value survivors, three were
in the replaced local F32 table, four now fail and the remaining
non-style guard is equivalent for this pinned vocabulary.

## Undo and diagnostic locations

The spelling returned by ses_edit_restore is a byte loan into the
Forma packet. The caller copies it before releasing the parser
storage. K parses the restored design once, builds the vocabulary
from schema colors and the CSS role table and resolves a declaration
using Forma's name index. K returns zero on invalid, ambiguous or
absent input. Codes 1 through 5 request more parser scratch, packet
bytes, vocabulary bytes, name storage or diagnostic bytes respectively.

The captured source owner lends a public name and a text when present.
K compares path components and chooses the edited image or captured
text. It converts the byte columns using the same inclusive newline
rule as Shift, then asks diag to clamp to a scalar boundary and
compute the public line and column. Unknown files and zero coordinates
have no range. The 1,042-answer comparison adds 30 restored spelling
cases and 48 diagnostic locations. All 1,116 K tests passed under the
three native arms and wasm32.

The archived 692-vector publication sample rejected 20 out of 20
changes. Eleven of 20 static ID changes survived that sample. The
39 candidate tests on the 1,042-vector build rejected ten of the
eleven after adding malformed view, short buffer and empty spelling
cases. The remaining equivalent bound is in mutation-survivors.tsv.

## Compilation order

The preflight continuation requests lookup, entry validation and
plain compilation in order. A lookup or entry failure already has
the requested refusal. A compiler failure requests translation before
returning. Only the successful path can publish the candidate.

For a new mapped session the K dispatcher installs held texts before
the optional design. A borrowed session keeps the caller's overlays.
K requests development provenance and selects the first diagnostic
or publishes the plan with its authored path. The Contract provider
owns the compiler session and its plan. The adapter compares the
returned path and compiled sources on success, and the pass, ID,
message and span on failure. K replay checks the operation sequence
against the captured provider outcome. A separate location and entry
probe identifies the failure stage independently of the refusal text.

## Mounted source failures

A mounted edit needs a resolved view, a mapped use and a matching
local call. K checks those before containment in the graph root,
then checks the public name and binding. Failure to locate a call
takes precedence over an external root. Unmapped candidates skip
publication. A refusal at a call may end on a different line from
its start. The endpoint uses the final token's end column.

The 24 failure probes use four component bindings with six missing or
inconsistent source projections each. Three additional cases compare
the complete call range. The 1,110-answer adapter matched stock Rust.
All 1,187 tests passed on O3, ASan/UBSan, Pilot and wasm32.

## Node order

The Contract provider supplies borrowed nodes breadth first with
the optional members roots at the front. Each child list is a slice
of the next level. K validates that the slices partition all nonroots
and exclude cycles. A stack walks each component in preorder, then
the members block. The published indices address the original nodes.
Tests compare pointer identity and order with Node::walk. Five probes
move the final component to the members field to exercise nonempty
views there, which the current source grammar disallows in a members
block. A sixth fixture uses a real members declaration with no view.

## Call file keys

K searches the ordered path loan for the source rank used by the
call and mounted target indexes. A leading dot, a root and a parent
are distinct Unix components. Other separators and interior dots
follow the source index reader. A positive reply encodes rank plus
one. The 32 captures include absolute, relative, empty and non-UTF-8
names. A million generated lookups agreed with Rust binary search.

## Opening the source graph

K first requests root canonicalization. A root failure includes
the original path displayed with replacement characters. K joins
the entry name to the resolved root and requests each overlay path
in order. A failed overlay lookup keeps the supplied bytes. Only
after all paths have been accepted does K request the held graph.
The host performs filesystem operations and the graph provider
retains the captured files. On short storage the pending request
and overlay index stay unchanged. Retry uses the same completion.

## Publication spans

K returns one offset pair with a checked edit. For a mounted argument
the pair borrows its replacement from the new source after checking
the preserved prefix and suffix. A direct edit instead borrows the
declaration span from the preimage. Missing extents fall back to
the element head. Twelve graph results compare these ranges and
replacement bytes including multiline and CRLF declarations.

## Structural proof

The Contract provider supplies the candidate parse, the selected
removals and the span visitor. After the requested name and location
reset, the adapter borrows the two trees independently. It projects
each into a pair of word and byte loans. Discriminants, optional
presence and sequence lengths preserve the shape. K compares scalar
values and string boundaries, including IEEE equality for numbers.
It handles negative zero and refuses NaN. No Rust equality result
enters the adapted proof.

The borrow readers are generated from the vendored Contract K schema.
They destructure the Rust records and variants exhaustively, so the
compiler checks the projection against the pin. The regular equality
operation for retained compiler files skips design fields and retains
names and spans. The editing proof keeps design fields and clears
names and locations before comparison. Fourteen comparisons come from
actual property removals. Nine more probe equal-size changes, different
branch data, number spelling and CRLF. All 1,195 adapter answers matched.
All 1,277 tests passed on native O3, ASan/UBSan, Pilot and wasm32.

## Source compilation and timing

The source capture loans its ordered path and text pairs. K requests
each overlay once, then the optional staged design and a mapped build.
Only a returned plan or compiler error can finish that request. The
adapter keeps the borrowed plan and source map alive for the edit.
Twenty-four captures use one or two sources with and without a design.

The host clock and event sink are external. K chooses when to start,
whether to emit an event and the exact label and work object. The
oracle runs a separate child with a temporary timing log. It checks
the clock fields are numeric and compares only deterministic fields.
Eight observations cover success, failure and disabled measurement.

The 1,110-vector sample archive contains 100 attempts. The preflight
and dispatch runs rejected every fault. The other three files had
eleven survivors. Five involved guards since removed or combined.
The exact storage, role lookup, bad grammar, empty path suffix and
invalid span probes rejected all six remaining changes on rerun.
The two selected-site order mutations from the next sample were
also rejected by test_ses_edit_site_call_order.

## Computed target order

Before adding mapped component uses the compiler must rule out
unrelated computed declarations. ses_edit_excludes returns one bit
per source handle. ses_edit_retain validates the bits, checks the
output capacity and returns the stable subsequence of source indices.
The adapter moves each borrowed row to its K-specified position.
The indices increase strictly so a move never displaces a later input.
The harness runs the original retain expression on captures of 12
plans for three requested IDs each. It compares all surviving indices.

The first 80 samples archived at 1,195 vectors cover notices,
selected sites, recorded edits and property removal. The notice
and recorded-edit runs rejected every fault. Five changes in removal
survived. The original cases all had aligned node and attribute rows.
test_ses_edit_remove_bounds gives each input a short row in turn,
distinguishes the end of the last sibling list from one past it and
checks the kind, base and size of the final attribute range. The
unchanged test passed. All nine possible placements of the five
surviving changes failed on rerun.

At the same snapshot rank rejected 20 of 20 changes. Walk accepted
one equivalent guard. The CSS scan accepted seven changes including
one equivalent guard. The two identical operator descriptions at
line 43 refer to different occurrences. See
[mutation-survivors.tsv](mutation-survivors.tsv) for the distinction.
The opener accepted six changes to its job and slot validation. The
location pass accepted a redundant terminal component scan and three
changes to bounds and diagnostics. The original transcripts and exact
input hashes are under [oracle/history](oracle/history).

The final two samples from the 1,195-answer build rejected 18 of
20 publication faults and 19 of 20 structural comparison faults.
A follow-up in scratch passed an empty declaration at the exact end,
then invalid columns on either side of it. Both choices of the widened
comparison and both conjunction changes failed. A one-byte string
whose field claims 4,294,967,297 bytes exposed the missed length
check before narrowing the field to u32. These observations refer to
the [original samples](oracle/history/1195-samples.json).

## Parsed source index

ses_edit_files consumes input triples of path offset, path byte count
and source byte count. The first third of the output is sorting space.
A stable sort uses the same component comparison as ses_edit_rank.
ses_files_bind enters each one-based tree handle at that rank. For
equivalent paths, the first path spelling stays visible and the final
tree replaces the previous one. The remaining output pairs identify
those two input rows. The storage driver moves just those path and tree
loans into K order. All lookups, including extraction of the final
tree for editing, use the K path index.

The first differential used Rust's bulk collect operation. It returned
the final key spelling on equal paths. The original source inserts
one tree at a time and retains the first spelling, so the oracle now
extracts that exact insertion from edit.rs. Twenty-six ordered answers
exercise empty inputs, roots, non-UTF-8 paths, dot components and
replacement across equivalent spellings.

## What stays in the adapter

The installed modules still need the exact-session Rust signatures.
The audit in oracle/adapter/audit.py compares the unmodified declarations
and bodies with those installed in the scratch tree. Fifteen forwarding
or construction functions remain verbatim. These include the conversion
from a test ID to an unqualified target, forwarding the optional capture
or design and returning a message from a WriteError. The byte range
constructor calls the two K offsets. The one-call commit wrapper runs
the K staging and commit drivers. No component function is unchanged.
The audit also compares the test modules byte for byte and confirms
that all calls in the adapter sources are present in the installed code.

Rust supplies owned return values at the crate boundary and mutable
storage for projections. It retains objects that belong to external
providers, including Contract syntax, source graph and compiler objects,
the Plan, development maps, style state and lease handles. It executes
the selected parser, removal, metric, dynamic style, timing, compilation
and file operations. A single projection is limited to u32 elements.

## Additional refusal checks

The opener now rejects a truncated job, an overlay after the final
slot, reentry after completion and early graph publication. The focused
rerun rejected all six previously missed faults. The new CSS cases
reject malformed depth, invalid row and cursor bounds and changes to
the excluded codecs. Graph tests exercise mismatched component counts,
a location beyond the root and a quoting size above u32::MAX. The
terminal component scan no longer needs a conditional skip.

The 1,301-answer sample rejected all 40 faults in before.lsrk and
files.lsrk. One change to timing.lsrk rejected exact capacity. Every
timing capture now repeats the call with the name and work slices
limited to the two observed lengths. Each of the two capacity checks
has a separate seeded fault.

oracle/witness.tsv gives earlier failing test names for unchanged
seeds. The runner resolves each name against the current graph. It
runs the unmodified test before trying the mutation. A missing hint
keeps the original set of relevant tests. A surviving mutation or a
rejected entry requires the full replay. No saved result is used for
a different input. A staged-image control imports the nested
SesSourcePath layout even if the body only reads the image's fields.
