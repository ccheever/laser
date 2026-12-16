# Integration

Use the staging order in oracle/check.py. Copy the base snapshot modules
and support modules to scratch as siblings. Stage the vendored Forma
types as types.lsrk. Hoist imports and join the unmodified name,
conditions, lex and grammar modules before the base digest, digest.lsrk,
map/*.lsrk and queries/*.lsrk. Join the shared dependencies only once
when integrating into the lead library. Private and imported names are
distinct. The native profile is a static library with generated bindings.

CliLocSpan is the four-coordinate equality key used by contract_syntax.
Do not use it as a replacement for the shared five-field CliSpan. The
expression ID does not participate in coordinate equality. CliLocStep,
CliLocSequence, CliLocBinding, CliLocPart and CliLocMember live beside
that key in support/loc_rows.lsrk. The stores borrow those exact records.
The schema module has no executable sites to mutate.

Each owner retains its arenas through a single synchronous call. The
adapter lends disjoint u32 scratch for the page walk. Published XST
offsets borrow the exact validated byte sequence. Rust mirrors returned
paths and DevelopmentLocation objects to keep borrowed references alive.
The test-only remove operation exists for the original seeded corruption
test. The CLI's external entry points and unported methods still require
the other groups. Keep shipping Rust.

## Published interfaces

The join imports the modules listed in support/lead.imports from
unchanged siblings in scratch. Each map retains seven handle words
in the order of CliSourceMap. Sites, graph and source slots are
relative to that map's producer frame. A relocation installs a new
source generation only after the provider and the K table both
succeed. The snapshot and graph stay with the captured generation.

The declaration operation distinguishes no export list from a
present empty one. It sends stage 1 to admitted_source_plan, stage 2
to typescript_exporting and only returns text from stage 4. The host
retains the payloads. cli_loc_graph borrows interned Path IDs under
host Path equality and publishes the filtered graph order.

The XST reader constructs CliDevelopmentEntry rows from sorted
offsets into the immutable envelope. Native calls cannot retain a K
arena between queries. The caller keeps bytes and offsets. K narrows
a query to at most eight entries before loading its typed leaf and
calling cli_development_find with the leaf's final length.

## Cost columns

Each instance now occupies four u32 cells in order. They give the
name start, byte length, parent value and a zero or one presence bit.
Every u32 value is valid in a present parent. Code costs ignore its
value. Node costs follow the parent only for reachable ancestors.
Rows of the result retain the original name window, count and total.
The ABI still requires one u32-sized slice per column. Allocation
failure and oversized batches remain outside the tested comparison.

## For the lead

* map.rs needs a graph producer before GraphBase::tail_with_design
  appends owner manifests. The current Rust call has already done
  that work when cli_graph_manifests sees the consulted list.
  Expose the original ordered consultations and the five graph
  streams before manifest closure, plus the compiled GraphBase
  constructor, design tail, event streams and manifest leases.
* map.rs needs a publication operation carrying the caller's existing
  CompileCx, CaptureSites::Publication omissions flag, target, optional
  warnings and the web target check. compile_publication_in performs
  admission and source reading together. Splitting it at read_source
  would bypass admission. Keep that producer intact. Mode 5 also
  needs an explicit surfaces flag and inline versus frames choice.
  The inline and capture APIs request surfaces even for a path read.
* map.rs needs a path-only relocation producer returning the proposed
  replacements or the original filesystem error. Sources::relocate
  currently owns private paths. We invoke it on a fresh clone, then
  commit through cli_source_relocate and cli_map_relocate. A borrowed
  development entry slice for cli_development_find would avoid
  rebuilding the small leaf on each ABI call.
* selection_sites.rs now uses compile modes 4 and 5, including read
  failures and selection of the first diagnostic. The missing
  producer is compile_path_warned_in with its exact CaptureSites
  and Web profile. Return the checked Plan, mapped Sites, encoded
  program and the traced Forma tuple winners with lowering vocabulary.
  Source handles and ordered extent queries now run in K.
* style_sites.rs needs ordered theme names and the corresponding
  string bytes on the validated Plan lease. CliSourceUnit now supplies
  the design text and K resolves the ends of own and class origins
  and tag spans. Lowering still lends the recursive origin tags.
* omitted_sites.rs needs a typed lowering view for ordered node
  rows, omitted triples and extent keys and values under the sites
  handle. The local adapter lends those columns from Rust. An
  app-design ID is needed on the same source generation even when
  the unit has no home. The local loan passes it separately. The
  K lookup now handles that case, aliases and absent extents.
  The actual omission API returns String errors. Its compile errors
  travel through the enclosing mapped call, never a fabricated
  CompileError for a provenance refusal.
