## For the lead

No shared declaration changes. The term group lists its production
order in sources.txt. It now starts with two vendored base files,
vendor/base/libm/integral.lsrk and vendor/base/libm/remainder.lsrk.
Both equal base snapshot 007 byte for byte, and check.sh verifies this
on every run. Use the shared declarations once, plus the four Plan
modules listed for term in oracle/groups.py (types, reader, code/layout
and code/decode). The standalone order is in term/oracle/join.py.

The duplicate coverage rows reported earlier are gone. After merging
origin/port/exact3, the lead's coverage.csv lists no termination path,
so term/coverage.csv holds the only row for each of the nine files (R6).

Use the projection and frame protocol in README.md. Only an admitted
plan may supply bytecode. Use seed zero. Scratch offsets are local to
one successful synchronous analysis. A capacity refusal (status 2)
leaves the frame unusable: retry with more scratch from the start, or,
for warnings, from a copy of the published analysis. The group's
independent results are in evidence.json, copied from
CARGO_TARGET_DIR/lower_term after review.

### Check::warnings emit (shared/term_emit.lsrk)

Adopted. term/oracle/join.py joins shared/messages.lsrk and
shared/term_emit.lsrk into the flat build after types.lsrk, dropping
their `from` lines (every imported name is already in the join) and
making their `pub fn cl_` helpers private so they add no ABI or Wasm
entries. Nothing is copied or redeclared. term/emit.lsrk adds one entry,
cl_termination_emit, that calls cl_emit_warnings into fresh arenas and
flattens the findings, cl_messages_write words and bytes for the host.
The adapter's `deliver` no longer walks the list: it passes the root
and the 18 tables' spans as six-word rows and converts K's answer into
`Site` and `LowerError`.

What the published form leaves to the host, for you to decide on:

* The sixth row word, the expression, is always 0 from this adapter.
  `contract_syntax::Span` keeps its expression ID private and exposes no
  accessor, so the adapter cannot fill it. It still returns the original
  `Span` by handle, so the compiler loses nothing; a K consumer reading
  `ClDiagnostic.expression` would. A public accessor on Span (syntax
  owner) or an expression column in the mapped Sites would fix it.
* cl_emit_warnings has no host-callable form: its outputs are arenas.
  Each consumer needs its own flattening entry such as
  cl_termination_emit. A published writer for ClTermFinding rows (tag,
  site, handler, origin), beside cl_messages_write, would remove it.
* `LowerError.id` is `&'static str`, so the adapter matches the ID
  bytes K returns against the two IDs from cl_termination_warning_id.
