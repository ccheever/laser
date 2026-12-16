## For the lead

No shared type changes requested. The manifest follows walk. See README.md
for the scope calls and ownership.

The production manifest includes the motion subset in slots.lsrk.
Keep its original dependency names in this join. Do not separately
join vendor/motion. Clock, rescope and screen generation append only
text ranges. Mark the new kind entries 0 when publishing. For the
parser request and callback layouts see README.md. The group adapter
uses the existing Rust parser to answer screen parse requests.

## Audit follow-up

Loader lookups now use a K index over the original four-word rows.
The optional cs_scope_page export accepts a full-width unit and a
borrowed page of owner IDs. The adapter passes the newest page first.
No shared record layout changed.

The occurrence-tree interface still uses u32 offsets into one set of
loans. A future segmented interface for larger documents would need
a page and a local offset for each cross-page reference, including
text endpoints, and a way to publish edits across those pages together.
The current loader paging only covers the owner lists and projection
of candidate rows. The large-tree case remains in BLOCKERS.md.
