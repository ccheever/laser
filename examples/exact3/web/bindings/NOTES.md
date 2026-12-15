# Bindings group

## For the lead

The local integration branch at 74a884c05 contains derives, windows,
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
* Windows supplies web_window_pitch for a preclassified topology. For
  membership, expose the list-to-site mapping and lazy flag keyed by
  plan, node and frame. A zero pitch does not describe that mapping.
* Expressions supplies a bytecode reader for precomputed instruction
  facts. Expose web_expr_frame(scope, depth) and web_expr_values(plan,
  scope, edit dst) in visible frame order. The latter feeds shapes
  operations 53 through 55. web_expr_finite must expose a resumable
  value, error or completion for the style census. Preserve the error
  message and helper effects of a failed mapping.
* CompileSession needs an overlaid source map and symbol edges in
  original definition order. A stop writer resolves an imported alias
  at a file, line and column. Unresolved edges and malformed numeric
  arms have different refusals. This requires the contract CLI owner.
* For the shared rows add codes, collection, visit, arms, omit_empty
  and deeper to a membership descriptor. Add deps, fast and key as u32
  handles and dominated as a u8 flag to WebRowPlan. The optional key
  identifies normalized bytes. A local Rust carrier currently preserves
  the handles across K calls. Do not retain borrowed slices there.

## Assembly

The six-group build joins embed, facts, derives, windows, bindings and
shapes in GROUPS order. The row probe consumes shape output directly.
Adding expressions hits a Lean cutpoint failure in web_expressions_copy.
All groups together encounter duplicate dg_boundary in the two records
sources named in [combined.json](combined.json). The group script exits
nonzero for the full failure. No shared declaration or sibling file
was edited.
