## For the lead

When accepting receipts/coverage.csv remove these six paths from the
lead ledger. The combined driver stops in inventory() at
`AssertionError: ('inventory', 'rows in both ledgers')` before reaching
receipts. No shared record change is requested.

The join uses order, types.lsrk, shared/tree_digest.lsrk,
shared/unit_controls.lsrk, inventory.lsrk (under and input), units.lsrk
(file and control), text.lsrk and digest.lsrk. The latter two match
base snapshot 007. Merge repeated import lists. The standalone harness
uses inventory/paths.lsrk and units/catalog.lsrk and removes the unused
imports of the other inventory fragments.

* Pass `lo_receipts_changed_readers` the five-word catalog header and
  sorted entries. Each has path, worktree oid/mode, base oid/mode and
  two optional reading spans per catalog unit. The result of
  `lo_controls_store` goes to Units::select unchanged. A projection
  span is (byte start << 32) | byte count. All ones means absent.
* Gate needs to supply an agreed visitor for BudgetMiss and its optional
  processor confirmation, plus the owning JSON envelopes for qualification
  and gate records. The qualification field is processor_confirmations.
  A missing field means empty and an empty vector is omitted. Inventory
  operation 6 can then route through this visitor. Gate and checks are
  absent at this revision. Gate retains publication and the cache lock.
* For complete reading parity supply Units' package closure, workspace
  keys, resolved ignored links, declaration rows and settings as typed
  table projections. Inventory provides lock graph and projection calls,
  but the integration driver still needs a shared retained table store
  for arbitrary TOML values and the toml::Value Display, Debug and
  to_string outputs. Distinct spellings feed the receipt hash. Preserve
  raw text on parse failure and preserve the mode prefix on readings.
* For history requests lend action 0 and operation 4 to lo_receipts_step,
  17 state words and the four span words in qualification tree, current
  tree, qualification base, current base order followed by their bytes.
  Supply storage on op 1. Op 20 captures the NUL-separated argv through
  Work with one absolute deadline and validates the diff before the next
  call. Carry both result buffers through lo_receipts_history and resolve
  old controls in rank order. Keep the first failure. No file handles
  are loaned across a callback. Other effectful operations still need
  the object store, gate and process integration.
* The pin has no real dependent. PLAN.md rules out the package binary
  for rung 3. The lead needs a coordinated overlay and the coordinator
  needs an eligible dependent to run at that rung.
