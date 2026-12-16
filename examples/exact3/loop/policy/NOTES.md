## For the lead

Remove the six policy placeholders from the top-level coverage.csv at
integration. They are the untouched entries at lines 15–20. Keep
the six policy/coverage.csv rows. The combined check at 31a620780c
first reports ('inventory', 'rows in both ledgers'). No shared type
changes requested.

The order file includes unchanged piece-table fragments. The current
piece_table/parse.lsrk uses the shared 16-word reader. The base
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

The vendored piece-table types.lsrk is named piece_records.lsrk here.
Otherwise joined.group_source sees a local file called types.lsrk and
drops the import from the shared types module.

The current driver now resolves BaseJsonStep to the common base.
The earlier duplicate base_Decimal no longer occurs.

The only local compatibility symbol outside the group prefix is
private bw_calendar. Unchanged piece_table/rows.lsrk expects this
private TOML routine. bridge.lsrk calls the shared scalar renderer
through its public base_toml_render interface. Do not join the
renderer into policy.

For a lazy inventory pass (name span, optional target span, 0, 0)
per file to lo_policy_transition with plan set. Pass selected to
lo_policy_batch and prefetch the original handles it publishes.
Lend those indices and seven zero words to lo_policy_read. Action 0
requests the first target. Action 1 returns final bytes, 2 a packed
error message, 3 another byte window. The next offset is state[1].
Follow the returned handle until 0xffffffff. K commits observations
and ends the walk at the first unreadable or missing source. Call
lo_policy_transition with plan clear to publish the final result.

lo_policy_ceilings publishes ordered span and numeric limit pairs
into the caller's u64 loan. Keep b until the names are consumed.
The old framed pt_run entry remains available for compatibility.

The isolated graph with schedule, process, inventory, policy, storage
and units built unmodified on 3214567e. Both release targets gave
6596 Lean approvals and 6240 residual checks. The record probe passed
all three test arms and Node. The unmodified top-level script stops
on the ledger before reaching this build.

Use lo_policy_freeze after parse to obtain the exact retained word and
byte counts. lo_policy_view returns three fields or a full missing-row
diagnostic. Keep the two pools immutable. lo_policy_join rebases merged
into the combined pool. lo_policy_resume uses 11 zeroed words. Pass the
two input status/span pairs with action 0. Forward callback operations
2 through 4 with the matching action and returned status and span. On
capacity refusal grow scratch and use 5. The reply is already committed.
The K projection is unchanged. No new shared declaration is needed.

For large owner lookups, lo_policy_page takes the frozen table and
pool, a prefix as long as the pool or the path, the current page and
first/last flags. Supply three field words and a page plus 128 bytes
of space. Status zero publishes a hit. For a miss concatenate the
returned low-word byte counts in order. Never split the diagnostic
into strings before concatenation. See README.md for the prefix bound.

On read failure action 2 can carry a nonzero host error ID instead
of a packed span. In that case consult lo_policy_borrowed_error after
the read loop and before the count phase. If it returns the ID, return
the retained error immediately. A zero result follows the normal
count path. Callers using the old packed-span convention still take
the count path directly. There are no new shared types.
