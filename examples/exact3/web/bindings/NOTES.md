# Bindings group

## For the lead

At 49a000de2 there is no derives or windows group. The embed group file
windows.lsrk handles a different boundary. To finish the group, expose
the following read-only inputs under the same plan generation. All ids
and handles are u32 and optional handles use zero for absent.

* For version_inputs, provide web_derive_validates(plan,id) -> bool,
  web_derive_call(plan,id,scope,edit dst) -> i64 and
  web_derive_resource_input(plan,id,edit dst) -> i64. The two writers
  need UTF-8 bytes and the ordered refusal on failure. For selection_by
  also provide web_derive_string_checks(plan,offset,len) -> bool and
  web_derive_needs_transaction(plan) -> bool.
* For scope_runtime provide web_viewport_list_enabled(plan) -> bool.
  For row_plan and members.tree expose per-site parent and arm paths,
  visit frames in visible innermost order and the list's window policy.
  Stand-ins currently accept those immutable facts directly, including
  the viewport bit and triples of parent, outer arm and dead flag.
* Add a WebMembership record for the rows of WebMemberTable. Use u32
  handles codes, collection, visit and arms, plus u8 omit_empty and
  deeper. Each arm must resolve to the ordered membership of its child.
  Add u32 deps, fast and key plus u8 dominated to WebRowPlan for
  binding_elide::RowPlan. Its key is the optional normalized expression
  id. The existing row_id, members and bindings cannot identify that key.
  Keep dependencies borrowed through scope and facts for the whole call.
* For constants and stops provide the validated plan-to-core-eval view,
  the source map, per-file symbol definitions and writer arm spans. For
  Site::binding expose projection's node style filter, finite expression
  lowering, paint and token deltas plus the census sink. The private K
  probes use wire bytes, owned-slot flags and writer triples meanwhile.

The lead assembler accepts embed + facts + bindings. The full group
assembly fails on records/vendor/op/json.lsrk versus base json.lsrk.
Without records, sanitize/vendor/contract/url.lsrk expects CtUrlRefusal
from shared.lsrk but facts joins the plan module of the same name.
See combined.json and run ./check.sh combined for both errors. Distinct
vendor module identities or a dependency-specific join order are needed.
No sibling or shared declaration was edited.
