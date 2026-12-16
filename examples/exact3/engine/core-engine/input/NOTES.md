## For the lead

The audited gesture binding now takes the original u64 byte count
before the first chunk. Replace the old flattened height path with
ce_input_height_release_allowed, ce_input_height_row and
ce_input_height_style from the same join. The first call initializes
six u64 words. Follow the key in word 1 and the byte cursor in word 5.
The Rust fixture in oracle/adapter/gesture.rs shows the wire format.
The dialog branch now uses ce_input_dialog_action and
ce_input_record_decision. ce_input_settle takes the target's signed
zero rule before its output slice.

The full join at 03cc742837 fails with `CeProjection declared in
types.lsrk and snapshot/mount.lsrk`. Please rename the snapshot
owner and update its consumers. Input imports the shared record.

Use input/join.list in order. input_records.lsrk declares the private
group's public row types once. CeReceiver, CeExternalHrefOutcome and
CeRevealPosition still come from the parent types.lsrk. Shared providers are linked once from ../shared/. All three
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
* For src/submit.rs, CeReceiver.epoch still needs the actual ReplyEpoch
  construction, receipt issuer validation and retirement operations.
  The K descriptor uses one local epoch handle per receiver. The
  adapter retains the unforgeable epoch payload. CeInputHolds owns
  capture, refused revisions, CeComposition rows, text spans, UTF-8
  bytes and comparison latch. It needs a Session shown_target lookup
  and a tables operation to publish the overlay without a Rust loop.
  Leave the overlay intact until successful publication.
* For src/input_scroll.rs, CeCoverStore lacks a live Session ancestor
  query or an operation to remove the leaving headers from the native
  covered_headers set. K selects the leaving slots by generation from
  a reader loan. The Rust session still updates its own headers. The
  refusal indices use CeTurnStore, which cannot carry the ActionError
  or write a Value. We also need a window measurement transfer taking
  the slot, target and offset
  and returning corrected position, maximum, measured and edge bits.
  Supply the session after any reach action. The edge journal uses a
  separate short-lived CeInputHolds instance.
* A pending-drop operation accepting source and destination slot
  generations, a string key and an optional before key. It must see
  virtualized rows in the same session as the handler dispatch.
* For src/input.rs the new CeProjectionLoan checks the generation and
  number handle but has no way to borrow a Session reader or turn a
  handle into a Snapshot, NodeNumbers lookup or Routes reproject.
  The scratch bridge promotes an accepted projection as a unit and
  retains the scene payload. It takes CeShown handles before applying
  each revision or a folded batch. Please expose snapshot apply and
  fold on the owner's Revision handles. CeTurnStore also needs an API
  Turn pool with mutable access to write sources. The bridge still has
  the contiguous Turn payloads and journal conversion. CeCoverStore
  stores the selected interval, signature and sorted keys. It has no
  route projection operation. Dialog flights use a separate stamp.
* DataPath is a trait bound here. No method of the trait is invoked by
  these four Rust files. ce_request_data selects a method by ordinal.
  It cannot replace Session.advance, handler dispatch, window commits
  or construction of exact_plan::Value. The input action bridge moves
  the surface message batch into extend.

* For src/host_commands.rs, CeHostCommand and CeCommandQueue now
  retain the ordered payload bytes, resolved targets and receipts.
  ce_children_at reads the validated spans. CeProjectionLoan does
  not supply live reader rows, names, ancestor layout, reveal_row
  or a NodeNumbers lookup. Please expose those operations and a
  typed Session command drain carrying Value handles. The platform
  scheme change also needs the application owner. The terminal and
  engine drains now consume the same pending queue.

For the combined Rust adapter, link the private owners from the scratch
joins in input/oracle/link.py with distinct symbol prefixes. The
storage hooks in input/oracle/adapter/seams.py supply the window,
publication, covered, journal and dialog transfers in our standalone
fixture. The lead's landed.py currently invokes only six source
transforms and builds holds.lsrk directly. Integrate the state fields
and publication hooks at the corresponding owners when composing with
the routes and publish transforms. Avoid installing duplicate queues.

The stock default contract test cannot construct Links without
clipboard. The native dialog audit rejects navigationDetent and
navigationGrabber. BLOCKERS.md records both failures and the reduced
K interface probes.
