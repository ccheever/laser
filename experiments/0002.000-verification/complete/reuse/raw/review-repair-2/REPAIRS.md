# Review repair round 2 and final admitted fragment

[observed] Independent review confirmed another false positive in the first
repair: replacing the membership comparison's RHS by
`!{ return !(key < hi) }` returned false in Pilot for an in-range key, while
both proof routes still proved the old membership claim. A return nested in a
value block was being transformed by its enclosing unary operator. The root
review retains the actual probe and provenance; pre-round-2 implementations
are preserved under `before/`.

[observed] The root's bounded implementation instruction was to reject every
explicit consumer `Return`, retain tail-expression control flow, and report
the lost support rather than grow another abrupt-control implementation.
[observed] The actual typed AST is now recursively scanned for every explicit
return node and refuses it, regardless of nesting. The proof interpreter also
refuses any return node if called independently of the extractor. The positive
third maintenance edit is an equivalent reversal of the final empty-interval
conditional. The valid early-return source remains a negative admission test:
Pilot passes it and proof extraction refuses it. The codec library's own
selected-branch Return/None semantics are unaffected by this consumer restriction.

[observed] The alias audit also narrowed collection-valued initializers to
checked fresh `view.to_list` clones and the known fresh scanner return. A tuple
or Option initializer cannot silently retain list aliases. Collection-valued
name assignments and Option matches consume their source place; later source
reads refuse. These checks supplement the typed bridge's global rejection of
repeated parameter/local/pattern names. The experiment does not claim general
lexical shadowing, arbitrary aliases, composite collection construction, or
explicit consumer returns.

[observed] Focused actual-source probes in `probes/summary.json` establish:

- Baseline and reversed-condition consumer: Pilot passes; both routes prove.
- Inner shadow and the exact nested-return review defect: Pilot fails; typed
  extraction rejects before any caller proof.
- Empty-suffix condition and false short-circuit write: typechecked extraction
  succeeds, Pilot fails, and both routes produce caller counterexamples.
- Valid early-return and fresh composite collection construction: Pilot passes;
  the deliberately narrower source/proof fragment rejects them.

[observed] The prospective second-round repair timing began at
`2026-10-23T22:07:11Z`. Its tested code froze at `2026-10-23T22:07:58Z` (47 seconds),
with exact SHA256 values in `freeze.json`. This is an elapsed repair interval,
not human labor or per-route model accounting. The whole reviewed matrix must
be measured on this revision; older successful results are superseded.
