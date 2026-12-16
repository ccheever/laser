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

## For the lead

Keep shared kinds 67–71. The remaining integration requests are as follows.

* Publish a generation-pinned mapping from CliSourceMap.sites to the
  lowering rows and span extent index. The index key in lexical order is
  (line, col, end_col, source_id) and the value is the final CliSpan.
  A miss selects the original span. We propose a CliSites record with
  handles to the nodes, instances, declarations, uses, extents, origins,
  omitted records and selection records. Keep it with the producer.
* Supply the compile and graph entry points from the driver, including
  mapped capture with an observed source, graph relocation and original
  file diagnostics. Preserve the manifest and snapshot leases together.
* Lend the checked Plan's theme names in theme order with the exact bytes
  they describe. The vendored typed helper belongs to the Plan join.
  Conditional selections also need the traced Forma tuple winners and
  the lowering vocabulary. The parser alone supplies the non-folded
  token and dial windows now consumed directly in K.

The files in repro are dependency and compiler probes. They are excluded
from the positive build. To check them, stage them with ../shared.lsrk
and ../vendor/plan/generated/typed.lsrk in a fresh scratch directory,
then run the pinned compiler's check subcommand on each file. The
driver module is absent at this revision. Those probes document the
symbols that the eventual CLI driver join should publish.
