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
| declare_component_defs | components_declare | builder reserves arms and ordered ranges before bodies |
| lower_component_bodies, in_declaration | components_bodies, components_mapping | job saves scope and dispatches bodies, restores on refusal |
| lower_component_use, lower_component_slot | components_use, components_slot | builder owns bindings, fill arms and published slots |
| framed_candidate, has_children_slot, direct_use_targets | components_frames, components_children, components_targets | admission borrows generation and owns feature and edge lists |
| prune_nested_dag, reachable_component_use_counts | components_prune, components_counts | admission owns reachability, depths and keep set |
| split_action_arg, extra_framed_reads | components_split_action, components_reads | job owns capture set, borrows argument ranges |
| project_types | components_project | admission owns instance correspondence and projected type indices |
| is_non_literal_symbol_expr, is_numeric_only_sides_expr | components_symbol, components_numeric | predicates borrow expression and type rows |
| style_results, style_prop_reads, bundled_family | components_results, components_style_reads, components_family | admission owns pending results, visited derives and family decisions |
| MAX_SHARED_DEPTH, Sharing, new, SharingMeter | CL_COMPONENTS_SHARED_DEPTH, ClSharing, sharing_new, meter words | job owns ancestor index, pending thunks, cached rows, depth stack, scopes, regions and arm owners |
| nodes, nodes_ordered | sharing_nodes | entry owns visitor stack, sharing saves arm and instance and advances order |
| prepare_when, prepare_each, prepare_match, when_key | sharing_region, sharing_key | builder owns regions and keys, job owns scoped arm table and route restore |
| shared_expression | sharing | job owns recursion guard and pending work, builder receives finished derives |
| SvgFold, hoist_svg | ClSvgFold, sharing_svg | job lends function declarations and owns fold work, graphics owns hoisting |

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
