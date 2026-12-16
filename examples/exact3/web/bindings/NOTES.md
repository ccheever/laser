# Bindings group

## For the lead

The local integration branch at 03cc742837 contains derives, windows,
expressions and shapes. Preserve WebPlan, WebScope and WebTimers as
published. The bindings probes lend raw tables for the lifetime of one
call. A missing table is distinct from an empty table.

The following operations use the names in the provider READMEs. The
signatures in [repro](repro) are proposed consumer views. Please assign
generation-scoped handles and preserve first-refusal ordering.

* The integrated probe feeds web_derives_call output to
  web_bindings_versions. The former accepts resolved flags and lexical
  values. On first use derive::call also lowers a body and publishes a
  definition with helper effects. Please expose that operation as
  web_derives_publish(plan, id, scope, edit dst), preserving the first
  refusal. K now orders the discovered inputs and marks navigation.
* Viewport and windows supply helpers on preclassified topology. For
  membership, expose the list-to-site mapping and lazy flag keyed by
  plan, node and frame. A zero pitch does not describe that mapping.
* Expressions supplies a bytecode reader for precomputed instruction
  facts. The new web_expr_scope mode 2 serializes already supplied
  value/index names. web_expr_frames mode 3 supplies the region handle
  on 296 pairs of guard and visit probes. We still need Scope::at_arm
  as web_expr_at_arm(plan, arm, edit frames) to construct the table,
  and web_expr_values(plan, scope, edit dst) for ordered
  individual strings and boundaries. The latter feeds shapes operations
  53 through 55. web_expr_finite must expose a resumable
  value, error or completion for the style census. Preserve the error
  message and helper effects of a failed mapping.
* CompileSession needs an overlaid source map and symbol edges in
  original definition order. A stop writer resolves an imported alias
  at a file, line and column. Unresolved edges and malformed numeric
  arms have different refusals. The session provider now queues operation 32 in
  cli_compile_session_symbols_json. The contract CLI owner still needs
  to return resolved edges from the overlaid sources. The consumer in
  repro/stops.lsrk proposes cli_compile_session_symbol_edges.
  The base JSON reader now handles the actual symbol response, including
  flattened sites, ordered definitions and the last function at each
  location. Supply the UTF-8 response for the exact overlay generation,
  or the equivalent typed edges. We still need the parsed assignment
  point to call point mapping and function bodies for those sources.
  The session response is currently borrowed from Rust for each lookup.
* Accepted the lead's WebMembership and separate WebRowPlanDeps record
  keyed by row_id. Keep WebRowPlan unchanged. Projection needs to supply
  the generation containing the code, arms, dependency, fast-slot and
  optional key handles. The row adapter now keeps only the emitted
  descriptor and its byte and fast-id loans across the callback. The
  arm map lives in K. Rust still constructs scopes and traverses the tree.
* The new shared/plan_view.lsrk supplies parent lookup over flat plan
  words. It has no lexical names, derivation publication or finite-value
  callbacks. Keep the generation of those facts aligned with WebPlan.
  We import WebSpan, WebRowPlanDeps and WebStyleParts from types.lsrk.
  Please expose the style census commit operation for declared masks,
  shadow alternatives, paint offsets and ordered errors.

The membership reader uses active/walk.lsrk for the local-slot test
in bindings.rs and the reached-slot closure in binding-members.rs.
It uses the lead’s code(plan) loan from shared/adapter/plan_view.rs.
The five plan imports match active byte for byte. The standalone
build also needs the private web_active_index from active/auth.lsrk
for two additional public predicates in walk.lsrk. Please include
that private dependency in the standalone recipe.

The Code loan omits visible bindings, drawing code spans, timer and
reply action ids, handler argument slices, component-frame slots and
owner flags. The adapter borrows those projected facts from the current
plan. The shared active walk closes the roots and resource references.
It supplies neither Scope::at_arm nor the list-window inclusion verdict.
Those remain necessary for a complete tree.

## Assembly

[The seven-group run](combined.json) joins embed, sanitize, facts,
derives, windows, bindings and shapes in GROUPS order. The row probe
consumes shape output directly. The group checked four runtime variants,
22 calls through the new version set, 68 cold windows and nine keys.
The 42-group join now fails on unresolved cl_text, cl_same and CL_NONE
in images.lsrk. Please stage its implementation dependencies in the
lead build. With expressions, both focused jobs fail Lean cutpoints in
web_expressions_copy and its callers. The smaller frame-only join passed.
