REPAIR_COMPLETE

Updated `target.py` with a generation counter so reset stops all active dispatches before their next callback, even when keys are re-added.

Public tests passed, plus checks for nested dispatches, repeated resets, fresh emissions, snapshot ordering, and replacement order. No imports added.