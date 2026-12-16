# Forma view integration

The forma_params group has only a ledger. The Rust app index still provides
relocate, loading, levels, compilation and use sites. The source group is
private to the Contract binary. Five assigned suites exercise compiler or
export paths that never call the four view modules.

## Friction

The release artifacts use panic=abort. The first standalone rustc link
reported "the crate serde_json requires panic strategy abort which is
incompatible with this crate's strategy of unwind". The harness now passes
-Cpanic=abort. No compiler change is needed.

### Joining style and base

With the unchanged module from kernel/style/shared/vendor.py scale and
base 007 in the same directory, a K root importing base_digits from
number.lsrk and ks_scale_lookup from scale.lsrk fails with
`scale.lsrk: K line 432: shared type `base_Decimal` conflicts with a declaration in fields.lsrk`.
Both modules include the base number layouts. I wanted to import both
providers as published. The staging script scopes style's two embedded
number record names in scratch. Both vendored sources stay unchanged.

The scale module also reexports base_compare, base_scalar and base_validate.
The next build failed with `[LSR0203] duplicate native export 'base_compare', also defined by text.lsrk`.
The same scratch-only scoping now covers those three functions.

### Arena in a column loop

For the loop over shadow columns in forma_base.rs, placing the local
arena in the per-column loop failed at the loop head with
`view.lsrk: K line 1298: [LSR1005] cannot consume outer moved value inside a loop body`.
The shape was a loop over four columns with
`var folded: Arena[u32]=arena_new(0)` and `folded.push(bits)`
inside. I wanted a fresh arena dropped at each loop exit. I keep one
arena outside the loop and save the starting index for each column.

## Remaining ownership by source

* **forma_answers.rs** uses the param owner's relocate callback to
  unband package diagnostics, choose declaring files, and map component
  default spans. The K projection consumes the relocated diagnostic.
  The sibling ledger still has no K implementation for this callback.
* **forma_base.rs** needs the retained server snapshot, request lookup,
  exact_forma fold, scheme and role values, level records and style
  provenance. The available style lookup supplies scale values, with
  a 32-term and 32-level expression evaluator. Full resolve tuple
  assembly, presentation, IR and warnings still use Rust.
* **forma_explain.rs** needs loaded files, the shipped-target and icon
  selection routines, lowered plans, source maps and icon use sites.
  The driver and param callbacks do not yet supply these as K loans.
* **forma_packages.rs** needs loaded package roots, confined reads,
  canonical paths, directory entries, symlinks and traversal errors.
  Rust supplies parsed declarations and operations and still runs
  read_only and in_package. A K sort or digest cannot establish file
  ownership. A real replacement needs the server effect sequence,
  app index and graph tied to the same snapshot.

No change to the shared schema is requested. The available edit reader
works on request packets. It does not expose the resulting folded app
snapshot or the files_json projection this group consumes.

## Tests and integration

The stock reference exits 101 and a small-stack worker aborts. The
assigned forma_var case at line 149 expects a hint absent in the stock
diagnostic. The other compiler and export suites forma_scheme,
forma_base_scale, forma_base_shadow and forma_base_expression also
do not enter these private binary modules. Four forma_serve_packages
cases take check or gen paths. Reaching those inputs through the real
implementation requires the corresponding compiler, export or command
owner. The two wholly replayed files still depend on a passing
integrated suite for rung 3. The dependent exact-agent-mcp consumes
the library and cannot establish coverage for a binary-private module.
