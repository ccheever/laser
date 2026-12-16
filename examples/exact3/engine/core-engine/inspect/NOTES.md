## For the lead

In types.lsrk change the work_items field of CeCanonicalCore from u32 to
u64. A plan with 65,536 slots and quadratic_rescan_seed already exceeds
u32. Until then use result[1] of ce_canonical directly. The shared type
file is unchanged.

Use join.list for the archive. Keep one types.lsrk and normalize leading
pairs of spaces to tabs in the scratch join, as combined.py already does.
The digest provider uses two spaces. Keep a single copy of snapshot's
key_quote and the identical exact-num files. The check compares the
number files with snapshot. It compares plan/observe and contract/cli/locations
when those siblings are staged. There is no need to change a shared record
to use the current ABI.

For the integrated adapter, call ce_compiled_new first to select a compiler
and then ce_compiled_mapped for the table transaction. A successful command
transfers its result to the next step. A refused provider releases the
private staging objects on return. ce_detail returns an index into the
parallel Detail slab or -1. After ce_inspect_forget, discard that many
values from the front and truncate turn IDs by the same count. ce_excluded
returns 0 for an empty active frame and 1 for an active subject frame.
Stop on the first verdict 2 through 6 for each declared node.

The scratch adapter uses a dependency named inspect-k to keep generated
unsafe FFI out of the engine. When applying the overlay to a combined
archive, bind that name and the Contract table mirror to the same archive.
Apply the engine changes to the current source, preserving the other
groups' edits. The standalone installer intentionally starts from the pin.

## Remaining ownership transfers

* The shell needs an immutable borrow of the live plan/session pair and
  the same reader epoch for site, generation, child-order and number
  lookups. The shell descriptor and visit counter cannot resolve those
  payloads. Release that borrow before replacement and on every refusal.
* The compiler needs to transfer the accepted plan, source map, component
  caller locations and directory together. The XST reader is wired in.
  It cannot supply a resolved component argument, lifetime of an enclosing
  caller iterator, or an edit transaction in an existing CompileSession.
* The snapshot owner needs to lend its real token and active-region sets
  for that same epoch. The shared views arena supplies the row algorithms.
  The adapter still obtains those sets through the Rust reader.
* Origin needs to supply the open session used for replacement and
  replay, including the previous roots on refusal. No origin group
  directory was present at the last integration merge.
* Keep the typed API payloads alive for detail, plan and location borrows.
  CeCompiled and CeDetail contain handles. No shared handle resolver
  currently retains their strings, old-value vectors or component map.

The engine-level canonical projection is independent of these transfers.
It asks the session provider for its own bytes, work delta and two lists
of diagnostic entries. For a live Rust session that provider is still
Session::canonical_encode. The core-plan/session functions consume private
CpSessionMeta and prepared tables. The shell has no conversion or loan
from its live session to those inputs.
