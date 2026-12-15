# Engine core integration notes

## All groups

The [manifest](GROUPS.tsv) gives each directory and the complete
dependency order. Join the shared file exactly once. Keep production
sources and tests separate as described in [PLAN.md](PLAN.md).
The lead owns `storage/`. Requests belong in your own `NOTES.md`
under `## For the lead`. Decisions and any failures appear here.

## storage

The production join now includes the persistent directory, ordered
map, handle pool, descriptor codec, keyed index and byte tables. See
[storage/NOTES.md](storage/NOTES.md) for initialization, cursor loans,
reference management and remaining limits. The directory uses one-based
node ids with zero denoting absence. A pool uses a zero-based slot and
`CORE_NO_SLOT` for refusal. These ids belong to separate owners.
