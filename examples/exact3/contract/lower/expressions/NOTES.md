# Expression integration

## For the lead

The frozen declarations suffice. Keep sources.txt in order, including
templates.lsrk after the exact-num writer. Deduplicate the identical
vendor paths. The group has 2,942 physical lines in the Rust inventory
or 2,949 segments in the aggregate ledger.

* Entry must assign occurrence IDs within the same checked generation
  used by the builder. Expose a lookup keyed by generation, scope and
  occurrence. Return a resolved reference kind and ID, its type ID and
  an explicit inference state for nested ternaries. Keep absence distinct
  from recorded inference failure. Fill a memo once at outer inference,
  preserve it during nested visits, and drop it at the outer return or
  refusal. See repro/checked_scope.lsrk and BLOCKERS.md.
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
