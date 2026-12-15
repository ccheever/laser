# Joining proof

Use the order in [sources.txt](sources.txt). Stage text.lsrk from
vendor/base and root.lsrk from vendor/paths as siblings, then import
base_validate, base_scalar, base_compare from text and cli_parent from
root. Stage shared.lsrk from the parent and store.lsrk from this group.
Import CliSpan from shared and CliProofSite, cli_proof_load and
cli_proof_locate from store. Reuse the paths module when linking both groups. The snapshot
copies are unchanged. Joining the proof files keeps the arena loans
and the CliProof record private.

## For the lead

No change to shared.lsrk requested. The seven source and path modes
plus path-based sharing use cli_proof_advance over cli_proof_request. See the op table in
[entry.lsrk](entry.lsrk). Mode 8 begins at the checked expansion.
Lend 101 zeroed u64 words per operation sequence. K writes its cursor
and pending operation, then up to eleven CliCompletion rows.
A nonzero status ends the pass at the first refusal. In the compiler
join, retain the checked document through the synchronous writer, let K
resolve the fault offset in its site arena and release on either outcome.
The scratch adapter in oracle/adapter is independent of the aggregate
adapter and uses no replacement Rust Lean writer.

The projection in packet.rs and document.rs is private to these writers.
It still needs a producer over the final leased checker and syntax
documents. It is not a shared schema or a replacement for CliStoreRow.
The adapter uses Rust for document construction and dependency queries.
The driver group must supply admission, normalization, imports, type
checking and lowering before these entry points can run entirely in K.

The assigned tests exercise compilation and the runner. Their twelve
source inputs are in the differential run, but a runner replay needs the
driver and runtime lanes. Keep their test row at rung zero until then.
Run ./proof/check.sh from the CLI directory. Its final exit includes
the failures in the stock and adapted suites.

The adapter links the query groups separately in [queries.py](oracle/queries.py).
Their original source files are under vendor/lower, vendor/syntax,
vendor/plan, vendor/types and vendor/base. Reuse the joined dependencies when present.
The scratch library stages imports at the top and inlines base text with
its ABI annotations omitted so the proof archive exports those symbols
once. Inlining lets the Lean checker see the no-allocation callees.
Join selectors.lsrk after the dependency files listed in oracle/queries.py.
The query bindings provide cl_expr_command_args, cli_proof_event,
cli_proof_terminal, plan_runner_owned_source, ct_records_is_record_call
and cl_formats_records. The checker supplies namespace membership.
K selects primitive, tagged enum, action or record and joins each type
vector with its syntax declarations as it walks each component.
