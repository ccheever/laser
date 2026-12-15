## For the lead

Use input/join.list in order. input_records.lsrk declares the private
group's public row types once. CeReceiver, CeExternalHrefOutcome and
CeRevealPosition still come from the parent types.lsrk. No shared/
directory was designated in LEAD-NOTES.md at 549c1a092f. All three
base providers match snapshot 007. The standalone harness brings in
the native local transfer reader and vendor/scene outside the root join.
For a selective join please add fields to the input dependencies in
GROUPS.tsv. control_input.lsrk uses ce_fields_number,
ce_range_bounds_from_props and ce_sanitize_range_value from
fields/controls.lsrk, plus sc_ci and sc_trim from the kernel schema.
The complete join already includes those definitions. The standalone
driver selects them and the fields group's integral libm dependency.

The following requests concern types owned outside input. Please expose
these operations on shared handles when the corresponding groups land.

* An engine action transfer taking the event and argument payload
  handles and returning the verdict and ordered changed slot IDs.
  The input batch returns u64 entries with the operation low and its
  argument high. Operations 32 through 40 write, reproject, collect
  windows, collect surface messages, mark dirty, drain host commands,
  attach sources, apply windows and publish surfaces. The argument
  of 32 is the zero-based write index. That of 39 is the route bit.
* A publisher operation that accepts or refuses a revision against
  CeReceiver.epoch. CeReceiver.composing must identify a live
  CeInputHolds instance. K owns the sorted holds, comparison latch
  and UTF-8 bytes. Retire only on acceptance. The native adapter owns
  a generated session handle per receiver. No borrowed text escapes.
* A window measurement transfer taking the slot, target and offset
  and returning corrected position, maximum, measured and edge bits.
  Supply the session after any reach action. The edge journal uses a
  separate short-lived CeInputHolds instance.
* A pending-drop operation accepting source and destination slot
  generations, a string key and an optional before key. It must see
  virtualized rows in the same session as the handler dispatch.
* Window-owned pending and resolved CeHostCommand batches with
  CeShareRequest payload handles valid through presentation or release.
  The terminal companion also consumes the pending queue. K already
  builds the projected name index and resolves picture ambiguity.

The stock default contract test cannot construct Links without
clipboard. The native dialog audit rejects navigationDetent and
navigationGrabber. BLOCKERS.md records both failures and the reduced
K interface probes.
