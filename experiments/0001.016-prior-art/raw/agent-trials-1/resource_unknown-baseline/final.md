REPAIR_COMPLETE

Updated target.py so disconnects mark pending requests unknown, results are accepted only once, and retries require not_applied and mark the original request retried.

Public tests and additional checks covering all state transitions, missing IDs, and fresh submissions passed.