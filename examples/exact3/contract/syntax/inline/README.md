# Contract syntax expansion

K owns the route, owned-request and vNext helpers. The joined graph
uses substitute and publishes the shared expansion document.
The table includes the intended public names for that work. The
`cs_inline`, `cs_expand*` and inline-level hygiene orchestration are **pending**.
Use [coverage.csv](coverage.csv) for file-level claims.

| Rust in src/inline.rs unless qualified | K counterpart | Owner |
|---|---|---|
| lifted, hoisted | cs_lifted, cs_hoisted | expansion name storage |
| DEVICE_FACTS, device_fact, reads_device | CS_DEVICE_FACTS, cs_device_fact, cs_reads_device | immutable spellings and borrowed resource |
| Expanded | CsExpanded | expansion result including root, thunk list, owners, instances, body and declaration indexes, captures, regions, owned requests, early states and exclusions |
| OwnedRow, Thunk | CsOwnedRow, CsThunk | expansion result, expression and visibility IDs in its document |
| Owner (Root, Instance, Arm), Instance | CsOwner, CsInstance | expansion stack and result, parent and optional caller span by ID |
| Expanded::component_actions | cs_component_actions | result borrows paired actions and instance IDs |
| inline, expand, expand_mapped | cs_inline, cs_expand, cs_expand_mapped | pending first-error and entry orchestration |
| expand_all, expand_for_verification | cs_expand_all, cs_expand_for_verification | pending call and hygiene orchestration |
| expand_checked, expand_checked_selective, expand_checked_for_verification | cs_expand_checked, cs_expand_checked_selective, cs_expand_checked_for_verification | pending checked entry, exclusions stored by K |
| expand_typed, expand_selective, expand_selective_sites | cs_expand_typed, cs_expand_selective, cs_expand_selective_sites | pending entry over K ascription and compiled body plans |
| hygiene, is_action | cs_su_hygiene, cs_is_action | expansion borrows declarations, substitute owns action hygiene |
| attribute_values, commands | cs_attribute_values, cs_commands | queries borrow attributes and statements |
| owned::ResourceDecl::request_reads | cs_request_reads | expansion owns sorted names and binding stack |
| routes::ROUTE_ENTRY_VAR, ROUTE_TAB_VAR, ROUTE_HOLD_SLOT | CS_ROUTE_ENTRY_VAR, CS_ROUTE_TAB_VAR, CS_ROUTE_HOLD_SLOT | immutable bytes |
| routes::collect_expr_idents, guard_root_resources, has_settled_route_guards | cs_collect_expr_idents, cs_guard_root_resources, cs_has_settled_route_guards | expansion owns scoped walk, visited derives and ordered sets |
| routes::expand_outlets, normalize_stack_splits | cs_expand_outlets, cs_norm_splits | expansion edits a private view, normalization owns the shared split operation |
| calls module, resolved_derives, subst_values | cs_expand_file and calls helpers, cs_resolved_derives, cs_subst_values | substitute group owns these three modules |

The group has no direct exact-motion call. It consumes normalized declarations.
No shipping Rust files change. Check and oracle scaffolding are excluded from
port totals.

With the lane environment active and RUST_TREE set to the reference
workspace, run ./check.sh for replay or ./check.sh bench for the paired
samples. ./check.sh build needs no Rust sources. The first output line
names a fresh scratch directory containing the logs and, on a successful
full check, evidence.json. The tracked copy is the last verified snapshot.

## Input and publication

The production order is in [sources.txt](sources.txt). The public ABI for
names takes borrowed UTF-8 and a separate byte destination. It refuses
a short destination before writing. The internal entry `cs_in_apply`
takes an operation and three arguments in a checked, private normalizer
workspace. Operations and field meanings are in [entry.lsrk](entry.lsrk)
and the corresponding helper comments. This input is internal to the
syntax pipeline. It requires a trusted writer.

One mutable u64 slice holds objects, ordered lists, maps, UTF-8 bytes
and temporary work. Its first two cells are the next allocation offset
and a reserved diagnostic slot. A row holds kind, variant, length,
capacity and payload offset. Payloads follow shared field order.
An object ID is a u32 offset in this generation, with zero reserved
for absence. Public tree IDs and their absence sentinel belong to the
tree codec. Do not pass public IDs directly into this private entry.

No pointer escapes. The caller owns the input prefix and loan. K
allocates and edits the new generation. A zero cursor forces CS_NONE
at the entry. Discard that attempt and retry from the original input.
A trap discards it with unknown charge. No successful lengths are
published on either failure path.

| Entry operations | State and publication |
|---|---|
| 0–21 | Scoped names, resource predicates, slots, depth checks, panel and match gates, outlet and visit builders, route fallbacks. The split pass is shared with normalize. |
| 22–25 | Resolve owned names and early-state dependencies. Decide placement, issue argument and gate jobs, then finish the request and mutation rows. |
| 29–37 | Rename binders, edit commands, find clock readers and drive a view. Resume suspended siblings with their own region, binder, route and tab scopes. |
| 39–45 | Type arguments, validate compiled-body replies, initialize root rows and append states, actions and their instance IDs. |
| 47–49 | Check component stack and site limits. Ask for written arguments or defaults. Bind injections, captures, thunks and lifted names. |
| 56–60 | Schedule compiled bodies and select prop-sharing jobs in node order. |
| 63–65 | Establish a visit scope, request substitutions and finish visit-keyed resource rows. |
| 69–76 | Install derives, action scopes, state names, slot and navigation decisions. |
| 80–83 | Assemble CsExpanded, pair actions with instances, initialize expansion tables and accumulate traversal events. |
| 85–88 | Initialize the frame stack, enter a callee, enter the lexical scope of a fill and restore the caller. |
| 92–93 | Cache successful resolved derives by component name and clock readers by expansion. A failed derive resolution leaves the key absent. |
| 96 | Install the peer expression at the parent and field selected by a K rename job. Return the installed handle. |

The K stage owns child declarations and the maps and lists that feed
the expansion result. The caller retains the loan during nested visits.
cs_in_publish emits the full component, including members, parameters
and anatomy, with the expansion through cs_norm_emit and cs_tree_put.
It commits row, cell, range, edge and byte counts only on success.
A shared document lease reads the result in the integrated adapter.

The K stack switches providers, paths, callers and fills. The adapter
passes generated screens to the sibling Rust parser and invokes K
for call expansion, substitution, derive resolution, sharing and hygiene.
The K view walker requests substitutions and nested expansions at
suspension points. The root driver and child peer orchestration remain partial. See [NOTES.md](NOTES.md) for the outstanding interfaces.

## Reproduction

Use the environment described in [PORTING.md](../../../PORTING.md).
The check takes LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and, for Rust comparisons, RUST_TREE, K_PIN and
EXACT3_PIN. Cargo runs offline and locked. The build mode verifies and builds the
production graph and replay library on native64 and wasm32 without
a Rust tree. The check compares the four vendored base sources to the
published snapshots by content and reports each match. The portable production
join excludes the test dispatcher. The smaller standalone graph adds
[identity.lsrk](oracle/identity.lsrk) for differential probes. Some
probes pass through already resolved expressions. The integrated
adapter uses the production entry and provides real peer replies.

After a full check, run `LIMIT=3 ./oracle/mutate.sh RUN FILE.lsrk`
with the printed run directory and one or more source files. The
sweep needs kmutate on PATH. Its additional samples and limits are in
[oracle/sweep.tsv](oracle/sweep.tsv) and [research.md](research.md).
The ordinary check runs its own targeted source faults and checks
[the sweep manifest](oracle/sweep.json) against the compiler, joined
replay graph, replay scripts, inputs and sample ledger. The manifest
covers the three files sampled in the rename and action pass, the
retained file hashes and the prior [cache](oracle/cache-sweep.json)
and [expansion](oracle/expansion-sweep.json) manifests.
The replay starts with the Wasm vectors. A surviving fault also runs
the full fixed corpus under laser test. Use at most 40 samples per
file. The script sets two jobs. To record
a new set, run the sweep on those files, then run oracle/sweep.py
from the scratch directory with the same filenames. It only accepts
a fresh sample if all its mutations were rejected.

### Inline test replay

The adapter compares inline/tests.rs byte for byte with the reference
and records each test thread's operations in invocations. Operation
numbers below 100 belong to cs_in_apply. Numbers 100–199 are 100 plus
the operation of a successful cs_su_run. Numbers 200–203 identify
lifted, hoisted, publication and the document reader. The evidence script checks
the full set of names against the test run and the source inventory.
All four cases that bypass the view walker exercise the substitute
entry. Skipping its expression, statement or sharing call must fail
the corresponding original test.

The adapter check extracts the installed callers, compares them to
[entries.txt](oracle/adapter/entries.txt) and traces successful calls
in the generated binding. A separate scratch-only probe exercises the
helpers outside the original suite against the same probe linked with
the stock crate. For each entry, the harness makes the binding return
early before calling K and requires the corresponding test to fail.
Where different callers share an operation it restricts the bypass to
the selected caller. The supplementary probes run separately and add
nothing to the crate test count. One compares whole expanded views and
diagnostics on each side of the 256-site limit, both directly and via
a component use.

Name inputs are valid Rust strings. The deterministic generator compares
each function with Rust on a million pairs including NULs, controls,
multibyte scalars and names spanning multiple 65,536-byte loans. No
inline entry parses a source grammar. Numeric syntax is transported
without arithmetic. A native ascription probe compares NaNs by class
and every other float by bits, including the sign of zero.

## Source inventory

The 22 files in sources.txt contain 2,543 production K lines. The 19
adapter files contain 1,356 lines. The remaining handwritten harness,
including test-only K, generators and check.sh, spans 1,928 lines in
22 files. These counts omit fixtures, data, logs, generated bindings
and peer implementations.
