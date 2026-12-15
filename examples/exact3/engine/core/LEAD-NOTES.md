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

## protocol

The allocator now offers bounded undo and cleanup for interleaving
with the journal. Capture `undo.len` before a slot operation. Keep
the resulting range with the operation even if it refuses. A range
may be empty when every touched row was already recorded for this
stamp. During rollback, visit ranges in reverse order. The calls

```text
core_slots_rewind_step(edit state:, edit rows:, edit undo:, mark:, limit:)
core_slots_discard_step(edit undo:, mark:, limit:)
```

return `CoreProgress`. The mark is the earlier length and the limit
is in slot records. An out-of-bounds mark fails before consuming any
credit. On success, debit `completed` and resume the same range until
`remaining` reaches zero. One page preimage counts as one record.
Always use discard for committed preimages and rewind for rollback.
These functions leave the ordering of other kinds of undo with F.

## session

See protocol above for the slot handoff. Keep the writer locked
while a rollback is incomplete. The intermediate state may refer
to a page that has already been removed. Acknowledgement stays
outside the undo log. There is no change to the shared records.

## keyed

For a single charged probe when updating a live key count, use
`core_keyed_index_value_mut` in [storage/index.lsrk](storage/index.lsrk).
Check `status` and `present` before using the old `value`. A successful
edit installs the replacement and returns a one-based `entry` in the
exclusive bucket. To finish an edit that depends on the old count,
write the new word through that entry before cloning, looking up or
releasing this root. Do not retain the entry after another operation
on the same root. A snapshot taken before the edit keeps its own
value. A miss or refusal gives entry zero. See the collision and
retained-root cases in [the index tests](storage/oracle/index_tests.lsrk).
