REPAIR_COMPLETE

Updated `target.py` to track the active token, reject stale or duplicate completion/retirement, and release the slot only after matching completion. Tokens remain increasing and never reused.

Public tests and additional lifecycle checks passed, including occupied slots, empty payloads, and stale tokens.