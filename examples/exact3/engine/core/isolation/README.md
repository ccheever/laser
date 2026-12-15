# Isolation: sub-arena accounting and the poison-pill table

Run `./isolation/check.sh` from the core directory with the environment in
the [crate README](../README.md). `./isolation/check.sh vectors` stops after
the Rust harvest, `test` after the seeded mutations, `mutate` runs
`kmutate` over `arena.lsrk` and `poison.lsrk`. Only a full run writes
`evidence.json`.

The group covers `src/sub_arena.rs` and `tests/sub_arena.rs`.

## What K owns

`arena.lsrk`:

- The table's state: the last incarnation issued, the sandboxed aggregate,
  the number of quarantined batches and of poison entries.
- Each arena's entry: incarnation, profile, slot and byte quotas, live and
  quarantined slots, live bytes.
- Registration, which refuses the host's id or a taken one and issues the
  next incarnation, saturating.
- The profile scope that a turn or an eviction checks.
- Quota changes, where the same quota is nothing to do and tightening
  below use is refused.
- Unregistration, which an arena with live slots refuses.
- A slot's admission, in Rust's order: a length past 32 bits, a missing
  arena, the slot quota, the byte quota, the sandboxed aggregate.
- A byte change's check, in Rust's order: ownership, 32 bits, a missing
  arena, the arithmetic, the quota.
- A removal's accounting. A slot a reader could see stays counted and is
  appended to the quarantined batches until the host acknowledges its
  epoch; otherwise a sandboxed slot leaves the aggregate.
- The ack release. Waiting batches keep their order; each released one
  debits its arena, if that arena is still the same incarnation, and the
  aggregate, if it was sandboxed.
- The slot list's constant-time detach (the last slot takes the place)
  and its restore on rollback.
- Each rollback step's counts.

`poison.lsrk`:

- The poison-pill table: entries sorted by (message, hash), binary search
  and ordered insert and remove.
- The write-ahead mark. Two unblessed attempts quarantine a widget, and a
  widget refused at its threshold is marked quarantined.
- The restore when the ledger refuses a mark, blessing, immediate
  quarantine, and the merge of persisted marks.
- The bound of 1,024 retained entries. When the table is full, blessed
  entries are dropped first, then the first unquarantined entry in key
  order, then the first entry.

## What Rust or the host still owns

- The slot usage map: each slot's owner, position and field lengths,
  keyed by slot. Rust reports to K whether a slot is the arena's and its
  field's length.
- The undo log, which records what to give back.
- The ledger, a trait object the host persists through. K says which
  entries it keeps and when a change must be saved.
- The session's turn.
- The memory. K's lists are host `Vec<u64>`s. Where K refuses a batch or
  a poison entry for room, the adapter doubles the list and asks again.

## Evidence

- `oracle/isolation_probe.rs` is appended to a scratch copy of the
  unmodified sources as a child module of `sub_arena.rs`.
  - The copy renames each wrapped method `*_original` and marks where
    `create_text`'s admission passed. Nothing else changes.
  - Each wrapper records, in K's layout, what K is told and what Rust
    decided.
  - Records are written from the stack, while the crate's own tests and
    the SDUI host's tests run, one at a time.
- Two replay files decide each record through K:
  - `oracle/arena_tests.lsrk` covers registrations, quota changes,
    unregistrations, admissions, byte checks, removals, ack releases and
    slot detaches.
  - `oracle/poison_tests.lsrk` covers poison operations.
  - Each replay compares the status, the counts and the lists after with
    Rust's.
- `oracle/edge_tests.lsrk` covers what those tests do not reach:
  - each refusal's order and each bound at its limit;
  - a batch list that is full;
  - the rollback of a removal among batches of another arena;
  - a release for another incarnation;
  - the poison table at its 1,024-entry bound, with each of its three
    evictions;
  - the ledger's refusal.
- The adapter in `oracle/adapter/` replaces `sub_arena.rs`'s table and
  turn with `impl.rs`. It keeps the public items and the unit tests
  verbatim (`setup.py`). Exact-core, exact-sdui-host and exact-core-plan
  (`hello`) run unmodified against it. The plan crate keeps its own map of
  anchored arena ids and makes no isolation call; the check requires each
  operation the SDUI host reaches to have run there.
- No test of either crate has its ledger refuse a save, so
  `core_poison_restore` is reached only by the edge tests and their seeds.
  The integration audit does not require it.
