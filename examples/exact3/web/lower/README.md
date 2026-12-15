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
| lowering::Expr, slots, helpers, arithmetic, finite_by_construction, js, js_at | Expr, lower_slots, lower_helpers, lower_arithmetic, lower_finite, lower_js, lower_js_at | The body owns expression nodes and argument edges. A borrowed proposed-slot set selects the slot spelling |
| Stage, dependencies, emit | Stage, lower_dependencies, lower_emit | The body owns branch lists and writes until the caller commits its draft |
| Body, lower, parameters | Body, lower, lower_parameters | Lower owns stacks, locals, checks, temporaries and joins per attempt. Plans and parameters are borrowed |
| extended, refusals | lower_extended, lower_refusals | Lower collects reasons separately from the rejected draft |
| expr_analysis::capture_thunk, indexed, reused | lower_capture_thunk, lower_indexed, lower_reused | Facts owns the indexed cache. Scans retain no input |
| Navigation, navigation_hints, hint_values, constant, id_text | LowerNavigation, lower_navigation_hints, lower_hint_values, lower_constant, lower_id_text | Analysis borrows expression results and returns hint deltas and scope flags |
| expr_alternatives::Evidence, choice, matches, concat, field, call, attach, item_alternatives | LowerEvidence, lower_choice, lower_matches, lower_concat, lower_field, lower_call, lower_attach, lower_item_alternatives | One expansion owns a path, remaining leaves and intermediate choices |
| expr_finite::concat_choices, Template::slot, join | lower_concat_choices, LowerTemplate, lower_template_slot, lower_template_join | Finite expressions own shapes and ordered interpolation slots |
| DeriveFacts::compute, lazy_derive_entry, unfold_lazy_entry, finite_lower | LowerDeriveFacts, lower_derive_facts, lower_lazy_derive, lower_unfold, lower_finite_lower | Facts owns published derive flags. Each visit owns its cache and path |
| witness::canonical_artifact_bytes, canonical_artifact_digest | canonical_artifact_bytes, canonical_artifact_digest | Publication lends sorted files. The writer owns framing, hash state and result |
| BodyWitness, LoweringWitness, build_witness_for_files, build_witness, validate_witness | BodyWitness, LoweringWitness, build_witness_for_files, build_witness, validate_witness | Lower produces ordered body and unknown lists. Publication retains the accepted witness. Validation discards its reconstruction |

Use `./check.sh` with the pinned environment and RUST_TREE pointing to
the Exact3 checkout. Use `./check.sh bench` for alternating paired samples
of classifying the whole standard call roster. Compare elapsed nanoseconds
per pass and allocation requirements. Timing has no bearing on the rungs.

At the first checkpoint the roster harness has 40 lines of Rust,
112 lines of Python and 16 of Node. No adapter is counted as K.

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
ordinal. Rust still supplies the user-facing diagnostic strings.

`web_lower_lift` accepts postorder choice rows (key, known direction,
yes, no) and a list of roots. A zero key means a leaf. Directions are
unknown, false and true. It emits ordered tuples of leaf indexes and
returns the tuple count. A count of 65 discards the entire expansion.
`web_lower_derive_facts` accepts opcode and argument pairs indexed by
offset, with owner and refusal flags. Bit zero in its result denotes a
constant. Bit one denotes possible refusal.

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
