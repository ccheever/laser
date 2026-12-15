# Storage

The session allocates a unique, nonzero pool id and one `Arena[CorePoolCell]`
per `CorePool`. A handle carries the pool id and a reused slot index.
Clone with `core_handle_retain`. Consume once with `core_handle_take_sole`
and dispose of any returned value outside the edit loan. Callers must
never keep a consumed handle. A word payload can index a typed owner.
The owner still has to dispatch destruction for those payloads.

`./check.sh` harvests the public APIs through an unmodified exact-core
build and the private APIs directly from their Rust module paths. Only
the pool and its Pages dependency are exercised from the private slot
module. Journal signatures are unreachable. See `evidence.json` for the
test inputs and mutations. Logical resets retain arena capacity until
the owner is destroyed.

## For the lead

No changes requested.
