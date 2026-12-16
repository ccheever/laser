# Syntax expansion

This group owns four files. The interface below is the target. See
[coverage.csv](coverage.csv) for the tested subset. The plan and the
lead's numbered schema govern all document handles.

| Rust item | K entry and state owner |
|---|---|
| share::share_calls | cs_share_calls owns occurrence counts, visibility, strict order and generated lets. The caller supplies the function predicate. |
| subst::Replacement, SubstitutionValue::replacement and free_names for String and Expr | CsReplacement, cs_su_lookup and cs_su_mentions borrow replacement rows. Identifiers keep use-site spans. |
| Subst::new, values, with_resources, into_calls, with_value_only, map, value_only | CsSubst holds document-local table IDs and call policy. The expansion owns the binder stack and borrows the maps. |
| subst_values, renamed_locals, substituted (test), subst_expr | cs_subst_values and cs_subst_expr own capture avoidance, name allocation and curried argument placement. |
| subst_request, subst_outcome_subject | cs_subst_request and cs_subst_outcome_subject own request and continuation scopes and lifted names. |
| subst_stmts, stmt_occurs | cs_subst_stmts and cs_stmt_occurs own statement scope, callee boundaries and target renaming. |
| derives::resolved_derives, share_props | cs_resolved_derives and cs_share_props own dependency order, read summaries, reachability, budgets, let placement and errors. Original binding IDs stay with the component. |
| calls::MARK, LIMIT, size, shown | CS_SU_MARK, CS_SU_LIMIT, cs_su_size and cs_su_shown own marker, count and prefix decisions. The caller lends statement IDs or UTF-8. |
| Ambiguous (span, name, what, owner, declared), ID, message, ambiguous | CsAmbiguous, CS_SU_AMBIGUOUS, cs_su_message and cs_ambiguous own classification, order and diagnostic text. |
| expand_file, resolve, hygiene | cs_expand_file, cs_su_resolve and cs_su_hygiene own local and lifted expansion, path, curried set, numbering, body size and ordered deduplication. |

K works in a private generation of the document with disjoint synchronous
loans. Only the expansion publishes completed results and their error list.
Discard all unpublished lengths on insufficient space, cancellation or a
trap and retry from the original. A trap has unknown charge. The Rust API
owns its incoming AST, callback, buffer loans and final materialization.
There is no direct motion dependency in these files.

## Measurement plan

The named workload is stripping instance suffixes from the same mixed
set of action names in optimized Rust and K. Compare returned byte counts,
alternate the first arm of each pair and report raw elapsed nanoseconds,
a repeat Rust control and storage used. This measures the call boundary,
not the cost of a whole expansion.
