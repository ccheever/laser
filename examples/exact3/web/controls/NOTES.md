## For the lead

Keep the lexical group order. The imports from types, text and json are
all at the front of a_boundary.lsrk. The fixture-only core-engine and
libm vendor files do not belong in the production join.

No change to the frozen record definitions is needed to build this
group. For the next integrated pass, expose the following borrowed views
from the owners. These signatures describe the local transport in
oracle/plan.rs, oracle/inputs.rs and oracle/adapter/flags.rs.

* From events and active, provide event kind, action, arguments, and
  ordered slot and derive reads per lowered handler including route input
  membership. Use one based absolute links in the input to
  `web_control_admit(x: Slice[u32], edit m: Slice[u32], edit result: Slice[u32]) -> i64`.
  The ancestor, binding and write rows are documented in README.md.
* From projection, expressions and regions, provide the included and
  repeated flags, lowered editable status, bound and reader flags,
  pressed button tag, choice literals, route selection and generation.
  Freeze these before calling controls. For cold subjects the evaluator
  must return a Boolean, option presence, or unknown under the plan's
  initial root scope. The group supplies eligibility and purity checks.
* Keep the early verdict once per plan generation. Give wrapper consumers
  the document handle before projection. The source row in the result
  addresses the parallel origin table, including declaration and binding
  lookups. Carry strings and map handles with that generation.
* The hooks owner packs the 42 flags in flags.lsrk declaration order.
  Retain the existing shared activation path when bit 1 of
  web_control_flags is clear. On the text-only path use the K writer
  and row parts. Each result is a length with no NUL terminator.

The full Cargo run started before the JSON and cold additions. Its
results are separate from the final adapter suites. Never infer rung 3
from a green control-only run.

### Combined assembly

The merge of 74a884c05 resolved the earlier json.lsrk ambiguity. The
lead assembler now succeeds for embed, events and controls. It stops on
the full set even with controls removed. For records, please include
just one copy of dg_boundary when joining records/linked/private.lsrk
and records/vendor/diag/record.lsrk. The control group needs neither
definition directly. No shared type change is required.
