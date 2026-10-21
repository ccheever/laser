[observed] This unverified script is the item 17 oracle. Request 3 must trap
after a shared-state write and emit a `domain` record with restart required.
Request 4 must refuse reentry with `E_DOMAIN_INVALIDATED` in the same generation;
it must not execute the mutator again. Inspection returns only safely copied
facts. Reset fences the damaged generation; request 7 may evaluate to 3 in a
fresh generation. Concrete response records depend on lane 3's missing API.
