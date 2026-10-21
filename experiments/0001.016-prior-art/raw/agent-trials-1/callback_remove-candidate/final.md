REPAIR_COMPLETE

Updated target.py so each add creates a distinct registration. emit snapshots registrations in insertion order and invokes only those whose exact identity remains live.

Public tests passed, plus checks for removal, re-addition, replacement with the same callback, deferred additions, ordering, and nested dispatch.