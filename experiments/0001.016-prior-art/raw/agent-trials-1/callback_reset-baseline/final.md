REPAIR_COMPLETE

Updated `target.py` with a reset generation counter. Active emits stop before invoking another callback after reset, including nested emits and reused keys.

Public tests and additional checks passed for snapshot ordering, replacement order, nested resets, and fresh registrations.