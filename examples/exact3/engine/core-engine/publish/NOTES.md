## For the lead

At aa4e82d684 the group uses the published descriptors and operations
from shared/shown, epochs, commands, visit_store and services plus
types.lsrk. Keep the published layouts. In the standalone build
oracle/run.py reads those providers in place. The combined graph
resolves the imports in publisher.lsrk and publish.lsrk. The two
native owners require separate host bindings. Select CePublishQueue
for the scalar archive and CePublishView for the second archive with
duplicate scalar exports suppressed. Include the view binding as
publish_k::view. The stock control and overlays are scratch-only.
The lead's landed.py currently applies only publisher and publish.
Its behind archive strips imports from the local join prefix. That
prefix no longer supplies CeShown, CeSpan or the shared children
operations. Use the source from oracle/run.py source_code() with
scalar exports suppressed to build both owner archives. Retain the
aggregate ABI for scalar exports. Bind the queue under behind and
the view under view in ce_bindings. For joint projection, install
the publication calls first, then use oracle/joint.py for the two
encoder results and route prefix. Compose the other transforms in oracle/adapter/install.py and
loans.py with the owners of state, lib, submit, covered, input,
host_commands, terminal_companion, dialogs and routing. The joint
projection bridge also binds CeProjectionSizes and CeProjectionEpoch
as separate sessions. The 254-input engine assembly passes laser
check after the snapshot owner rename.

### publisher.rs (703 lines)

One queue session owns one snapshot slot and one-based part handles.
ce_shown_take runs before the first apply. The K word arena keeps the
detached parts until release even on application failure. Child ranges
use ce_children_append and ce_children_at. CeProjectionLoan has no
operation for typed Snapshot::item, Snapshot::entry, Snapshot::apply
or equality and iteration over every Side. Supply those at the live
generation including Entry removals. The scene packet rejects table
6 with status 26. The host still materializes exact_scene::Revision
and converts typed rows. No shared descriptor can replace that payload.

### publish.rs (620 lines)

* CeProjectionLoan now selects a candidate before encoding. Finish
  with the encoder result including Ok(None). An accepted candidate
  survives presentation refusal. CeBuilt and CeStaged have handles,
  but need operations to borrow and install actual PublishedRows,
  StagedNumbers, NodeNumbers, native tables and PendingChange under
  one token. Expose the live Session reader and retirement of an
  invalidated base on data or design replacement. The offer arena
  grows by one descriptor per candidate. An ordinary in-place edit
  needs a bounded lifetime and a way to reuse storage without aliasing
  an old token. The bridge still transfers typed numbers and projection.
* ce_routes_index and ce_visit_read now produce ordered Entry data,
  pushed grants and URL spans. In the joint build the projection
  provider borrows the occupied visit prefix, lengths and URL bytes.
  The inspector updates those same rows. The default engine still
  builds a typed pushed set. Both builds convert to Rows<Entry> at
  the scene boundary. Supply a typed scene installation loan keyed
  by visit to remove this conversion.
* Covered retains its order interval and sorted change signature in
  CeCoverStore. The separate covered_headers set needs a shared ordered
  SlotId store with remove and contains for input_scroll, reset for
  lib.rs and atomic replacement for publish.rs. It still crosses the
  typed boundary as a Rust BTreeSet.
* CeReceiver refusal history is in a K arena and input, submit and lib
  query it there. Keep that slot until the receiver is replaced.
  ce_request_pairs selects the built-in lookup or registration 2.
  The latter is the application function supplied by the caller.
  Supply a callable slot that accepts the typed revision and numbering
  loans and returns replacements. A tag alone cannot execute it.
* Commands and dialog flights use separate instances. K stores pending
  and resolved command descriptors, counts, receipt identities and
  drain spans. The host owns the actual typed commands including
  String, ShareRequest and DialogCommand. Supply typed payload
  insertion, lookup and release for CeHostCommand and DialogCommand.
  Use distinct backing arenas for pending and resolved descriptors.
  Before binding a newer nonempty batch, K uses ce_commands_take
  on the previous receipt to discard its undelivered prefix. An
  empty batch leaves the previous receipt live. The bridge releases
  the number of payloads indicated by the returned grant.
* The unmodified contract target still depends on the core-link fixture
  initializing Links.clipboard. No test fixture is changed here.
