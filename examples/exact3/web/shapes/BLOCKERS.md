# Web shapes

## Friction

K needs an explicit unit return type for a writer. A declaration like
`fn put(edit p: i64):` produced `K line 5: expected a function name and return type`.
Use `fn put(edit p: i64) -> unit:` for the cursor update. No compiler change needed.

### Sibling run cutpoint

The first stable-order scan of web/src/shapes.rs used

```
while end<order.len and web_shapes_same(a:, e:, t:, lhs: order.at(end-1), rhs: order.at(end)):
    end+=1
```

The release static library reported
`Lean certify gate failed on \`shapes\` (287 residual site(s)): web_shapes_read (function 30) failed Lean cutpoint check`.
The joined unit built after naming the loop bound and previous index
and moving the predicate to an early break. The changes were tested
together. I have not isolated which expression lost the proof. I would
like the diagnostic to identify the expression. See LLP 0037.001.

## Ownership and integration

* shapes.rs depends on the binding graph, census, literal projection,
  handler walk, leaf update indices and route ancestry. The bindings
  slice supplies style flags but lacks runtime_id and fixed_value.
  Derives lists leaf_updates.rs as untouched. The selection map and action/body
  intern table belong to the same plan generation. A per-call writer
  cannot be the owner of either table. The adapter currently supplies
  the candidate rows, stores the result and drains the view batch.
* The shared script-escape guard at the data sink is required by
  web/src/sanitize_tests.rs:818. The first linked trial removed that
  literal call and the unchanged publisher lint failed. Restoring the
  Rust guard fixed the lint. Its source-level mutation must be ported
  with the sink by the owner of that test.
* component_factories.rs needs the lowerer's finite-expression proofs,
  the effectful scopes for slots and actions, and the shared set of
  emitted definitions. The code that requests those bodies and records
  each new definition remains Rust.
* view-arms.rs needs the scoped expression callback and ordered changes
  to the shared census, including route selectors and list windows. The
  scoped callback executes in Rust. K emits the declarations and deltas.
* markup.rs still needs Rust lowering and binding values and a URL join
  and scheme decision for each href. The shared K sanitizer does not
  implement the url::Url relative reference join here.
* markup-row.rs needs the authored syntax tree with source spans, the
  capture and binding graph, resource and live reply maps, JSON answer
  values and activation indices. A Rust lookup still computes the
  authored diagnostic. K does not own the deferred and baked caches.

The detailed requests for the lead are in web/shapes/NOTES.md. The lane
does not own these sibling producers or the Rust tests of their contracts.
Browser execution is missing node_modules/playwright-core in the pin.
The brief prohibits installing it. Preserve all failures in the report.

## Checks outside this lane

Both full Cargo packages exited 101. All 43 web and five routes
failures were independently reproduced at this pin without the
adapter. Examples include unavailable browser dependencies and Git
input listings, stale publication hashes and byte budgets, retired
syntax and recorded route expectations. See the four Cargo diagnostic
files in web/shapes/oracle/failures. This lane cannot edit stock
fixtures, other groups' bodies or the tests to change that result.
The root npm gate timed out. Its four component checks passed separately.
This is a shared-host timing issue, independent of the Cargo failures.
