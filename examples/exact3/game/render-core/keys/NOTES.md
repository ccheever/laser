## For the lead

The ten entries in inventory.csv count an additional terminal empty row
per file. They total 2,413 lines versus 2,403 in the lane brief.
The ledger retains the inventory counts to satisfy oracle/join.py.

### Shared imports for keyed.rs at aa4e82d684

The keys group imports RcRegistrationState, RcUniformState and
rc_registration_has from registered.lsrk, rc_uniform_timed from
binding.lsrk, RcSlotTable, rc_slots_new and rc_slot_commit from
slots.lsrk, and RcSelection and RcPreparedKeys from types.lsrk.
rc_keys_snapshot checks the committed cursor returned by
SlotRoutes::next against a dense slice of registration headers.
The slot binding and uniform code still belong to the lead. No
duplicate definitions or new ABI records are needed for these calls.

The first argument of both rc_bundle_append and rc_selected_words is
now RcSelection. The adapter lends one name and a range into u32
words. It uses selector 0 on the individual registration even when
the shared uniform has already acquired the time tail.

### Missing publication interface for keyed.rs (189 inventory lines)

* Registered currently exposes renderer, owner and flags. Please supply
  a read loan by committed slot for the producer name, source, recorded
  bit, optional RcSelection and backing word range, named-part spans,
  pixel attachment and current shader text. A missing selection and an
  empty selection have different results.
* RcSlotTable owns the route cursor. It has no shader key storage. Please
  supply a checked renderer operation that consumes RcPreparedKeys, its
  immutable image and the current route table. Recheck renderer and slot
  count, then atomically publish the canonical table, the per-slot 32-byte
  keys and optional pixel key to the resident slots and device. Retain
  the old installation on refusal. Expose the device's made-any and
  eager state plus the renderer's pixel membership for this transaction.
* Selector 0 and RcUniformState cover all current timing needs.
  Keep the sticky session writer separate from per-registration timing.

The keys check reuses the production join and stages only under the
configured target. The renderer can continue to call the existing
short ABI names. The new typed K entries live in api.lsrk and
shader.lsrk. Selector 0 is still supplied by the shared registration
overlay. No new dependency files are needed.

A future owner migration needs a renderer-owned canonical table image
and a way to borrow live slots and GPU state while installing a checked
RcPreparedKeys. The Rust facade currently exposes a writable BTreeMap
and separately owns the source references used by Data and SnippetField.
The baked profile must keep the two definition-site macros as long as
Rust consumers supply the source expressions.

The prepass path passes::attachments::pixel_clear_encoded_pass_uses_the_prepass_resolved_depth
is a positive rc_next_token witness. The current namespace implementation
tokenizes inside K, so its outer trace shows rc_scope only. The joined
witness checker can find the token call through the unfiltered suite.
The new builder has a local u32 decimal writer because the provider
subset does not include gd_digits. No edits to the provider are required.

## For the lead

The audit steer and the current BRIEF use wc -l, giving 2,403 lines
across these ten files. inventory.csv includes one more terminal row
per file, giving 2,413. Please update the shared inventory and
oracle/join.py manifest total together or allow wc counts checked
against the Rust tree. Direct manifest() currently rejects the first
wc row, baked.rs. The standalone keys check verifies both conventions
against the pinned Rust files and passes the inventory units only to
the staged copy of the shared manifest. The checkout stays untouched.
