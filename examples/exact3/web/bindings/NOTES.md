# Bindings group

## For the lead

The local integration branch at 513a16a27 contains derives, windows,
expressions and shapes. Preserve WebPlan, WebScope and WebTimers as
published. The bindings probes lend raw tables for the lifetime of one
call. A missing table is distinct from an empty table.

The following operations use the names in the provider READMEs. The
signatures in [repro](repro) are proposed consumer views. Please assign
generation-scoped handles and preserve first-refusal ordering.

* Derives supplies web_derive_emit for the runtime. The missing
  web_derives_call(plan, id, scope, edit dst) needs to emit a validated
  invocation with its lexical arguments for version_inputs. The consumer
  also needs validation, resource accesses and string-check facts.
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
  arms have different refusals. This requires the contract CLI owner.
* Accepted the lead's WebMembership and separate WebRowPlanDeps record
  keyed by row_id. Keep WebRowPlan unchanged. Projection needs to supply
  the generation containing the code, arms, dependency, fast-slot and
  optional key handles. Rust currently owns the cross-call tables.

## Assembly

[The seven-group run](combined.json) joins embed, sanitize, facts,
derives, windows, bindings and shapes in GROUPS order. The row probe
consumes shape output directly. The full join stops at NumWidth in
edits/vendor/num/records.lsrk and modes/vendor/modes_join.lsrk.
Adding expressions to the seven groups stops at NumDecimal in the
windows and expressions copies of vendor/num/records.lsrk. Dropping
windows exposes a [cutpoint failure](oracle/expressions-cutpoint.txt)
in web_expressions_copy, then web_expressions_render and web_expr_read.
The group script exits nonzero for the full failure. The lead needs
one definition per shared numeric record. All sibling files remain
unchanged.
