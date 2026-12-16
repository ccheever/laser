# History join

Use sources.order, types.lsrk and oracle/render.py as in PLAN.md.
Resident lends journal, held work and checkpoint callbacks. Sources
lends the engine provenance view. Archive supplies the lookup tag and
a borrowed Requested or expiry report. History owns no second store.

## For the lead

No change to the frozen records requested.

Please add `history` to the zero-argument renderers in
`oracle/suite.py::cases`. The standalone `./check.sh joined` builds the
group list from the published session joined.json and appends history
once. Only the two extra joined probes in oracle/links.lsrk require
sibling bodies. Keep them separate from the isolated renderer. The
archive probe uses the full archive control buffer.

For the live route the resident needs to lend its journal, between-turn
payload references, checkpoint lookup, held capabilities and publication
callback, scene snapshot and current provenance and archive views.
The history side returns row selections and action tags. Use the
library's existing types for the projections. The isolated adapter
still carries typed strings and engine-specific payloads. No shared
layout change is needed.

### Requested projections by owner

* Resident and session-api need a shared record loan for the nested
  Recorded, Input, Issued, Written, Handler, Settled and Why payloads.
  Give each a handle in one generation, with ordered child ranges,
  string byte segments and a checkpoint lookup. Expose both held maps
  in ticket order. ses_history_restore writes omitted keys and first
  release positions directly from those loans.
* For Between, lend the operation, arrival, edit bytes and source place
  at the same rank until the checkpoint reader returns. The rank
  selects the row. Source 1 selects Declaration and 2 selects Argument.
  The actual Op and SourceEdit are still pattern-matched by state.rs.
* For delivery, the engine must let the resident retain a Reply by
  handle on the deliver_recorded callback. In the current synchronous
  adapter, slot 1 is a single held capability and the reply slot is
  independent. Begin once, accept at most one callback and finish once.
  Only the resident retires work or calls absorb.
* For layout, lend a resolved-table reference to one generation of
  exact-scene Producer. Its snapshot must support ordered window_frame,
  navigation_covered and text_baseline reads. K requests the baseline
  only on an uncovered baseline measurement. The call does not suspend.

No requested projection was named for history in LEAD-NOTES.md at
03cc742837. The existing SesBetween, SesDelivery and SesResult layouts
are imported directly. The extra history rows are private to the
group's reader and its caller.
