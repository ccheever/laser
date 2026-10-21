REPAIR_COMPLETE

Updated `target.py` so replacing a callback preserves its key’s insertion position and emits only the current callback.

Public tests passed. Additional checks passed for ordering, removal, absent removal, reinsertion, and empty registries.