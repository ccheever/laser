## For the lead

No change requested to types.lsrk. Use the sources in order as checks.lsrk.
The adapter will keep the original policy, trace and replay callers where
the corresponding K interface is unavailable. No dependent is listed at the pin.

Import text.lsrk and digest.lsrk from base snapshot 007. The lead's joined
base module and shared/tree_digest dependency already stage both.
lo_checks_step implements operation 5 for a serialized pack. Give it 18
state words and 64 bytes for the lower-case digest. State 16 holds the
temporary handle generation and 17 the pending finish status. Reply to
mkdir (18), open temporary (2), write (4), persist (8) and close (5).
A failed persist returns the handle for close. Cancellation waits for the
outstanding reply. A successful rename publishes even on late cancellation.

The combined check after merging 31a620780c stops at the inventory assertion
before building a graph. Remove the ten checks paths from the lead ledger
on adoption and reconcile inventory's duplicate rows too. The inventory
assertion and the dependent restriction are independent.
