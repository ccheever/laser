## For the lead

Use the existing v1 kinds 22–25 and 80–81. The new CliValueFrame and
CliBare records are private to the typed projection. They carry no new
shared state. I need these producer interfaces before replacing the
remaining Rust joins.

* Targets has cli_declaration_issues on a projected declaration
  and shape error. The joint reader needs an original path lease,
  immutable JSON root lease and optional shape error ID. Return an
  ordered list of CliPreflightDiagnostic IDs. The interface and
  module readers need a result containing a CliPackageRequirements
  ID or the first message ID. The layouts exist in shared.lsrk.
* The module join needs the original declaration, entry, span and
  origin leases and a writable syntax document. Please designate the
  shared owner of ModuleDecl, substitute and use rows and the point
  where an earlier successful prefix is published. The implementation
  policy and local schema pass need the same document. The current
  shape projection writes rows 33, 37 and 38 with the input span.
* Paths and session should agree on how to pin captured text while
  retaining a resolver boundary. The capture store publishes stable
  u32 IDs in read order and a separately sorted path index. A native
  caller still holds Arc handles. K now uses a 64-bit attempt token in
  its private six-word header. Total bytes beyond a single u32 loan
  still need a segmented transport.
* Graph should lend selected package root and JSON leases in resolution
  order, including consulted names on failures. The shared graph
  operations consume completed lookups. A selected dependency callback
  still needs a source of those completions. Analysis needs a lowerer
  classification for a written string attribute and the declared-view
  type owned by contract-lower. The module-tag predicate alone cannot
  answer layout questions.
* Schema integration needs a ViewCommandDecl, ViewDecl or TypeRef
  decoder over an existing Value loan, with original errors. The
  vendored ms_type_string and ms_view_tag consume different inputs.
  Please designate the common representation for this join.

## Build and evidence

Use oracle/join.py for the module store and syntax lexer helpers.
The typed projection imports frames.lsrk directly. Build reader,
shapes, typed and the other tests in distinct Wasm groups. All eight
static libraries have distinct symbol prefixes. The integration harness
installs seven. The raw permission tests also run separately. Combine
the overlays only after coordinating declaration.rs and package_views.rs
with the CLI adapter. Slot accounting goes through the lead runner.
The aggregate driver can request its original audit schedule.

A successful identity or operation query does not certify declaration
admission. Compare the named outcomes, case traces and rung3_passed in
evidence.json. The reproductions under repro/ isolate unfinished joins
and have no coverage credit.
