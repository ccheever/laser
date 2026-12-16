# Contract anatomy

The table is the interface plan. The ledger lists executable coverage.
The lowering job owns input generations, lends stable interned name and span
IDs and supplies disjoint work and output arrays. K controls scratch cursors,
deduplication, refusal order and publication. A failed call publishes no
prefix. The job discards scratch on return and retains successful rows until
the last diagnostic, plan or snapshot reader releases them.

| Rust in anatomy | K counterpart | State owner |
|---|---|---|
| GROUPS | CL_ANATOMY_GROUPS, cl_anatomy_group | immutable vocabulary |
| rows_of, surviving | cl_anatomy_rows_of, cl_anatomy_surviving | tags lends IDs, K selects class rows |
| check | cl_anatomy_check | K records declaration, mark and style violations |
| param_lines, unknown_params | cl_anatomy_param_lines, cl_anatomy_unknown_params | params lends resolution, K selects refusal and warning locations |
| platform, platform::check | cl_anatomy_platform, cl_anatomy_platform_check | K owns viewport flow summaries, bindings and read order |
| ControlPart {node, mark, part, component, control} | ClControlPart, same fields | job retains pending button decisions |
| Lowerer::check_anatomy, button_part | cl_check_anatomy, cl_button_part | job owns library node and part maps, K publishes and consumes decisions |
| Described {parts, variants, library, chain}, described | ClDescribed, same fields, cl_anatomy_described | K selects ordered parts, variants and exported chains |
| library::STATES, Controls {refused, buttons} | CL_ANATOMY_LIBRARY_STATES, ClControls, same fields | immutable state names, job owns both error lists |
| library::literal, rows_naming, control | cl_anatomy_library_literal, cl_anatomy_library_rows_naming, cl_anatomy_library_control | K owns knob, namespace and accessible control checks |
| slot::UNFOLDED, denied | CL_ANATOMY_SLOT_UNFOLDED, cl_anatomy_slot_denied | K owns classification and reason |
| slot::chain, check | cl_anatomy_slot_chain, cl_anatomy_slot_check | K walks placements and emits ordered rows and refusals |
| slot::SlotChain {component, nodes}, SlotChains {chains, by_token} | ClSlotChain, ClSlotChains, same fields | snapshot owns node, row and token indices |
| slot::SlotChains::from_ir | cl_anatomy_slot_slot_chains_from_ir | K builds snapshot indices |
| slot::check_slots, reach | cl_anatomy_slot_check_slots, cl_anatomy_slot_reach | K owns touched closure, LIFO work and first failure per row |

Run `bash check.sh` in the port environment with RUST_TREE pointing at
the pinned Exact3 tree. `bash check.sh bench` measures the same token graph
on both optimized builds, reporting individual paired samples and peak RSS.
No speed threshold applies to this experiment.

## Implemented projections

The joined driver imports the live records from the frozen sibling and
uses foundation, the tags tables and valued lookup, and params text and resolution.
All text in the synchronous projections borrows already validated UTF-8.
The public denial writer also validates both byte slices. Indices and
capacities are u32. The caller supplies disjoint scratch. CL_NONE means
an invalid projection or insufficient capacity on count-returning calls.

* `cl_anatomy_rows_of` consumes the tags expression projection. Group
  masks have bits in GROUPS order. `cl_anatomy_surviving` reports zero
  for shadowed rows, one for retained rows and five for malformed ranges.
  Marks are (part, node span, own). Zero part means empty. The mark
  checker returns the related ordinal in the high word and the reason
  in the low word. Reasons 1 through 6 are empty, foreign, conflicting,
  duplicate, invalid projection and undeclared.
* `cl_anatomy_slot_chain` and the direct child test use preorder triples
  (parent ordinal or CL_NONE, kind, span). Types 0 through 6 are
  transparent, element, children, use, when, each and match. Low word
  returns the PLAN status. The upper word counts successful element
  ordinals or error pairs (cause, node ordinal). Missing and repeated
  placements have codes 1 and 2. Additional causes use the node kind.
* `cl_anatomy_slot_reach` takes token triples (canonical name ID, edge
  start, count), edges with names before bases, a root ID and separate
  stack and result slices. Size both for the number of distinct names.
  The result count excludes the root.
* `cl_anatomy_slot_denied` returns a UTF-8 reason length, zero on
  acceptance. The kernel supplies a reply for relative lengths, math
  folds and parsed transforms. See deny.lsrk for values. Supply font
  size and leading as separate calls for a parsed shorthand.
* `cl_anatomy_library_control` takes a tag ordinal, input-type leaves,
  attribute mask, native-role flag and appearance-none flag. See
  library.lsrk for the mask. Codes 1–9 select checked, value, min,
  max, name, name or placeholder, options, progress maximum and role.
  Code 10 goes to ClControls.buttons for later demotion. The other codes
  go to ClControls.refused. The owner retains source spans and strings.
* `cl_anatomy_platform_check` saturates scoped viewport facts. See
  platform.lsrk for their four words. The result holds sorted distinct
  read ordinals. Input lowering must assign stable span ordinals and
  fresh registers for lexical shadowing and function summaries.

`bash check.sh replay` uses stored answers. The default compares the
live Rust harvest, runs three-arm and Wasm tests and challenges each
vector family, then runs the disposable Rust overlay. `bash check.sh integrate` does the same.
`python3 -B oracle/mutate.py` runs the broader sweep. The experimental
adapter replaces selected functions only. No complete file claim follows
from a successful overlay.

## Snapshot queries

`cl_anatomy_slot_slot_chains_from_ir` reads projected entries in order.
Each entry contains the library boolean, first key and key count. The
syntax owner supplies canonical IDs for trimmed row values and raw token
strings. The output lists original entry ordinals and key-to-chain pairs.
The high word counts chain ordinals and the low word counts pairs. All
ones refuses the projection. `cl_anatomy_slot_check_slots` uses those
pairs with the same graph as reach and emits one selection byte per
chain. Its span and reason helpers receive ordered diagnostics with
canonical IDs. The caller supplies both candidate and previous fold graphs.

The oracle's Rust scaffolding has 1,952 lines including benchmark code.
The adapter has 575 Rust and 428 Python lines. Neither is part of the
ported line count.

## Component inputs

The component plan in cl_check_anatomy uses interned package IDs.
CL_NONE denotes absence. A valid empty identity has an ordinary ID.
Button publication uses refusal spans plus part IDs for control errors.
cl_anatomy_button_decision consumes the delayed rows in insertion order.
cl_anatomy_reads walks a preorder occurrence table with lexical bindings
on incoming edges. A synthetic root carries outer bindings. Repeated
free names retain their first qualifying position. The variant selector
consumes this set and declaration-order prop kinds. The library state
closure uses first-declaration derive edges and keeps plain and
conditional visits distinct, including revisits through cycles.

## Provider lookup

cl_anatomy_provided takes a package ID per component, use edges in
(writer, child) order and provisions in (writer, name, register) order.
The held array supplies the current viewport facts. The seen buffer
needs one byte per component. Only the first provision on each path
can satisfy the request. A writer in a different package ends that
path. Return one for a viewport, zero otherwise and five for invalid
input. cl_anatomy_injections repeats the lookup after each newly held inject.
Inject triples give component, name and destination register. Use one
register per lexical identity across the entire component graph and
order read ordinals by component and source location. The graph scratch
needs the original fact words plus four words per inject. Each round
adds only new seeds. The final result is the distinct read count or
CL_NONE. Size seen and held by components and registers respectively.

## Namespace expressions

cl_anatomy_written borrows a byte pool and a postorder tree. The input
owner flattens a template into ordered concatenations. It writes just
the body for a let, both possible values for a choice, and an opaque
leaf for each computed hole. Scratch takes seven words per occurrence.
K validates the postorder boundaries, computes word adjacency in both
directions, and propagates quotes through the expression. The low word
counts (byte offset, length) pairs in the output. The high word is the
remaining quote or 256 for incompatible branches. All ones refuses.
The outer theme leaf selection and parser remain dependencies.

## Parameter diagnostics

cl_anatomy_param_diagnostic borrows declaration bytes in the params
resolver format. The package and export lists are params tables with
empty values. The job lends two disjoint byte buffers for the resolver
reply and the final message. The high word selects no output (0),
forma-package-unknown (1), forma-param-short-library (2) or a
forma-param-unknown warning (3). The low word is the message byte
count, with CL_NONE for refusal. The caller keeps the source line
and column with the entry. An ambiguous name remains with params.
The isolated join includes the unchanged cl_params_after definition
and params/resolve.lsrk. The lead's full join supplies both already.

The adapter driver also builds a test harness with the three original
contract CLI modules anatomy, anatomy_slot and library_rules. It reuses
the contract dependency of exact-core-eval. Its count is separate from
the complete dependent test result. The trace measures only rows_of.

## Slot snapshot loader

cl_anatomy_slot_read_ir consumes raw UTF-8 JSON for the library value.
The returned record stream uses (kind, start, end) triples in authored
order. A component starts a chain. A tag starts a node. Name and value
follow in pairs. Kinds are 1 through 4 in that order. The separate index
has (start, end, zero-based chain) triples. Each range borrows the decoded
byte pool. The snapshot retains the pool, records and index together and
can discard the parse tape after publication. Duplicate object keys use
the last occurrence. The upper and lower return words count record and
index triples. All ones is a retry with larger buffers, all ones minus
one is invalid JSON. Discard both streams on either failure.

The standalone join includes number, pull and json from the lead's
base copy. For combined builds load these once. The input owner can
use the parsed stream directly or intern its ranges before calling
the touched-chain selector. The existing projected entry point stays
available for callers that already have a parsed generation.

## Element row policy

cl_anatomy_review reads the style attributes before the own attributes,
with the own boundary measured in descriptors. The first four words
match cl_anatomy_surviving. The appearance byte distinguishes other
attributes, literal auto and any other appearance value. The last
retained appearance wins. Use the tag expression projection for IDs
and one controls native-row byte per longhand. The group mask keeps
bit 5 for an unknown group. Output pairs carry the refusal kind and
attribute ordinal, with CL_NONE for a declaration. See policy.lsrk
for the five refusal kinds. Zero errors is success, CL_NONE refuses
a malformed input or a short buffer. The caller retains spans.

## Declarations and locations

cl_anatomy_declarations uses canonical IDs into a table of (start,
length) ranges. ID zero denotes the empty string. Each part has a
name ID and a slice of group IDs. Each mark has a name ID, node span
ID and ownership flag. Supply a scratch word per part. Output triples
encode the reason, the owner ordinal and a witness. Reasons 7–9 apply
to declarations in input order. Mark selectors follow in mark order.
Zero marks the insertion point for that element's row checks. The
caller supplies the mapped spans. Discard results on CL_NONE.

cl_anatomy_slot_location uses one intern table for both designs,
one triple (name ID, line, column) per design token and the reach
projection per fold. An empty previous design has no removed names.
The high word gives the line, the low word the column. The fallback
is (1, 1). All ones minus one indicates bad input or a short work
array. The join includes the unchanged cl_params_scale_row function
from params/scale.lsrk.

## Computed library knobs

cl_anatomy_library_literal checks one string or a template leaf with
no holes. Bindings use cl_params_table format. List exact matches
with an empty payload and case-insensitive role names with a nonempty
payload. The schema supplies static roles through design/roles.lsrk
and supplies the lengths and lengthRamps groups directly. Scale bases
use the shared scale lookup. The caller lends
three scratch words per nesting level, including the outer function.
Results are 0 for accepted, 1 for a literal, 2 for a short stack and
5 for invalid input. The caller still supplies the theme generation,
splits shorthands and selects expression leaves.

## Authored views

The adapter lends seven words per node or list in preorder. The words
are kind, width, name, span, payload start, payload end and positional
count. Width counts list items or match arms. Binding IDs belong to
lists. Element payloads alternate attribute name and literal value IDs,
with CL_NONE for nonliteral values. Names 0 and 1 mean text and id.
The shared view arena computes parents, ordinals and subtree limits.

* cl_anatomy_label returns the text occurrence followed by all binding
  IDs in lexical order. A missing or ambiguous id returns zero words.
* cl_anatomy_elements returns every element for CL_NONE or the first
  element at a given span. Both count-returning operations signal
  malformed input or insufficient space with CL_NONE.
* cl_anatomy_uses returns one for a matching use anywhere in the written
  view, zero for no use and five for a malformed view.
* cl_anatomy_placement returns the path length or diagnostic count in
  the high word and a PLAN status in the low word. On refusal, pairs
  give the message end and event index. CL_NONE selects the component.
  Discard partial outputs and retry on status two.

* cl_anatomy_slot_hosts takes the successful placement path, tag bytes
  and four words per event. An element supplies its nonempty UTF-8
  range and two zero attribute bounds. Other events have no tag.
  Supply one index word per event, five node words and one SVG byte
  per non-list node, and one output byte per path element. The return
  value is the path length or CL_NONE on invalid input or short space.
  Discard all output on failure. The byte includes both inherited SVG
  context and the current tag's standalone SVG status. The latter
  never propagates to descendants. Class overrides use the separate
  cl_anatomy_slot_attrs path.

Each call uses one fresh arena. This keeps the borrowed handles valid
only for the current input. The adapter still serializes the syntax
and interns names and spans. The Rust Lowerer still owns the component
job. See coverage.csv for the remaining Rust operations.

## Mutation records

The 40 reach trials in oracle/reach-mutations.tsv used 91ed8193.
The 32 trials in oracle/focused-mutations.tsv used 335a4d45. The
component pair in that file is historical. The current component,
visits, viewport, class_rows and view pairs are in
oracle/seam-mutations.tsv on 3214567e. This leaves 80 current sampled
trials across 21 files. These samples do not exhaust possible faults.

Run `python3 -B oracle/seam_mutations.py --max 2 class_rows` and
`python3 -B oracle/view_mutations.py --max 2` for the two changed
checks. Run `bash repro/check.sh` after the production build to
compare the four missing provider inputs described in NOTES.md.

### Component membership

`cl_anatomy_membership` supplies `platform`, `Lowerer::check_anatomy`
and `described`. The conversion lends canonical UTF-8 bytes with exclusive
ends and ordered package, export, name and identity IDs for one file.
The public description also accepts a component outside the file list.
That call lends the requested declaration alone with the file tables.
No ID escapes the loan. A missing identity uses CL_NONE. Empty text
has its own ID.

K owns the shared ClComponentName arena, validates each addition and
drops it at return. It publishes flags in declaration order and a
separate dense list of component ordinals (high word) and package IDs
(low word). Private library components can appear in the second list.
The low three flag bits select library checks, slot checks and anatomy
checks independently. On CL_NONE discard both buffers. The adapter
retains the syntax objects and dispatches the remaining Rust work.

### Same-package provider traversal

The platform adapter now passes the package IDs selected by K to
`cl_anatomy_provided`. It maps spellings from the view dictionary to
candidate declarations and calls `cl_anatomy_uses` to select edges.
It lends each provide in declaration order and one viewport result
per expression and round. K chooses the first matching declaration,
blocks propagation there even for an untainted value, and searches
upstream in the package with a visited bitmap. Syntax conversion,
function summaries, the outer inject loop, the resource checks and
the public platform diagnostic still run in Rust.

### Diagnostic and mutation checks

The adapter encodes the parameter declarations, identity list and both
library tables for `cl_anatomy_param_diagnostic`. K resolves names and
produces the library refusals. The adapter reconstructs each LowerError
from its ID, bytes and original line and column. Rust still merges the
warnings in `unknown_params`.

The full check compares one million generated component inputs and
one million design parameter queries to the pinned Rust predicates.
Invalid UTF-8 cases exercise the K admission boundary before Rust can
construct a string. The CLI tests must detect both a missing call and
a substituted answer at every adapter entry. A missing seed stops
the overlay build. Run `python3 -B oracle/naming_mutations.py` after
changes to the component membership source or its replay. The sweep
writes `membership.tsv` and `membership-hashes.json` in the anatomy
build directory. Review the results before copying them to
`oracle/membership-mutations.tsv` and `oracle/membership-hashes.json`.
The default check compares the staged sources, replay and compiler
with those hashes.

Run `python3 -B oracle/host_mutations.py` for the slot host sweep.
It assembles the same shared view and host modules with the forest
builder and graphics predicate, then tests just the host vectors.
The Rust oracle reads the transform rows from the original chain_rows
on each path. The native limit run also compares a million generated
tag sets with the pinned Rust node-type predicate and rejects malformed
UTF-8 at the byte boundary.
