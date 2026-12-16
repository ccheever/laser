## For the lead

The group at 9103dc16d5 imports shared/covered_slots.lsrk along
with the existing shown, epochs, commands, visit_store and services
providers. Keep the published layouts. The lead now binds both
CePublishQueue and CePublishView using oracle/run.py source_code().
The standalone projection check binds CeProjectionSizes and
CeProjectionEpoch too. The routes provider now supplies VisitRows
directly. No second copy for tests is needed.

### PublicationState.covered_headers

CePublishView holds CeCoveredSlots and one arena of packed keys.
The standalone adapter installs HeaderStore in state.rs. Keep its
session across walk_native, scroll and reset. In the combined engine
CE_ABI selects the intermediate text consumed by compose.stores.
That transform replaces the entire old set expression with the
lead's shared prefix, also used by the aggregate input adapter.
Preserve ce_publish_headers for that index-based consumer.

To use the same persistent owner in the aggregate, omit the
compose.stores header splice and give ce_input_coverage a temporary
loan from the same owner. The shared functions accept an edited
Slice[u64]. An Arena[u64] has no as_mut_slice on this compiler.
An overload taking an edited Arena[u64] and live count, or a scoped
arena loan to those same functions, would let publication and
input avoid the full scratch copy for each lookup or removal.
The shared operations already cover the required semantics.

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
* The visible interval remains in CeCoverStore. Its invalidation
  does not clear the independent CeCoveredSlots prefix.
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
