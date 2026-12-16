## For the lead

The published CoreEngine, TurnLog.turns and DevStyleSnapshot records
now participate in src/development/mod.rs. That row remains partial.
The following interfaces would remove the remaining scratch loans.

* Resolve CeEngine.session and CeEngine.plan together to a live
  exact_core_plan::Session and its exact_core::scene_delta::ReaderProjection.
  Supply number and site resolution, ordered children, slots, resource
  tails, and a projected table with its input stamp at one generation.
  Provide exact_plan::Value encoding from those slots and an edit lease
  for replacing the plan while retaining roots on refusal. The shell
  currently publishes handles without these payload operations.
* Resolve CeEngine.log to a borrowed CeTurnStore and its actual handle
  arena. For a ce_turn_lookup result, lend the exact_engine_api::Turn
  write slots in commit order, including duplicates. Keep them alive
  through ce_inspect_patch. Today ce_inspect_turn uses ce_turn_suffix
  on the retained count and forgotten watermark. A one-based handle
  selects a row in the host's dense loan. The journal owner must still
  provide the payload and own append, compaction and release.
* Lend the published CeSnapshotOwner for the same reader epoch, the
  core-to-view pairs, raw ViewId values, active region triples and
  property names and authored UTF-8 text for CeViewToken.style and
  CeViewToken.text. Release after conversion. The shared store currently
  exposes integer handles. In the isolated adapter the Rust snapshot
  lends these rows and K publishes a read-local descriptor. A production
  join can use the owner's existing descriptor directly.
* Keep the owner-bound reference support requested below for detail,
  plan, locations and caller iteration. The compiler session and its
  single-use diagnostic callback also require a live provider.

The frozen CeCanonicalCore work_items field is u32. Use the u64 in
ce_canonical result[1] directly, including for large quadratic seeds.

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
private staging objects on return.

* Keep CeInspectLedger, the turn and CeInspectEntry loans and per-grant
  CeSpan and byte storage across calls. ce_inspect_assign returns a rank.
  Resolve rows[rank].slot as a one-based grant. ce_inspect_patch rewrites
  that grant in place. ce_inspect_drop returns the count in released.
  Drop the listed grants only. K already compacted the live prefix.
* The generated CeInspectFiles owns the cursors of the path pool. A short
  loan requests growth and replay. Preserve the old prefix on growth.
* For ce_inspect_step lend roots once, then use the returned walk.key for
  the next reader loan. Only phase two ends the walk. Mode one carries
  ancestry, mode two filters sites. Keep generation and slot together.
* For ce_inspect_exclusion use the shared CeActiveRegion ordering. The
  session lends bytecode and both candidate expression ranges per derive.
  Use the existing ce_instruction provider once. A one result requests
  more scratch space. Convert the final sorted range through order.
* Reuse the lead's shell at the same publication and retirement points.
  oracle/adapter/shell.py installs those hooks only for the isolated
  scratch engine. Do not add a second shell in the integrated adapter.
  At aa4e82d684 the full 255-input join passed laser check.

The scratch adapter uses a dependency named inspect-k to keep generated
unsafe FFI out of the engine. When applying the overlay to a combined
archive, bind that name and the Contract table mirror to the same archive.
Apply the engine changes to the current source, preserving the other
groups' edits. The standalone installer intentionally starts from the pin.

## Provider details

* The compiler needs to transfer the accepted plan, source map, component
  caller locations and directory together. The XST reader is wired in.
  It cannot supply a resolved component argument, lifetime of an enclosing
  caller iterator, or an edit transaction in an existing CompileSession.
* Origin needs to supply the open session used for replacement and
  replay, including the previous roots on refusal. The landed origin
  accessors read CeEngine descriptors. They do not supply a borrowed
  Plan or the live replacement session.
* Keep the typed API payloads alive for detail, plan and location borrows.
  CeCompiled and CeDetail contain handles. No shared handle resolver
  currently turns grants into Rust references with the owner's lifetime.
  K now holds the detail bytes. The immutable public Rust Detail still
  has to exist for the full borrow. See repro/borrow.lsrk.

The engine-level canonical projection is independent of these transfers.
It asks the session provider for its own bytes, work delta and two lists
of diagnostic entries. For a live Rust session that provider is still
Session::canonical_encode. The core-plan/session functions consume private
CpSessionMeta and prepared tables. The shell has no conversion or loan
from its live session to those inputs.
