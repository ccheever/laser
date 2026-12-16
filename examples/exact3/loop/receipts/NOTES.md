## For the lead

The named timing map is adopted in the receipts overlay. Stage
shared/unit_catalog.lsrk and shared/unit_controls.lsrk unchanged beside
types.lsrk. The other imports remain shared/tree_digest.lsrk, inventory
(under and input), units (file and control), text and digest from base
007. The join merges repeated import lists.

* Feed lo_receipts_plan the catalog words and catalog text, then five
  spans per path in entry order over a separate text loan (path, working
  oid and mode, base oid and mode). Its result packs the number of
  partial paths above the catalog width. Action 0 omits the path, 1
  supplies absent pairs for equal entries, and 2 requests the working
  and base readings for each unit in order. Spans pack start above
  count. All ones denotes absence. A high result bit signals refusal.
* Give lo_receipts_changed_readers the catalog, each retained five-word
  tuple followed by its reading pairs and the text those spans address.
  Keep both the returned lo_controls_store words and their text alive
  through selection. Gate forwards both untouched. For no controls use
  [0, catalog width] and empty text. lo_receipts_choose accepts these
  loans and changed-path spans in another pool. It returns one widening
  flag and one lo_controls_selected answer per unit per path. Ask reads
  only on 0. These synchronous calls retain no loans after return.
* Units' published lo_units_select still expects precomputed per-path
  hit spans. Please accept the same two loans directly there and use
  lo_controls_load, lo_controls_widens and lo_controls_selected. The
  standalone adapter uses those shared queries through lo_receipts_choose
  in the two lookup sites of Rust Units::select. Pricing stays with units.
* For receipt.rs (606 lines), the controls record contains decisions.
  It has no retained TOML object or lock graph keyed by oid. Please
  expose the typed table and graph handles, package closure and workspace
  dependency keys and the matching Display, Debug and toml::to_string
  projections. Preserve invalid TOML as raw text and prefix the reading
  with mode. The Rust adapter still supplies those readings. Gate and
  inventory need a shared BudgetMiss and processor confirmation visitor,
  plus Key and Qualification JSON envelopes with missing and empty
  processor_confirmations handled separately. Work still owns object IO.
* Shared controls limit both dimensions to 65535, and the catalog caps
  label and number rows at 1048575. Rust lacks these limits. Please
  publish a paged projection with stable unit offsets, ordered path
  continuation and an all-readers reduction across pages. The host's
  aggregate text and decision loans must also fit u32. These differences
  prevent R12 parity even with the published records.
* The combined check stops on duplicate artifacts rows. The parent
  coverage.csv also retains the six receipts placeholders. Please remove
  them on adoption. The joined build separately fails to stage
  json.lsrk for replay.lsrk at line 5.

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
