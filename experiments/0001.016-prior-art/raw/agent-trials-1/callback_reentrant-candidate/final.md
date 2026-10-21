REPAIR_COMPLETE

Updated target.py to queue reentrant emissions and drain callbacks in FIFO order. Exceptions discard pending work, propagate unchanged, and reset the queue for reuse.

Public tests passed, plus checks for nested FIFO ordering, exception recovery, and a 5,001-callback reentrant chain.