REPAIR_COMPLETE

Updated `target.py` to track the active token, reject stale or repeated completion/retirement, and release only a matching completed operation. Tokens remain increasing and never reused.

Public tests and 100 lifecycle checks passed, including occupied slots, empty payloads, stale tokens, and duplicate calls.