## For the lead

No new shared declaration is needed. Include observe, jobs and txn once,
then projection.lsrk and boundary.lsrk. All fifteen production entries
are listed in SOURCES. Only the oracle join includes the Rust ABI probes.

The combined Rust adapter uses the jobs stack, scheduler, cold paths,
shape table and release owner from the integration at f871cbfb9. It also uses
the observed row and summary bridge. The K transaction requests the
current frame by job and slot, and sends the result back to the same
producer. On escalation the unequal box is released first. HeldAnswers
then drains accepted answers in insertion order. The standalone K
boundary has the same order via the lead's la_session_order.

The lead now supplies work.lsrk, journal.lsrk and the root publication
service. The current blocker is wiring the live typed solver, leaf
clone, recursive callbacks and arena reservations to those services.
Keep the job identity, frame slot and snapshot token together. The
provider retains the real objects and commits to the same cache.
See repro/live_session.lsrk. The standalone validation cursor still
has no typed equivalent of the tree and journal loans in the adapter.

The journal still takes 16 words per row. Observation, root, legacy
and patch holds use the unused epoch word for the previous index root.
The newest hold is linked on the next append, after graph acquisition
has succeeded. Both la_session_save and la_session_root_save can
publish the cursor alone. Dirty and
root directories now use two words per entry. Preserve even words for
keys and odd words for child links. Immutable observation and patch
projections must be sorted by packed key. The ancestor counts use
base_map64 with four words per distinct live or displaced key.
The review cursor streams u64 question offsets. The observe producer
still applies the pinned eligibility policy when a seventh distinct
question arrives. Its retained projection remains 74 words.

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

### Base snapshots at f871cbfb9

There are no vendored files in txn. The group follows PLAN.md and
joins the lead's table and the text group's text source. Compared
byte for byte, ../vendor/base/table.lsrk matches snapshot 002 and
../text/vendor/base/text.lsrk matches 001 and 002. The current
snapshot is 006. Please refresh both at their owners and include
the snapshot check in the shared join. The transaction group will
then pick them up without separate copies.
