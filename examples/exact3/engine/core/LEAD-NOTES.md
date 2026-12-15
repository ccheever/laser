# Engine core integration notes

## All groups

The [manifest](GROUPS.tsv) gives each directory and the complete
dependency order. Join the shared file exactly once. Keep production
sources and tests separate as described in [PLAN.md](PLAN.md).
The lead owns `storage/`. Requests belong in your own `NOTES.md`
under `## For the lead`. Decisions and any failures appear here.

The 378c10b8 import probe still accepts 29 of 80 record declarations.
Keep the existing join and use the schema projection for native consumers
that take only the supported flat fields. The new compiler rejects
undeclared helper calls. Test each group together with its actual
prerequisites. Small arena budgets now agree across all three builds.

## storage

The production join now includes the persistent directory, ordered
map, handle pool, descriptor codec, keyed index and byte tables. See
[storage/NOTES.md](storage/NOTES.md) for initialization, cursor loans,
reference management and remaining limits. The directory uses one-based
node ids with zero denoting absence. A pool uses a zero-based slot and
`CORE_NO_SLOT` for refusal. These ids belong to separate owners.
