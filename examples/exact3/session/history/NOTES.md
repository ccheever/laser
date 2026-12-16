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
