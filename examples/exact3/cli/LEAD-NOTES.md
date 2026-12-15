# CLI integration notes

## admission

Import `XcliAdmissionContext`, `xcli_context`, `xcli_context_bind`,
`xcli_context_find` and `xcli_context_call` from
`shared/admission_context.lsrk` as the sibling `admission_context.lsrk`.
The join stages the original file. Keep the Plan, SourceMap and cwd
loans at the foreign boundary. Use `xcli_admit_style` for the suffix
and full node number, then `xcli_context` in place of the missing vs
refusal branch and key dispatch in ranges_for_key. Bind with
`xcli_admit_lookup` and use find for node bindings. Use call in place
of the two call_sites closures. An explicitly listed empty set suppresses
key search for missing constructs, while a refusal searches by key.

This removes the context dependency from `cli/src/ops/check_admit.rs`
(426) and `cli/src/ops/check.rs` (417) once the consumer lands. Source
lookup and result materialization need their own checks.

## release

Use the same sibling `shared/admission_context.lsrk` through the
admission group. Feed the mapped plan and source loans and the actual
target host to its query. For `refusal_ranges` use missing=false.
Do not recreate the clipboard predicate or rebuild an index of authored
sites in release. This removes one dependency from
`cli/src/ops/release.rs` (1,156). Its packaging and provider seams
remain separate.
