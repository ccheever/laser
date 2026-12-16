# Syntax expansion

This group owns the four Rust files in [coverage.csv](coverage.csv).
See [NOTES.md](NOTES.md) for the expansion interface. The plan and the
lead's numbered schema govern all document handles.

| Rust item | K entry and state owner |
|---|---|
| share::share_calls | cs_share_calls owns occurrence counts, visibility, strict order and generated lets. The caller supplies the function predicate. |
| subst::Replacement, SubstitutionValue::replacement and free_names for String and Expr | cs_su_lookup encodes the two CsReplacement alternatives with a status and a handle. cs_su_mentions and cs_su_free query the borrowed rows. Identifiers keep use-site spans. |
| Subst::new, values, with_resources, into_calls, with_value_only, map, value_only | CsSubst holds document-local table IDs and call policy. The expansion owns the binder stack and borrows the maps. |
| subst_values, renamed_locals, substituted (test), subst_expr | cs_subst_values and cs_subst_expr own capture avoidance, name allocation and curried argument placement. |
| subst_request, subst_outcome_subject | cs_subst_request and cs_subst_outcome_subject own request and continuation scopes and lifted names. |
| subst_stmts, stmt_occurs | cs_subst_stmts and cs_stmt_occurs own statement scope, callee boundaries and target renaming. |
| derives::resolved_derives, share_props | cs_resolved_derives and cs_share_props own dependency order, read summaries, reachability, budgets, let placement and errors. Original binding IDs stay with the component. |
| calls::MARK, LIMIT, size, shown | CS_SU_MARK, CS_SU_LIMIT, cs_su_size and cs_su_shown own marker, count and prefix decisions. The caller lends statement IDs or UTF-8. |
| Ambiguous (span, name, what, owner, declared), ID, message, ambiguous | Type 124 rows (CsAmbiguous), CS_SU_AMBIGUOUS, cs_su_message and cs_ambiguous own classification, order and diagnostic text. |
| expand_file, resolve, hygiene | cs_expand_file, cs_su_resolve and cs_su_hygiene own local and lifted expansion, path, curried set, numbering, body size and ordered deduplication. |

K works in a private generation of the document with disjoint synchronous
loans. Only the expansion publishes completed results and their error list.
Discard all unpublished lengths on insufficient space, cancellation or a
trap and retry from the original. A trap has unknown charge. The Rust API
owns its incoming AST, callback, buffer loans and final materialization.
There is no direct motion dependency in these files.

## Running the checks

With the pinned tools and caches in the environment, set `RUST_TREE` to
the Exact3 checkout and run from this directory.

```sh
./check.sh build
./check.sh
./check.sh bench
bash oracle/mutate.sh $(cat sources.txt)
```

The first command works without Rust source. It builds the group and the
lead's two-module join with lex, tree, members and walk. Both builds target
native64 and wasm32. The second command also recaptures the committed
vectors, runs Pilot and the two native arms, checks Wasm in Node, rejects
five directed mutations, and runs the original syntax and validate tests
in the same scratch tree before and after installing the adapter.
A separate executable compares seven crate-private cases. The first line of output names the
scratch directory under `CARGO_TARGET_DIR/substitute`. Compare its
`evidence.json` with the [recorded results](evidence.json). No source
from the Rust checkout is required to generate production K.

The last two commands reproduce the [prefix benchmark](oracle/bench.csv)
and an additional sample of one fault per K file. Set `SU_MAX` and
`SU_SEED` for a larger or different sample. See [research.md](research.md)
for the measurement scope, failed attempts and limitations.

## Accounting

The expansion owns the private allocation cursors, stack, serials,
diagnostics, placement charges and release of scratch frames. Its caller
owns the storage lifetime, retry policy and publication of a complete
generation. The test adapter translates Rust trees and reference-bearing
results, lends growing buffers, calls the supplied predicate on request,
and applies the retained-name list to the caller's map. The shared walker,
schema and grammar table belong to the syntax groups that provide them.
No external library or additional Exact3 port was required.

Scaffolding counts exclude generated bindings, data and reports. The
adapter has 714 lines including its generator and runner. The other
oracle sources and check.sh have 995 lines. The 115 committed vector
rows are separate. None of these counts contributes to ported lines.
