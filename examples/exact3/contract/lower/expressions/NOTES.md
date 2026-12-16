# Expression integration

## For the lead

The frozen declarations suffice. Keep sources.txt in order, including
templates.lsrk after the exact-num writer. Deduplicate the identical
vendor paths. Resolve ../num/records from base.txt once in the parent.
The standalone join uses the full num records, including NumAction,
and verifies the parent copy is a byte prefix. The group has 2,942 physical lines in the Rust inventory
or 2,949 segments in the aggregate ledger.

* Keep visits.lsrk outside sources.txt as in groups.assemble. The
  assembler feeds shared/typed, which is itself a dependency of visits.
  The sibling build uses stage_bindings and stage_admission with the
  lead's Plan snapshot. The standalone document matches the newer
  syntax publication with cs_visit_authored_next. The flat join can
  use the older document until the shared snapshot catches up.
* Expr and File now use the syntax document for original function
  declarations and the closed evaluator. K reads operators, literal
  bits, children and function bodies. The file loan contains fns only.
  Publish a job-wide CsAstLease for the expanded component and a second
  revision for share_calls rewrites, with a mapping from the original
  body to the rewritten body. A traversal of the original file cannot
  supply inserted lets, substituted props or generated references.
  Preserve occurrence identity separately from each document node.
* Scope, LocalScope and ValueScope now use K lexical resolution and VM
  slot assignment. The lowerer still needs the component frame producer,
  region and action metadata, write-id sites and a scope handle shared
  with the checker. The Rust type checker consumes Scope objects, so
  the adapter still materializes child scopes and lends their raw frames.
  Pass the checked scope handle directly to avoid replaying the directory
  on each identifier. Keep file-function parents isolated.
* Ty, Checked and FnBudget use the shared type, reference, shape and
  ternary services. Supply a sealed CtFileLease for the same original
  and expanded syntax generation, including typing, purity and external
  facts for each occurrence. The current header describes just a local
  projection. ct_infer_recording_ternaries closes the supplied answers.
  It still needs a provider that infers conditions, unifies branches,
  checks ascriptions and short-circuits at the actual failing child.
  Missing and failed are different states, even inside a failed job.
* Asm and Code now use cl_admit_pending immediately after
  cl_checked_emit, with the same builder, region, visit and body.
  The open typed visitor, actions and static derives use cl_expr_finish
  for plan_asm_finish and plan_builder_code. Keep the pool and index
  together across both paths, including the initially unindexed prefix
  of a resumed plan. The overlay leaves PlanBuilder::code intact for
  unrelated callers. Collections can use its own normal installer.
* What remains for expr.rs is the checked visitor that drives the open
  writer. Admission accepts an emitted range. It cannot select an
  origin, path or text operation, allocate string and type IDs for
  those operands, or decide where to place a label around a nested
  callback. Pass the job's live PlanAsm, destination, labels and patches
  through those visits, plus the same builder's type and string stores,
  code, index and links. The ABI currently borrows a snapshot per body.
  Keep fragments private until the enclosing writer finishes.
  Unary, default-number, shared derive, local, field, call, status and
  template emission now use cl_expr_fragment. They still need checked
  operands. The thunk index and equality services can identify component
  occurrences once the expanded document and checker events arrive.
  With N distinct ten-byte bodies the current projection reads
  5*N*(N-1) bytes and N*(N-1)/2 spans before admission. Keep those
  arenas live in the job to remove this cost.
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
