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

## Reproduce

From the assigned lane, in Bash, run the following.

```bash
source /Users/ccheever/k-port/lanes/text-small/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/text/balance"
bash check.sh
bash check.sh bench
```

The script joins layout then search, generates vectors in scratch from
the pinned tests, and updates [evidence.json](evidence.json). The stock
and integration workspaces are separate. The latter substitutes the
[adapter](oracle/adapter/lib.rs) and appends the original test module.
The adapter has 116 lines. Rust oracle code has 446 lines including
recording, allocation measurement and the native comparator. The replay
driver and scripts are also scaffolding.

Only pass jobs returned by the constructor or the previous step, with
the same exclusive buffers and enough room for their initialized prefixes.
For n opportunities and m lines, active storage needs 2(n−m) f64 scores,
m + m(n−m) u32 words and m u32 results. Parent capacity can grow on
demand. Zero columns or a skipped search need just the copy and output.
All slices must fit u32. Status 0 publishes m ends, 1 needs more budget,
2 requests (start,end), 3 rejects input, 4 needs capacity. Retry the
constructor on initial shortage. For a later shortage preserve prefixes
and retry the step. Supply updated remaining and spent after callback
charges. Table measurements use row-major square storage.
