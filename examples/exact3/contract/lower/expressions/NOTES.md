# Expression integration

## For the lead

The frozen declarations suffice. The group uses the shared foundation and
base number, Plan value and assembly modules, and the collection width
projection from contract types. Join sources.txt in order and deduplicate
vendor paths. The group count is 2,942 physical lines or 2,949 split lines.

* cl_expr_code(rows, edges, edit code, expr, scope, locals) returns length
  including Return. The current input is a postorder checked projection
  described in README.md. It needs an entry mapping from checked expression
  occurrences to these IDs, and resolved IDs for names, strings and types
  from the same live builder. A raw CsExpr ID alone is insufficient.
  A CL_NONE return discards the body. Do not publish partial bytes.
* cl_declare_shapes returns a schedule for ty_id. Entry consumes the
  prefix through the first failure, in order. cl_expr_static_binding and
  cl_expr_static_ref use a job-private derive cache in checked name order.
  Pass initialize only on admission, never on retry. A derive completion
  requires the code and type to have been committed by this builder.
* cl_compile_assert_plan operates on left and right code requests. A
  successful response retains only its ID. The caller supplies a temporary
  builder, a checked file and the ordered code and diagnostic stores.
  Route pages use cl_compile_route_pages_plan before this same loop.
* cl_stmts takes a checked block, with expression and statement occurrences
  in the same generation. It still needs effects, site and origin
  publication in the action visitor. Bind match subjects and arm sources
  through match_view before supplying the arm edges. The sharing visitor
  must issue any shared read before compiling its body.

The remaining entry paths need a shared live ClLowerer with scoped lookup,
type reservation, string and body interning, diagnostic storage and final
Plan publication. The staged Plan builder in the Plan crate supplies
operations on its own arenas. This group has no handle to those arenas in
a live contract lowering job. The standalone tests use borrowed projections.
The Rust adapters are evidence at those seams only.
