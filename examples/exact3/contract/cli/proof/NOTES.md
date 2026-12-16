# Joining proof

Use the order in [sources.txt](sources.txt). Stage text.lsrk from
vendor/base and root.lsrk from vendor/paths as siblings, then import
base_validate, base_scalar, base_compare from text and cli_parent from
root. Stage shared.lsrk from the parent and store.lsrk from this group.
Import CliSpan from shared and CliProofSite, cli_proof_load and
cli_proof_locate from store. Stage lean_emitter.lsrk and lean_list.lsrk from
../shared and import CliLeanEmitter and cli_lean_begin from the first
and CliLeanList, cli_list_begin, cli_list_request and cli_list_supply
from the second. [join.py](oracle/join.py) writes these imports. Reuse the paths module when linking both groups. The snapshot
copies are unchanged. Joining the proof files keeps the arena loans
and the CliProof record private.

## For the lead

The lean::list seam is adopted in [walk.lsrk](walk.lsrk). Two gaps in
the published form, with what the walk does instead:

1. An operation that opens an item. The walk writes each item in place.
   It supplies an empty fragment before the item, so the turn writes "["
   or ", ", and then the item's writer appends. The turn counts the item
   when it is opened, not when it is complete. Brackets, separators and
   the rollback still come only from the turn. Cutting each finished
   item out and supplying it copies a nested item once per level. On
   depth-true.0 that took 188 s against 5.7 s for the old walk. Please
   add `cli_list_open(edit turn:, edit emitter:, edit bytes:, operation,
   index: u32) -> bool` with the separator rule of `cli_list_supply`, or
   document an empty fragment as the open step.
2. cli_lean_append is not called per fragment. Pilot copies the whole
   caller arena into each call of an imported function that edits it.
   The joined walk made about one append per byte and a replay of
   components.0 and depth-true.0 took 1,002 s. walk.lsrk has a private
   cli_proof_emit with the same rule on the same CliLeanEmitter record,
   which took that replay to 37 s. Only cli_list_supply crosses the
   module, once per item and once per close. The reproducer is
   [repro/pilot_copy](repro/pilot_copy). Once Pilot lends the arena,
   cli_proof_emit can be replaced by cli_lean_append.

The walk passes checked: 0 to cli_lean_begin because the projected
packet carries no checked document ID. It passes the start row as root.
Each walk owns one emitter. Shapes and sharing still join their walks
in a lent destination. Adopting lean::Emitter across the whole document
is the next step and is not done here.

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
