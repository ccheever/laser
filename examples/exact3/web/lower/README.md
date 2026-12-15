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
