# Stable file-host K interfaces

Import named declarations from their defining modules. Stage the listed
siblings with the unchanged `types.lsrk` at the crate root. See
`oracle/links.py` for the copy rule. An arena is borrowed only inside one
K invocation. For an owner kept across host requests, retain its returned
record and the initialized bytes it indexes. A false result preserves the
owner unless specified otherwise. Never reconstruct state from file names.

## Directory sessions

* `shared/name_session.lsrk` exports `NameSession`, `names_open`,
  `names_find`, `names_insert` and `names_publish`. A session binds a
  directory token to one `FhNames` control and one `NameJournal`. The
  lookup miss is the current arena length. Insert rejects duplicate tokens.
  Publish checks both the token and a previously latched stop.
* `shared/name_journal.lsrk` exports `NameJournal`, `NameRow`,
  `name_journal`, `name_row`, `name_held`, `name_removed` and
  `name_barrier`. Keep rows in removal order. Row bounds select the raw
  Unix path from the session's byte loan. Four outstanding names are
  allowed normally, five under the fifth-unlink seed. The journal counts
  other syncs separately from syncs made by retirement.
* `shared/name_ops.lsrk` exports `NameJob`, `name_next`, `name_event`.
  A new job starts at op zero. Use the kind and effect tags documented
  there. Assign the returned op to the frame before resuming. Supply
  one successful completion per call. On I/O refusal discard only the
  frame. On op 1 grow the loan to `required` and preserve its prefix.
  An external directory sync is reported only after it succeeds.

Import nested records directly, including `FhNames` from `types.lsrk`.
The executable bridge in `handles/directory.lsrk` sets the next operation
and compares paths by Unix components. Its Rust driver keeps the returned
ABI data opaque between calls. The remaining native directory code has
not yet adopted the entire session table.
