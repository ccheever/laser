# Expression integration

## For the lead

The frozen declarations suffice. Keep sources.txt in order, including
templates.lsrk after the exact-num writer. Deduplicate the identical
vendor paths. The group has 2,942 physical lines in the Rust inventory
or 2,949 segments in the aggregate ledger.

* The consumer in visits.lsrk imports the lead's occurrences, typed and
  functions modules. Stage it as a caller of expressions.lsrk. Keep the
  assembler manifest separate to avoid making typed.lsrk import itself.
  Remove table.lsrk from the assembler join and import base_map_bytes
  from the same table module as functions.lsrk. See oracle/services.py.
  A flat parent join can append visits.lsrk after the three shared
  modules and the expression sources, stripping its import lines.
* The function map, resolved load checks and scoped ternary records now
  run through these services. The remaining need in expr.rs is a live
  projection from the checked file to ordered expression children and
  scope edges. Supply the checked lexical reference kind and target,
  a type handle for each visit and the actual branch inference events
  for Ternary, Let, Match and Typed. The types group's ternaries.lsrk
  records supplied results. It does not compute those results. Preserve
  missing versus failed versus typed, even on early exits.
* Give the active builder a way to admit an emitted range and return
  its code handle in one K invocation. The native adapter currently
  replays the private emission on receipt of the offset and compares
  all bytes before cl_typed_commit. A persistent job would avoid that
  replay and rehydrating the function arena for each query.
* cl_expr_code consumes postorder rows as specified in README.md. It
  returns a length including Return. Discard the body on CL_NONE. An
  unprojected expression still needs the typed visitor. Supply checked
  type and string IDs from the same builder that will intern this body.
* Join callback_scope.lsrk with callbacks.lsrk. The live adapter inserts
  the typed arrow at the split returned by cl_expr_callback_scope. Keep
  the builder’s actual branch target and parameter types in the same
  generation as the child visit. On failure unwind only the locals this
  callback reserved, preserving any effects of a failed nested request.
* Consume cl_declare_shapes through the first failed ty_id in order.
  Initialize the static derive cache once on admission. A retry retains
  the name order and generation. cl_expr_static_program issues reservations
  before reporting a shape mismatch. Install a derive only after both
  the body and derive are public to the same job.
* cl_expr_eval_begin requests shared bodies and a temporary builder.
  cl_compile_route_pages_plan selects the first pages attribute per
  route before cl_compile_assert_plan runs. Supply a code or diagnostic
  handle for each side. On any error discard the temporary plan. Use
  cl_expr_eval_reply for declaration, bake and finish completions.
* cl_expr_action_step selects the publication order. Supply the origin,
  sites and builder from the live action. Rebase the writes appended
  since admission only. Feed cl_expr_write_scan breadth-first child
  counts and the four span words from each checked write-id read.
  cl_expr_match_step borrows classification, pattern and binding
  services from match_view. Abort the private frame on service refusal.

The Cargo evidence uses borrowed Rust projections at these boundaries.
It does not establish that the full K entry job can yet call this group.
