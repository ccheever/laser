## For the lead

No new shared declaration is needed. Include observe, jobs and txn once,
then projection.lsrk and boundary.lsrk. All fifteen production entries
are listed in SOURCES. Only the oracle join includes the Rust ABI probes.

The combined Rust adapter uses the jobs stack, scheduler, cold paths,
shape table and release owner from the integration at 9a723f226. It also uses
the observed row and summary bridge. The K transaction requests the
current frame by job and slot, and sends the result back to the same
producer. On escalation the unequal box is released first. HeldAnswers
then drains accepted answers in insertion order. The standalone K
boundary has the same order via the lead's la_session_order.

The remaining service request concerns job.rs and job/cold.rs. Supply
one session operation accepting (session, generation, active slot,
question, credit) and returning a resumable owned work handle or a
terminal answer with the updated memo, proof, provisional revision and
bookmark effects. A frame index names an opaque solver instance in the
current Rust provider. It cannot supply its state or commit the effects
without that provider. See repro/live_session.lsrk for the distinction
between session and slot. No transaction type should own a second cache.

The Linux product object now uses Clang function and data sections from
the unmodified txn.c. Keep the ordinary archive for the Rust adapter.
The three product link checks still require the driver and entry symbols,
reject all unrelated matches, and distinguish the seed from no_leaf.


The check now publishes the fresh report under
`$CARGO_TARGET_DIR/txn/evidence.json`. In the lead's disposable group
copy it also creates the missing group evidence file. Existing snapshots
are left untouched. The integrated test runs the original Rust suites
first, then tests the combined style and job bindings and the private
transaction fixtures. The adapter call list lives in
oracle/adapter/entries.txt. Each listed binding must fail its bypass test.
