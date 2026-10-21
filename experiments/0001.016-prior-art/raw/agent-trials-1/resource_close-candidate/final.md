REPAIR_COMPLETE

Updated `target.py` to validate bytes payloads, preserve pending backing after close, fence deliveries, and reject stale or repeated completion/retirement calls.

Public tests and additional lifecycle checks passed, including empty payloads, invalid submissions, token reuse, and close before or after completion.