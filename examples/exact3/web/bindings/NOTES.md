# Bindings group

## For the lead

The local integration branch at 9103dc16d5 contains derives, windows,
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

The new expressions/plan_inputs.lsrk supplies dataset projections
and a color check. Neither operation supplies the per-value lexical
spans or the scope of an arbitrary arm. The shared file map stores
paths and bytes. The stop writer still needs a compiler resolution
for the exact overlay generation and source points.

## Assembly

Please align the route codec and location declarations in routing
and regions with core-eval/vendor/route, and give history and split
different private names for web_split_stack. The [full join](combined.json)
at 9103dc16d5 reports ten conflicts. Removing just routing exposes
the same route declarations in regions. Removing both still leaves
web_split_stack. The binding imports match core-eval byte for byte.

The focused 14-group assembly plus shared passed on both targets,
including 6,728 bindings calls, 189 embed calls, four derive variants,
22 invocations, nine scope results, nine shape keys and 68 cold lengths.
The full failure is preserved even when that comparison passes.
