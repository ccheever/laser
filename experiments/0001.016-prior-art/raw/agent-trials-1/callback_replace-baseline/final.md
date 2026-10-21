REPAIR_COMPLETE

Updated `target.py` so adding an existing key replaces its callback in place, preserving insertion order.

Public tests passed, plus checks for ordering, harmless absent removal, removal and re-addition, and empty emission. No imports were added.