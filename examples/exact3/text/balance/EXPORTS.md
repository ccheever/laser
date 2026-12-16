# Balanced text for K callers

| Requested by | Rust operation | Public K operation | File to vendor |
|---|---|---|---|
| `layout/corpus` | `exact_text_balance::search` | `balance_search` returns a `BalanceJob` for `balance_step` | [shared/balance.lsrk](shared/balance.lsrk) |

Copy that file unchanged beside the importing module. It has no other
imports. The public names, signatures, status values and field order and
types of `BalanceJob` are stable. [oracle/client.lsrk](oracle/client.lsrk)
is a tested example. The checkpointed path imports these three names.

```k
from "balance.lsrk" import BalanceJob, balance_search, balance_step
```

## Selecting breaks

The caller decides when to enable balance. For the policy in
`layout/corpus`, pass `limit: 6`. Give `balance_search` the opportunity
count including position zero, increasing greedy end indices ending at
`count - 1`, and the offered `raw` width in signed 1/64 px units.
Opportunity zero starts the paragraph. Candidate i has index i + 1.
The search keeps the greedy line count and minimizes the sum of squared
slack. It falls back to greedy ends if the limit is exceeded or no finite
partition wins.

For m greedy lines and n opportunities lend m writable u32 `ends`.
An active search needs 2 × (n − m) f64 `costs` and up to
m + m × (n − m) u32 `words`. The first m words hold the greedy copy.
The remaining words can grow on demand. Skipped jobs need only the
copy and output. Keep all three buffers exclusive and preserve the job
and initialized regions between calls. Discard them on cancellation.

On successful construction call `balance_step` with the returned job,
the current `remaining` and `spent` budget, `answered: false` and
`used: 0.0`. Use the returned budget for the next operation.

| Job status | Caller action |
|---|---|
| 0 | Read the first m entries of `ends`. Only this status publishes. |
| 1 | Start or resume with available credit. A step that runs out of credit yields here. |
| 2 | Measure `job.start` to `job.end` in pixels. Pass `answered: true` and the f64 width in `used`, including any changes to the budget. If pending, keep the job. An unanswered step requests the same pair again. |
| 3 | Reject malformed input. |
| 4 | Grow short buffers, preserve their contents and retry the step. |
| 5 | Supply sufficient initial storage and repeat construction. |
| 6 | The active search exceeds the u32 slice limit. |

The caller measures actual painted width, including indent, tabs and
discretionary paint, and supplies positive infinity for a forced break
crossing. To use precomputed widths, `balance_poll` services requests from
a row-major n × n table indexed by start and end (`table: true`) or by
subtracting additive prefix widths (`table: false`). `balance_select`
runs this variant synchronously and returns a status. Restart it after
resizing storage. For skipped jobs with n above u32, `balance_wide`
validates and copies u64 endpoints directly.
