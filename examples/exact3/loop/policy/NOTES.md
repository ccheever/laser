## For the lead

Remove the six policy placeholders from the top-level coverage.csv at
integration. The group ledger owns them. No shared type changes requested.

The order file includes unchanged piece-table fragments. The local
parse16.lsrk replaces parse.lsrk for the shared 16-word reader. The base
imports follow PLAN.md. Do not separately join the lead's piece fragments.

The immutable projection from lo_policy_parse is two counts, three
parallel columns (path, owner, prose) and file/array/key triples. The
path and name spans reference the raw decoder buffer. Pass the path
column and raw buffer to lo_policy_row. The ABI uses start in the
upper half of a u64 and length in the lower half as in schedule. K
compares paths case-sensitively at a slash boundary. Failure to match
returns 0xffffffff. Keep raw and table together for the invocation.

lo_policy_authorize consumes main and optional merged projections using
one common UTF-8 pool. Empty merged words mean unavailable. Lend five
status/span pairs for before, after, submitted, main package and merged
package. Status 0 carries a value, 1 an error (absent package), 2 an
unresolved callback. A result with high word 2 asks for submitted text,
3 or 4 asks for the indicated package by name in dst. Supply that answer
and retain previous answers across pure retries. Success returns a count
of error/label-length/owner-length triples over adjacent dst strings.
No authority is granted by a partial result. The host executes each
callback once. No effects occur inside the policy entries.
