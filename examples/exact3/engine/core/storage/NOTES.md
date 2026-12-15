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

## Persistent directory

Use one `CoreDirectoryStore(free: 0, available: 0)`, one empty
`Arena[CoreDirNode]` and an empty `Arena[u32]` for links per forest.
Initialize roots with `core_directory_default()`. Clone before retaining
a snapshot. Keys and payloads are u64. A get returns `CoreColumnRead`.
Put and remove report allocation success. Replacement through
`core_directory_get_mut` also returns false for an absent key.
A cursor borrows a 241-word u32 stack. The id returned by
`core_directory_next` is one-based, with zero at end. Consume a root
with `core_directory_drop_start`, then call `core_directory_drop_next`
until top is zero. Release the returned value before yielding on
`walk.checkpoint`, including a final checkpoint with an empty stack.
