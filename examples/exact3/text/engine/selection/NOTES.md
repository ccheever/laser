## For the lead

The parent oracle/assemble.py integrated() joins shared/flow.lsrk only.
Please include shared/bands.lsrk and shared/balance_poll.lsrk as well
using fragment(), as groups.joined does. Until then the portable driver
uses group-local transitions over one borrowed interval or pair. No
shared record change requested.

The native build now separately joins shared/bands.lsrk and
shared/balance_poll.lsrk with store.lsrk in TeSelectionOwner. It uses
the published band and choice methods. The portable pending-pair
operation still needs balance_poll in the runtime join to share it.

The inventory assertion in oracle/groups.py expects split-on-newline
lengths. At the current integration revision all three bidi rows use
physical lengths. The first failure was src/bidi.rs with 1015 expected
and 1014 recorded. Please reconcile the count convention across groups.
