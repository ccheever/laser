# Component lowering

Run `bash check.sh` with the tool and scratch variables in PORTING.md and
RUST_TREE pointing to the pinned workspace. The interface below describes
the target. Only coverage.csv records implemented work. Names of operations
in the table have the prefix cl_. No item in these files is public outside
contract-lower.

| Rust | K | Owner |
|---|---|---|
| ContextKey, def_name | ClContextKey, components_def_name | preparation owns the two flags, builder owns name bytes |
| CompiledDef, Compiled, Mappings | ClCompiledDef, ClCompiled, ClMappings | job owns definition index, prop and action captures, active mapping and restore stack |
| Prepared, AdmissionWork, prepare, prepare_with_expanded_tier | ClPrepared, three work counters, components_prepare_with_expanded_tier | preparation owns ordered template, site and definition maps and selected expansion until handoff |
| declare_component_defs | components_file_names, components_declare | builder reserves arms and ordered ranges before bodies |
| expanded_style_refusals, lower_bodies | components_scope, components_params, components_infer | component owns the lexical directory, each action extends its declaration frame, style visits own their checks |
| lower_component_bodies, in_declaration | components_bodies, components_mapping | job saves scope and dispatches bodies, restores on refusal |
| lower_component_use, lower_component_slot | components_use, components_slot | builder owns bindings, fill arms and published slots |
| framed_candidate, has_children_slot, direct_use_targets | components_frames, components_children, components_targets | admission borrows generation and owns feature and edge lists |
| prune_nested_dag, reachable_component_use_counts | components_prune, components_counts | admission owns reachability, depths and keep set |
| split_action_arg, extra_framed_reads | components_split_action, components_reads | job owns capture set, borrows argument ranges |
| project_types | components_shapes, components_project | admission owns instance correspondence and projected type indices |
| is_non_literal_symbol_expr, is_numeric_only_sides_expr | components_symbol, components_numeric | predicates borrow expression and type rows |
| style_results, style_prop_reads, bundled_family | components_results, components_style_reads, components_family | admission owns pending results, visited derives and family decisions |
| MAX_SHARED_DEPTH, Sharing, new, SharingMeter | CL_COMPONENTS_SHARED_DEPTH, ClSharing, sharing_new, sharing_equality, meter words | job owns ancestor index, pending thunks, cached rows, depth stack, scopes, regions and arm owners |
| nodes, nodes_ordered | sharing_nodes | entry owns visitor stack, sharing saves arm and instance and advances order |
| prepare_when, prepare_each, prepare_match, when_key | sharing_dispatch, sharing_region, sharing_key | builder owns regions and keys, job owns scoped arm table and route restore |
| shared_expression | sharing, sharing_reach, sharing_publish | job owns recursion guard and pending work, builder receives finished derives |
| SvgFold, hoist_svg | ClSvgFold, components_svg | job lends function declarations and owns fold work, graphics owns hoisting |

All fields of each shared type follow types.lsrk in declaration order.
The five admission tests and the three internal sharing tests stay in Rust.
The test meters belong to their harnesses. The oracle and runner are scaffolding. See the evidence for counts.

## Projection inputs

Graph callers lend vertex pairs of flags and exclusive target end plus
ordered target IDs. Bits 0..3 mean declared, requested, non-inlineable
state or infrastructure, and children. Root ID is zero. An undeclared
target still has a vertex. K returns counts or a mask in vertex order.

Each admission input has expanded uses, reachable uses, flags, derive
depth and literal response. Bits 0..4 indicate frames enabled, unexpanded,
display eligible, frame eligible and a frame feature. Response bits
indicate family lookup and literal refusal. Each style pair holds an
owner index and dense span. Expanded pairs hold a span and failure bit.
The call publishes a mask (0 inline, 1 ordinary, 2 framed) and three work
deltas. Discard outputs on nonzero status. Context selection takes
(span, key, in-body) triples per name. Flag bits 0..2 are frames,
unexpanded and template available. Output is definition bits followed
by the key or CL_NONE per occurrence.

## Frame, projection and sharing inputs

The frame visitor accepts checked preorder events. Each event has a kind,
payload and start and length in a UTF-8 pool. Kinds 0 through 4 signal a
prohibited count, completeness, frame feature (1 for a local action),
value-prop read and list length. Kinds 5 and 6 carry a tag and attribute.
The attribute's low three bits mark a resource read, handler and literal
auto. Kind 7 distinguishes a style wrapper from a use or children. Kinds
8 through 10 are a guarded region, let and unsupported node. The reply
uses the candidate codes or CL_NONE for an invalid projection. The two
frame passes use syntax's own scoped child and operand lists. Names and
source ranges keep their own IDs. No raw address crosses the ABI.

The checked-instance map matches parent, component and written span.
The five declaration words hold normalized name, span, instance, type
equality class and arity. K strips only a valid u32 suffix. Type indices
refer to the original order, with each of the four declaration kinds in
its own namespace. The synchronous projection reply 3 means reordered
indices are available. A refused projection discards the entire suffix.

Sharing uses a zeroed table with one spare bucket and at most half load.
Each key holds instance, source, line, column, end. K checks every
coordinate on collision. The adapter answers equality requests against
the input's Owner and Expr, stopping insertion at the first duplicate.
A lookup cursor contains instance, previous link, ancestor depth, probes
and visits. Its one-based result selects a thunk. Zero ends the search.
CL_NONE signals invalid storage. Scope comparison consumes six words
per event (kind, name, reader kind and ID, owner kind and ID). K compares
unbound reads after rebasing lexical depth. Cache pairs hold depth and
derive ID. The 193-word stack stores height and 48 frames of thunk ID,
maximum child depth, saved arm and saved instance. The state loan holds
arm, instance and derive ID. Body operation 0 misses, hits or requests
compilation. Operation 1 commits and operation 2 unwinds. The caller
retains the corresponding opaque type until job teardown.

Derive rows are pairs of name ordinal and exclusive reference end.
References hold a name and a binder range, with CL_NONE at the start
for a call. Name flags bit zero is an initial read and bit one a prop.
The result holds maximum depth, order length, a read mask in name order
then derive ordinals in postorder.

## Contexts, calls and borrowed producers

Context nodes hold depth, kind (other, element, use, style), tag byte
range and exclusive attribute end. Attribute rows give name range, kind
(other, string, false or true) and value range. Bit 3 identifies a
resolved class row. The last authored appearance or listStyle overrides
the inherited value. Keys are returned only for uses, in preorder. A
non-plain or tainted path yields CL_NONE for that use.

Declaration flags hold a read bit plus 2 for an unresolved action or
4 for a typed one. Reply word zero marks a frame, followed by capture
kinds 0 (skip), 1 (derive) and 2 (action). Body jobs are pairs of operation
and ordinal in reservation, initialization, patch, action and view order.
The view ordinal selects direct, merged or template-assisted lowering.
Use rows pair dense prop IDs and capture kinds. IDs begin with the props.
K resolves the first argument via cl_expr_overrides. The use buffer holds
fill, frame and capture bits, then triples of operation, prop and argument.
Operations 1 and 2 request value and action code, separated by operation
0 for use publication. A missing argument has CL_NONE in the third word.
Process the list left to right and stop on the first refusal. The checked
slot output contains definition, parent, arm and order. Parent and arm
presence travel separately. No row survives a failed job.

The standalone join reads the shared transform tree, accessibility
helpers, expression override visitor and styles fold graph from their
own directories. The aggregate supplies those once. The staging driver
reuses the existing graph and transform adapters with local module paths.

## Region requests

The region visitor consumes a kind (when, each or match) and three
presence bits for origin, sites and route bindings. cl_sharing_dispatch
takes pairs of action and handle from this builder job. It returns the
next action, CL_NONE on refusal or zero on completion. Only a finished
job publishes the nine words for subject, inner scope, key, region,
origin association, site, first arm, second arm and route restore.

| Operation | Service |
|---|---|
| 1–3 | Compile the condition, the collection subject or the typed subject |
| 4 | Bind item and optional index in the list's element scope |
| 5–7 | Make the SVG fold key, compile the item key or emit unit |
| 8–10 | Reserve a when, each or match region and its arms |
| 11–12 | Publish the origin association and record the site |
| 13–16 | Install item scope, empty scope, some scope or the second empty arm |
| 17–18 | Save the route entry or arm if the corresponding predicate matched |

The region job owns service results up to handoff. Stop before the next
request on error. Only the condition job calls cl_sharing_key. A zero
length is a unit constant. Otherwise store the diagnostic bytes from
cl_styles_fold_diagnostic in the key. The styles graph evaluator runs
in condition mode 3. The graphics visitor still supplies the branch
selection and hoist walk.

## Admission policy

cl_components_literal consumes syntax mode, checked flags and the family
reply. Modes 0–6 denote other attributes, positional values, positional
symbols, properties, styles, shorthands and flex. The nine flag bits
indicate any identifier, authored literal required, result identifier,
restricted syntax, numeric sides, nonnumeric prop, weight or style under
declared fonts, scheme shorthand and valid symbol expression. Reply
zero accepts, one refuses, two requests the family check, three and four
stage a style or shorthand span. Supply family 0 before lookup, then 1
for an unbundled family or 2 for a bundled one.

A view read uses a name index and a range of lexical binder IDs.
Convergence consumes old and new keep bits by name, then body and
retained bits by occurrence. Status 3 requests another expansion.
Status 1 falls back to inline. On zero, project the checked types and
publish the prepared generation only if that projection succeeds.

## Compiled declarations and site grouping

The caller lends spellings as a byte pool with exclusive ends.
cl_components_catalog assigns IDs and representatives by lexical or
first occurrence order. cl_components_groups builds stable offsets,
cl_components_mark propagates body membership across aliases and
cl_components_link resolves declaration and state ordinals with explicit
first or last duplicate policy. cl_components_ordered keeps binder
ranges attached to sorted derive references. cl_components_writes
merges direct and transitive writes. cl_components_member and
cl_components_parameter own member spelling and parameter diagnostics.

cl_components_publish checks all five payload lengths before editing
the imported ClCompiledDef and ClRange arrays. cl_components_lookup
searches the sorted site and definition keys with the four Span
coordinates in Rust order. cl_components_mapping removes and restores
the one-based loan for a declaration. The adapter converts K frame rows into
native scopes for the enclosing builder.

## Component scopes

component_scope.lsrk imports the component_lookup, checked and inferred
modules from the contract types provider. Frame zero stays empty.
Frame one holds the component. Each action gets a sibling child.
The six counts cover properties including injections, slots, derives,
resources, mutations and actions. Name and type pairs follow this
order with two optional pairs before actions for the resource manager
and router. K checks the type IDs and suppresses hidden synthetic
bindings. Each output row holds name ID, reference kind, operand
and type ID. Parameter rows supply the outer two words. K assigns the
middle two, rejects partial rows and signals an operand overflow at
65,537 parameters with 4294967292. The original refusal uses the first
unrepresentable parameter's span.

Style admission sends one occurrence ordinal per expression in visit
order. A lexical hit or a leaf type returns 2. A miss returns 1 and
requests a checked result for that generation, frame and occurrence.
A failed result returns 3 with the Unknown type. A malformed response
returns 5. The checker returns computed answers in a batch. K interns
their types after the original prefix. The adapter keeps the native
payloads for downstream style validation.

For integration, stage.py copies contract/types to the scratch overlay
and appends the two accessors in oracle/adapter/scope_metadata.rs.
They expose private metadata and collection read membership. The
reference harvest and original tests use the pinned sources. A caller
using install(lower) directly must stage those accessors too.

## Reproduction and remaining ownership

Run `bash check.sh` for the recorded sweep audit, fresh harvest, native
and Wasm builds, parity, isolated faults, Cargo suites and bypass probes.
Set RUST_TREE to the root containing contract/lower. The lane environment
supplies the default. Run `bash check.sh bench` for the paired samples.
Run `bash check.sh sweep` separately to regenerate all kmutate reports
in the scratch lower_components directory. The checked-in tables are
under oracle/mutations. Compare with mutation-survivors.tsv before
replacing any. Use a separate CARGO_TARGET_DIR for concurrent runs.

| Area | Implemented in K | Still supplied by the Rust overlay |
|---|---|---|
| Admission | Reachability, pruning, specialization, ancestor context, literal policy, span refusal, convergence, depth, read masks | Checked tree and style facts, expansion, template and retained-site maps |
| Frame helpers | Graph construction, closed view rules, prop and style reads, type interning and reindexing, named class filtering, family lookup and projection refusal | Traversal of syntax and statements, type constructors, effect facts, conditional classes, family parsing and generation storage |
| Component emission | Declaration and parameter frames, definition rows and ranges, captures, action write sets, body jobs, binding order, slot rows, coercion checks, message and span storage | Scope metadata, checked misses, argument and code providers, builder, sites and declaration restoration |
| Shared expressions | Bucket construction, lookup order, typed thunk receipts, cache and depth state, lexical resolution, Plan frame cuts, region dispatch, leaf code admission, SVG selection and hoisting | Syntax equality, scope and checked type loans, compound expression compilation, builder and site writes |

Entry supplies the live declaration swap. The graphics group supplies
the K hoist walk. The K graph evaluator comes from styles. All allocations
used to stage Rust references, results and instrumentation are excluded
from production counts.

## Checked file names

cl_components_file_names takes the canonical spellings, checked component
triples, library package order, exact export IDs and pairs of requested
base spelling and context bits. ClComponentName retains the first slash
prefix even for private components. The slot flag requires an export.
The parts bit is independent. The last non-root declaration supplies the
ordinal and spelling for each request. A missing definition has the
reserved ordinal and uses no output bytes. Preparation carries the result
into declaration so all contexts share the checked name table.

## Frame projections

cl_components_vertices consumes component name keys, keep flags,
eleven counts and a stream of uses and children. K selects the last
declared ordinal on a duplicate and makes one vertex per missing
target. It returns spelling origins for the caller's borrowed names.
cl_components_shapes extracts the canonical root IDs from postorder
constructor facts, including nominal names, carriers, action signatures,
nested lists and ordered enums. It passes the ordered runs to the shared
cl_shape_classes service. Each output triple holds the first equivalent
run and, for a singleton, its representative type ID and flags. Empty
signatures retain their position. Entries from separate generations
never share an ID space.
The byte catalog groups identifiers from props, styles and effects.
Component instance spans use an empty key for absence and four
little-endian coordinates for a present source location.

## Shared thunk registry

cl_sharing_equality drives the shared ClEquality job for a native
syntax expansion. Seven u64 words retain generation, document, revision,
count, left, right and phase. Start with zeroed state and two absent
ordinals. Phase one requests full syntax equality at the indicated
pair. Echo those ordinals and the lease on reply. Phase three publishes
the insertion links. Discard scratch on capacity or protocol failure.
The sealed syntax view required by cl_thunk_index is unavailable on
this native entry path.

cl_sharing_registry consumes owner triples and bucket lengths. It
reports a high water mark and sorted distinct SVG arm tags.
cl_sharing_route searches the generation's sorted region-instance
pairs. cl_sharing_alias remains a direct owner comparison probe and
cl_sharing_owner chooses search, owner lookup and scoped reads.
cl_sharing_reach returns distance plus one, zero for an inaccessible
owner and CL_NONE for a malformed chain. cl_sharing_publish calls
cl_publication_thunk over one receipt per thunk, using cl_sharing_receipt
and cl_sharing_body for stack transitions. A committed slot retains
generation, builder, derive, type, body and optional site. A hit names
the checked type in the append-only Ty loan. The same expansion and
thunk owners feed cl_components_svg. A specialized definition and
instance suppress all outer owners during the scoped body visit.

## Design and component Plan loans

cl_components_fold stores generation, source flags, phase, selected
count and design handle. Operation zero requests the checked lint
projection once. Operation one supplies the Forma header, token triples
of name, kind and tuple end, and CSS ordinals. Operation two caches
absence. Last declarations of kind Family win by name. The selected
rows hold token ordinal, count and CSS values in mode order.

cl_components_plan_def writes the name, arm, prop range and specialized
instance. cl_components_plan_use consumes Code offset and length pairs,
checks each range and return opcode, then writes the definition, parent,
arm, order, argument range, original start and end handles and admitted
pairs. Two five-word spans identify the optional mapped source range.
Both functions use private typed Plan tables with the live tail offsets.

## Shared records and their callers

Each call owns a fresh arena for the borrowed generation. The standalone
driver stages imports in scratch. The parent join includes the shared
definitions once. The expression producer and the typed service share
the same Plan, Num and foundation definitions as the style folds.

| K operation | Caller inputs | K result |
|---|---|---|
| cl_components_visits | Preorder depth, role, name, binder end and newly bound names | Free view reads or derive references with hidden names marked |
| cl_components_places | Target and canonical site, context and body triples | Stable first-use ranks with every appearance retained |
| cl_sharing_thunks | Instance, canonical span and owner triples, then structural equality classes | Candidate links on the first call and insertion links on the second, with duplicates marked absent |
| cl_sharing_subject | Checked expression rows, locals, type handle and optional builder range | Complete body bytes on emit and the committed Code offset on verified publication |
| cl_components_class_rows | Name handle, declaration triples and ordered attribute IDs | Current source and its kept ordinals, including repeats |
| cl_components_frame_visits | Read origins, name occurrence IDs, name and span tables | Unique reads by origin, span and name |
| cl_components_forest | Preorder nodes and list widths with exclusive binder and read ends | Ordered node IDs and free-name mask after entering and leaving list scopes |
| cl_components_diagnostic | Failure code, origin, five coordinates and UTF-8 message | Generation-local diagnostic fields, bytes and original span handle |
| cl_components_document | Syntax buffers and either file use ordinal or leaf node | Attribute handles, occurrence, original spans, literal flags and raw bits |
| cl_components_type_table | Postorder constructors and ordered enum and action edges | Interned type IDs, completeness and action signature flags |
| cl_components_scope | Checked declaration pairs and six counts | Directory and declaration frame including visible synthetic names |
| cl_components_params | Component ID and ordered parameter rows | Child scope ID and indexed parameter bindings |
| cl_components_infer | Scope, visit, expression kind, optional name and check | Checked type ID, request for a missing check or failure fallback |
| cl_components_checked | One checked visit, producer handles and two canonical types | Shared coercion code from a sealed checked lease |
| cl_sharing_scope | Reader or owner region depth, visible bindings and operand binder events | Corresponding half of each free reference pair for cl_sharing_reads |
| cl_components_named | Raw declarations and attribute names, explicit names and class handle | Inherited ordinals in authored order after explicit overrides |
| cl_components_measures | Family name handles, CSS runs and a trimmed query | Zero on miss or one plus the count of distinct CSS values in first-seen order |
| cl_components_fonts | Original and folded member handles with upper weight and italic pairs | First declared stack plus one or zero on miss |

The syntax, check and builder loans have call-local lifetimes. A full
file indexes original uses. A leaf loan uses its own occurrence and
preserves the opaque original Span on the host. Family reads happen
before design binding. The measure store receives Forma kind 8, and
the declaration store has no installed faces or cached CSS lists.
A named class uses raw file rows. A conditional class still uses the
styles merge. A missing class retains the conservative family answer.

The typed subject adapter uses literal and resolved reference roots
outside inline function expansion. It asks the existing shared-expression
provider for substitutions. The builder only accepts Asm, so its operand
layout translates the bytes admitted by cl_admit_pending. The adapter
checks the resulting live range against those bytes. See NOTES.md for missing providers.

## Differential and bypass checks

The generator in oracle/generated.rs uses seed cb391deb. Each case
exercises all nine byte inputs, counted spellings, invalid UTF-8 and
member parameter formatting, plus native typed publication, owner
tables and graph and type projections. ContextKey and the checked
projection key come directly from the pinned Rust files. Ordered Rust
collections and independent byte encodings supply the other low-level
expectations. The separate vector harvest runs the source algorithms.
The subject test compares the eight wire bytes of number literals
with the original bits, including signed zeros, subnormals, infinities
and NaNs with payloads. This path uses no floating-point arithmetic.

The driver checks a trace for each Cargo package and isolates the
operand-width run. It then runs the generated Rust wrappers, disabling
one entry per process and requiring an assertion failure and a missing
trace. A separate K suite replaces one decision per operation. The
publication case checks its validation helper on K and the actual
typed array writes through the native ABI. No static test count is
substituted for the count observed from the run.

## Source accounting

sources.txt lists 34 production fragments with 2,637 lines. The
independent oracle files contain 5,936 lines of Rust, Python, JS
and K. The adapter adds 3,516 lines of Rust and Python. The driver
has 36 shell lines. Raw tables, traces, diagnostic reproductions and
sibling projections are excluded from the production count.
