# Balanced lines

The K search is a resumable request/reply machine. A caller supplies the
measurement function (for example, a shaper), the credit for this poll
and exclusive backing storage. No closure or reference survives the call.

| Exact3 text/balance | K | Owner |
|---|---|---|
| Balance | BalanceJob | One K job owns the greedy copy, two score rows, parents, cursors and remaining chunk. |
| Balance::new | balance_new | K validates opportunities, allocates regions from the supplied slices, copies greedy and seeds the first row. |
| search | balance_search | K constructs the same job for the checkpointed driver. |
| BalanceSearch::poll | balance_step | K charges transitions, requests a pair, accepts its answer once and publishes the result. An unanswered pair can be requested again. |
| Balance::poll | balance_poll | K drives ready measurements from prefix widths or a table. |
| select | balance_select | K constructs and runs the synchronous job to completion. |

The reader owns the result after Ready and releases its storage. A cancelled job
releases the entire exclusive loan, with no child resources. On a trap discard
all unpublished state and treat the charge as unknown. The Rust driver under
oracle is test scaffolding only and contributes no coverage.
