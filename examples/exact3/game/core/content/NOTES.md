## For the lead

No change to the shared declarations. Include the six production sources
in `join` order, after delivery, schema and world. The only required
in-crate providers are the base data hash, FNV and UTF-8 helpers, schema's
`gc_schema_compare`, `GcContentEdit`, `gc_world_new` and the world resource
pool. Delivery is included for schema in the standalone content build.

## Lending the stores

The caller lends a live prefix of the six-word directory, its byte store
and extra capacity for a write. Word fields in order are row hash, key hash,
byte start, spelling length, canonical length and stable typed slot. For a
source the row hash is the digest and the key and spelling are empty.
Publish returned counts on success. Never retain byte slices over a write.

A supplied-plan record is six words per initializer in registration order.
The session handle table is five words per row in active / pending order.
Give `gc_content_initialise` a detached candidate and supply all starts
as (id,digest) pairs, followed separately by restored (tick,id,digest)
triples. On success a world may consume the candidate.
`gc_content_publish` installs one u32 into a versioned resource slot.
`gc_content_admit` returns the number of pending rows consumed. The caller
subtracts this from the live pending count. A nonzero code on a resolve
does not publish the value. Preserve the reported work on failed live edits.

For presentation, give `gc_sim_lend_look_rows` the prior bake on first lend.
Its changes are (row,key) pairs. The reader returns dependency information
even on a miss. Only global and entity development reads retain it. Look
providers own the byte store and retain the root through a read.

## Limits

Typed registration and resource storage remain open. See BLOCKERS.md and
README.md. An id, digest or offset is never a host pointer.
