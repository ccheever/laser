# Standalone web lowering

The interface below maps the entire assignment. [Coverage](coverage.csv)
records which entries have implementations and evidence. Names in the
table are prefixed with `web_` for functions and `Web` for records.
The joining rules are in [the group plan](../PLAN.md).

| Rust interface | K interface | Owner and lifetime |
|---|---|---|
| expr_calls::CallCheck, check, can_refuse | CallCheck tag, call_check, call_can_refuse | Pure classification of a plan wire ordinal |
| expr_helpers::Helper, ALL, measure_value, source, function_helper | Helper ordinal, lower_helper_count, lower_helper_source, function_helper | Module constants hold immutable JS. Returned buffers belong to the script draft |
| Helper::require, needed, Helpers::with, has, union, definitions | Helpers, lower_require, lower_needed, lower_with, lower_has, lower_union, lower_definitions | Facts stores a mask per plan. Lower computes deltas and emits selected bytes in ordinal order |
| concat_fits, checked_concat | concat_fits, checked_concat | Lower writes into private scratch before the script owner accepts a length |
| lowering::Expr, slots, helpers, arithmetic, finite_by_construction, js, js_at | Expr, lower_dependencies, graph flag bits, lower_js, lower_js_at | The body owns expression nodes and argument edges. A borrowed proposed-slot set selects the slot spelling |
| Stage, dependencies, emit | Stage, lower_dependencies, lower_emit | The body owns branch lists and writes until the caller commits its draft |
| Body, lower, parameters | Body, lower, lower_parameters | Lower owns stacks, locals, checks, temporaries and joins per attempt. Plans and parameters are borrowed |
| extended, refusals | lower_extended, lower_refusal | Lower collects reasons separately from the rejected draft |
| expr_analysis::capture_thunk, indexed, reused | lower_capture_thunk, lower_indexed, lower_reused | K walks indexed roots on demand. Scans retain no input |
| Navigation, navigation_hints, hint_values, constant, id_text | lower_navigation_hints, lower_hint_values, lower_constant, lower_id_text | Analysis borrows expression results and returns hint deltas and scope flags |
| expr_alternatives::Evidence, choice, matches, concat, field, call, attach, item_alternatives | packed evidence, lower_choice, lower_matches, lower_concat, lower_field, lower_lift, lower_attach_entry, lower_item_js | One expansion owns a path, remaining leaves and intermediate choices |
| expr_finite::concat_choices, Template::slot, join | lower_lift, lower_finite_lower, shape and slots, lower_template_slot, lower_template_join | Finite expressions own shapes and ordered interpolation slots |
| DeriveFacts::compute, lazy_derive_entry, unfold_lazy_entry, finite_lower | derive flags, lower_derive_facts, lower_lazy_derive, owner-supplied unfold, lower_finite_lower | Facts owns published derive flags. Each visit owns its cache and path |
| witness::canonical_artifact_bytes, canonical_artifact_digest | lower_artifact, canonical_artifact_bytes, canonical_artifact_digest | K owns the shared WebFile index, byte arena, framing and hash state |
| BodyWitness, LoweringWitness, build_witness_for_files, build_witness, validate_witness | BodyWitness, LoweringWitness, lower_publish, lower_review | Lower produces ordered body and unknown lists. Publication retains the accepted witness. Validation discards its reconstruction |

Use `./check.sh` with the pinned environment and RUST_TREE pointing to
the Exact3 checkout. Use `./check.sh bench` for alternating paired samples
of classifying the whole standard call roster. Compare elapsed nanoseconds
per pass and allocation requirements. Timing has no bearing on the rungs.

The default check builds and verifies native and Wasm libraries, compares
the Rust vectors, runs the three-arm replay and seeded faults, and runs
the Cargo suites with the generated ABI. It then runs stock controls
and the finite fixture comparison and checks the sampled mutation reports.
The exit status requires parity with the stock controls. Each failing
batch still retains its exit status and output. Differences in either
direction, missing results or inconsistent exit codes fail the check.
The comparison includes nested failure names. All Rust trees used for
private tests or adapter edits are scratch copies. The Rust pin, compiler pin and pinned toolchain come from
EXACT3_PIN, K_PIN and RUSTUP_TOOLCHAIN in the environment. Set LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR as for the parent
group. No local Rust checkout is needed for the K-only paths.

| Command | Scope |
|---|---|
| `./check.sh k` | Lean builds and test replay with committed vectors |
| `./check.sh joined` | Lead join, native and Wasm Lean builds and Wasm runtime checks |
| `./check.sh seeds` | K replay and hand-selected faults |
| `./check.sh probe` | Check the claimed dispatch list, Rust answers, forced skips and altered K results |
| `./check.sh parity` | Recheck recorded failure names against the lead and local stock controls |
| `python3 -B oracle/gates.py` | Seed pin, dependency and failure-list changes against a completed run |
| `./check.sh mutations` | Check all sampled reports, resampling any changed inputs with kmutate |
| `./check.sh stock` | Unmodified routes control |
| `./check.sh finite` | Compare complete Rust and K-adapted finite-values HTML and verify the mapped input vectors |
| `./check.sh stock web` | Selected publication digest, size and parser controls |
| `./check.sh harvest` | Regenerate vectors from the pinned Rust reference |

The two complete source rows cover the call and helper operations.
Five source rows are partial. The scratch adapter redirects plan walks,
refusal aggregation, the standalone scalar call operation, witness
construction and validation, derive facts, checked numbers, condition
expansion, field matching, scope flags and hint deltas to K. It projects
Rust handles and converts results into the types required by each caller.
The shared Rust helper API borrows immutable K source literals for its
static lifetime. It checks every borrow against a fresh runtime K call.
The adapter has no helper cache. The concat writers use bounded output
buffers. Beyond one u32 slice, the adapter sends character-aligned pieces
to `web_lower_concat_chunk` and concatenates the bytes K writes. The full
check compares both writers with Rust byte for byte on a 2 GiB operand.
Allow space for that operand and two copies of the result in memory.

[The dispatch manifest](oracle/entries.tsv) maps each binding to its
adapter, Rust row and K implementation. The check validates those claims
before building. Each operation must be observed during its own call
even when a control substitutes the correct Rust result. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the seeded cases and the
distinction between fresh and historical mutation reports.

General lowering outside the witness path still uses the Rust Body and
variadic Rc<Expr> graph. Expression lowering under a shifted scope,
style mapping, generic leaf evaluation and the public serde traits
remain in Rust. See [the ledger](coverage.csv) and [provider requests](NOTES.md).
The parser-only no_evaluation control calls the OXC libraries directly.

A separate adapter for the finite-values test retains the expression
reader and style map. It replaces the Rust visitor with the K finite
tree renderer. It rejects unsupported lazy or preselected values. Every
mapped input goes to K, including static styles that later disappear.
Each conditional must occur in the stock publication. The check also
compares the whole HTML and replays every distinct input in laser test.

## Tables and failure

`web_lower` and `web_lower_parameters` consume instruction quadruples
(pc, opcode, first operand, raw number bits or UTF-8 byte count) and
half-open derive ranges into that table. Root instructions come first.
The slot slice records whether the slot is scalar and nonpersisted.
The parameter count represents the all-Input case used by witnesses.
The body result starts with eight u64 words holding the value, writes,
checks, stages, used temporaries and the three list counts. Each graph
row then holds tag, data, up to three earlier references, raw bits,
text bound and analysis flags. The flags are arithmetic, finite and
optional from low bit to high. Zero references denote absence. The
graph lives until the caller releases the returned prefix. See
[lowering.lsrk](lowering.lsrk) for the internal list tags.

The standalone builder returns the used word count. A negative result
publishes nothing. Capacity is -1 and malformed input is -3. Errors
-4 through -17 cover nonfinite literals, slot admission, stack underflow,
nested options, unbound parameters, unbound locals, unmatched jumps,
backwards joins, conditional writes, unknown functions, stack shape,
result count, derive writes and derive depth. Other refusals identify
the opcode by -100 minus its ordinal or the function by -200 minus its
ordinal. web_lower_reason emits the diagnostic text. web_lower_walk
constructs resource and page inputs, invokes the active group's K walker
and reduces its results. The modes test for extended operations, test
for a frame index or emit sorted, deduplicated reasons, respectively.

web_lower_bound_parameters accepts postorder WebExpr rows and optional
child triples. web_lower_graph also accepts mutable string spans, a
byte store, counts of initialized spans and bytes, and independent
scratch for folds. Preserve the initialized prefixes on a capacity
retry. Only a successful invocation publishes the new graph. The
checked-concat bound and all parent properties use the folded values.
String calls use the unchanged core-eval and stdlib K implementations.

`web_lower_lift` accepts postorder choice rows (key, known direction,
yes, no) and a list of roots. A zero key means a leaf. Directions are
unknown, false and true. It emits ordered tuples of leaf indexes and
returns the tuple count. A count of 65 discards the entire expansion.
web_lower_expand also interns condition keys in a sorted K arena, then
emits the exact leaf and branch sequence up to the limit. Zero denotes
a leaf call. A positive event joins the two preceding results under
the indicated condition. web_lower_field_matches selects either of
the two field predicates over byte spans for literal and partial text.
`web_lower_derive_facts` accepts opcode and argument pairs indexed by
offset, with owner and refusal flags. Bit zero in its result denotes a
constant. Bit one denotes possible refusal. web_lower_plan_facts
decodes raw derive ranges before computing these facts. web_lower_mapped
interns keys and renders the finite tree in a single invocation.

### Calling the graph writers

`web_lower_decode` projects raw code into the quadruples above. It
consumes the original string byte lengths, without copying any literals.
Concatenate the root and derive projections in a caller-owned window.
`web_lower_js_at` accepts one expression root and a set of proposed slots.
`web_lower_dependencies` marks a caller's slot bitmap, returns the union
of required helper bits and ignores analysis-only temporary children.
Use the stage head for dependencies of the whole stage list. `web_lower_emit`
emits the ordered statements. Its temp name spans use the same text
buffer as literals. Writes use the original slot names.

`web_lower_hint_values` returns a sorted, deduplicated delta of address
spans, including both arms of a choice. `web_lower_finite_lower` consumes
postorder mapped values and condition JS. Each row has key, direction,
yes, no, starting offset and byte length. A key of zero means a leaf.
The dimension mode correlates repeated keys. The numeric CSS writer
accepts an ordered slot span table. The owner resolves CSS property
names and permission to use the viewport for a percentage.

`web_lower_witness_js` formats a body value or the action's writes.
For witness assembly, pass the derive candidates first, then the actions.
Each candidate has three offset and length pairs for the name, raw code
and printed result. Use 0xffffffff for the printed offset of a refusal.
The index output starts with two spans for digest and recipe followed
by accepted and rejected counts. The successful rows have three spans
each for the label, digest and JS. The final spans name rejected bodies.
See [witness cases](oracle/witness_cases.lsrk) for an example. The caller
owns both output buffers. Compare only accepted rows when validating
a witness that permits unknown bodies.

### Publication files and validation

The adapter uses the lead's flat conversion from shared/adapter/file_map.rs.
The standalone build stages shared/file_map.lsrk unchanged as a sibling
module in scratch. The joiner locates the same module directly. K imports
WebFile, web_files_load and web_files_count. web_lower_artifact builds a
sorted map, keeps the last value for repeated paths and uses its ordered
spans for both canonical writers. Each input length is four little-endian
bytes. Each length in the canonical artifact is eight little-endian bytes.

web_lower_review runs the digest, header and unknown-name checks first.
It rebuilds the plan only when they pass. It rebases the accepted body's
three spans into a common byte store before checking equality. It returns
zero or the byte length of the first validation message. The Rust signature
has a String error, so the result carries no catalogue or severity prefix.
The user-facing serde implementations remain in Rust.

### Plan witness driver

`web_lower_plan_witness` owns decoding, admission, action input synthesis,
rendering and witness assembly. It takes the final artifact and recipe,
a common byte store, the string span table, and candidates in derive
then action order. Each candidate carries name offset and length, raw
code offset and length and parameter count. The scalar slot flags
and routed bit come from the plan view. Supply four u64 words per
instruction, one reusable graph buffer, and u32 scratch for the string
lengths and eight words per candidate. The private byte store must
hold the input plus generated JS. A capacity failure discards the
draft. An unreadable body becomes an unknown entry. The supported
expression subset is the one in `lowering.lsrk`. For scalar folding use web_lower_publish,
which accepts a previously computed artifact digest, TypeKind and
persist bytes, and three more scratch buffers for intermediate texts.
It constructs all admitted and refused rows in order. Validation checks
the header and fail-closed unknowns first, then compares every ordered
body field. witness_check.lsrk includes Unicode property transitions
checked by oracle/printable.rs for every scalar in the pinned toolchain.

`./check.sh joined` also checks embed, sanitize, facts, edits, lower and expressions in the shared build. The parent and standalone joiners normalize
indentation while leaving the upstream sources unchanged.


## Scaffolding

Outside the adapter directory, oracle has 748 lines of Rust, 1,213
of Python, 16 of Node and 1,035 of K tests and fixtures. The adapter
directory adds 497 lines of Rust and 12 of Python. The integration
driver includes the substitution snippets for the scratch tree.
Counts exclude generated bindings, data, recorded logs and dependencies.
None of this code counts toward Rust source coverage.
