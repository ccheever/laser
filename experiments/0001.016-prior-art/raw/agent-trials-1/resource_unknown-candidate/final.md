REPAIR_COMPLETE

Updated `target.py` so disconnects preserve uncertainty, results are accepted only once, and retries require `not_applied` and mark the original request `retried`.

Public tests and additional checks covering all state transitions, invalid IDs, and attempt bookkeeping passed.