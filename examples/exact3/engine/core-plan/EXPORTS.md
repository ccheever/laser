# Shared K interfaces for exact-core-plan

Copy these modules unchanged as siblings. Import a record directly
from its defining file and functions from the implementation file.
The layouts below are fixed. The original catalogue in `types.lsrk`
retains its own pin.

## Root settings

`shared/settings_types.lsrk` exports `CpRootSettings`. Its fields in
order are `store`, `phase`, `size`, `next`, `slot` (all u32) and
`waiting` (bool). One cursor serves one ordered request batch. A store
id is private to the session. Zero means no host store.

Import the following functions from `shared/settings.lsrk`.

- `cp_settings_start(store, phase, size, committed)` constructs a
  cursor. Phase 0 is idle, 1 selects loads, 2 selects saves. An absent
  store or an uncommitted save disables the batch.
- `cp_settings_next(edit cursor, rows)` borrows the same ordered
  `Slice[u64]` throughout the batch. Supply at least `size` rows.
  The low word is the slot id. High-word bits 0 and 1 denote
  persistence and component ownership. K requests only persistent
  roots. It returns 0 at end, 1 for load, 2 for save and 3 for a
  pending request or invalid active phase. Read the id from `slot`.
- `cp_settings_answer(edit cursor, store, slot, present, conforms)`
  returns 0 for an initializer fallback, 1 for an accepted load, 2
  for a completed save and 3 for an unmatched response. A mismatch
  preserves the outstanding request. Finish a call before continuing
  the batch. Discard the cursor after completion.

The caller supplies the host store and loans its value to the schema
checker. K retains no host pointers. Native and wasm32 tests are in
`shared/settings_tests.lsrk` and run in `./check.sh joined`.
