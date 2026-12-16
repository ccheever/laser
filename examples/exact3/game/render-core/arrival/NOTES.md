## For the lead

The 501-line arrival.rs row remains partial at rung 3. These are the
four published interfaces used here.

* Registered and Registrar use the live RcRegistrationState in
  shared/registered.lsrk. rc_arrival_payload checks the width before
  setting selector 1. The lease uses that header's owner and renderer.
  Geometry sets the same selector after geometry admission. The
  producer registration overlay supplies the field migration.
* Producer and Pending use RcProducerCalls from shared/callbacks.lsrk.
  The producer callback overlay installs event 1 with rc_hook_install,
  removes the stored Pending pointer and calls rc_hook_pending once per
  dispatch. rc_arrival_changes builds RcChanges with empty spans, the
  clock and the returned previous tick. The host lends the actual
  Records and invokes Producer::sync. The separate imports test uses
  the published modules and shared/contracts/types.lsrk directly.

RcRegistrar identifies a producer and epoch. Its pipeline book has no
operations for borrowing Registered.initial.payloads or its geometry
mirrors. Please expose registration-scoped operations to issue the
initial payload lease and install the fixed index mirror with its
arrival ranges. RcProducer needs a dispatch operation accepting a
live RcRecords loan, a scope that distinguishes world from every u32
view, and the pending change fields. RcChanges lacks the gone, search
and optional pose-read fields used by the borrowed Changes. Retained
draws also need a store loan that resolves RcRetainedDraw indices to
a full Owner, Record and pose pair for cloning and writeback.

RcWaiting has no owning, identity-preserving slot for a foreign
Rc<dyn Any> and arbitrary captured Fn. The remaining callback and
drop boundary is reproduced in repro/closure.lsrk. The K queue now
stores all wait metadata. Each foreign slot contains only those two
captures. The game-data AVL still needs six u64 words per distinct
scope. A paged index is needed beyond 715,827,882 simultaneous scopes.

Please include the entries in evidence.json under refused_bypasses
and refused_replacements in the next aggregate witness refresh and
include mutation-survivors.tsv in the survivor ledger. The production
join already supplies both shared modules. The group-only build adds
them in oracle/standalone.py.

The brief and wc -l count 2,502 physical lines. The shared inventory
counts 2,509. The manifest stops at game/render-core/src/faults.rs
(237 in values and 238 in inventory). Please align inventory.csv and
the totals in oracle/join.py with the group briefs. This check runs
the lead's join in GROUPS.tsv order. Bun is absent here. The gate
requires the stock and adapter failures to match by exact test name
and the missing-tool diagnostic. Where Bun exists both must pass.
