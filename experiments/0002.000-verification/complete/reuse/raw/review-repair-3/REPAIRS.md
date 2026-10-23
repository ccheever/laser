# Review repair round 3: closed dispatch shapes

[observed] Independent Codex review confirmed a third material consumer-model
false positive. Inserting an earlier `Some((bad_lo,bad_hi))` arm that always
returned false made actual in-range membership false, while the model executed
all matching `Some` arms and ORed their outcomes into the old claim. Earlier
successful matrices are superseded. The root retains independent review and
probe provenance; pre-repair implementations are preserved in `before/`.

[observed] The final narrowing admits only an Option match with exactly two
unguarded arms: one `Some` with a two-binding tuple payload, and one unit `None`.
Duplicate selectors, missing selectors, wildcard/other selectors and other
payload shapes reject in the actual typed AST bridge. The proof interpreter
independently validates that closed shape before evaluating the scrutinee, then
selects exactly one body. It does not implement general ordered patterns.

[observed] The dispatch audit also checks the fixed function envelope:

- The bridge admits exactly the two named public consumer functions, with the
  existing checked signatures, effect row, resolved callee identities, and no
  extra declarations. The interpreter now verifies exactly two distinct,
  ordered function records before constructing its lookup map.
- An `if` evaluates its typed Boolean condition once, then guards its two paths
  with that condition and its negation. These branch guards are disjoint.
- Option dispatch has two distinct exhaustive selectors and evaluates one body.
  No guards or pattern ordering are modeled. Explicit consumer returns remain
  entirely unsupported, and the preceding alias/binder restrictions remain.

[observed] Focused actual-source probes in `probes/summary.json` show baseline
and reversed-condition variants pass Pilot and both proof routes. Duplicate
`Some` and duplicate `None` variants fail the original-source fixtures and
reject extraction. Independent model-fault controls insert each duplicate into
a baseline AST, recompute its IR digest, and call each proof route: both refuse
with `exactly one Some and one None arm required`. These model controls test
interpreter admission, not source correspondence.

[observed] The [patch](patch.diff) is restricted to closed dispatch validation,
one-body selection, two actual source controls, and defensive exact function
record validation. Prospective round timing began at `2026-10-23T22:13:04Z`;
tested code froze at `2026-10-23T22:14:17Z` (73 seconds), with exact hashes in
`freeze.json`. This elapsed interval is not human labor or per-route model
accounting. The complete maintenance matrix is rerun in `raw/final-reviewed-3`.
No further broad refinement or language/control-flow generalization is added.
