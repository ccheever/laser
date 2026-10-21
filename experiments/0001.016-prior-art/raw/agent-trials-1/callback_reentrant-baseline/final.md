REPAIR_COMPLETE

Updated target.py to queue reentrant emissions and drain callbacks in FIFO order. Callback exceptions discard pending work, propagate unchanged, and reset the queue for reuse.

Passed public tests and additional checks for FIFO ordering, exception recovery, and 10,001 emissions without recursive callback execution.