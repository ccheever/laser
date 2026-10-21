REPAIR_COMPLETE

Updated target.py to assign a fresh identity on every add and verify snapshot identities before invoking callbacks. Removed or replaced registrations are skipped; additions wait for the next emit.

Public tests and local checks for removal, re-addition, replacement, insertion order, and nested dispatch passed.