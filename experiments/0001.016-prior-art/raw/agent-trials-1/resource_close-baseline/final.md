REPAIR_COMPLETE

Updated `target.py` to validate bytes payloads, issue fresh tokens, retain backing after close, suppress closed deliveries, and allow retirement only after completion.

Public tests and additional lifecycle checks passed, covering empty payloads, invalid submissions, stale tokens, duplicate operations, and closure timing.