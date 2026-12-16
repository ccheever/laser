## For the lead

Remove the five replay placeholders from the top-level coverage.csv
when integrating this ledger. No change to types.lsrk requested.
The artifacts group needs to expose undeclared, Plan::key, check_key
and workspace_directory. Dispatch supplies Limits::for_all, commands_in
and commands_for. Policy supplies replay_bounds.

Stage shared/unit_catalog.lsrk and schedule/admission.lsrk as
unit_catalog.lsrk and schedule.lsrk. Replay also imports the unmodified
base JSON and digest modules. Copy replay/vendor/base/{pull,radix,json,digest}.lsrk
beside the shared base. Keep the snapshot's fields, number and text
definitions unique. Rewrite imports inside the copied modules to
base.lsrk when joining that module. The group check uses an independent
copy of all seven files from snapshot 007.

The combined check after 9103dc16d5 fails at
`AssertionError: ('inventory', 'rows in both ledgers')` before building
groups (oracle/combined.log). The lead should also remove placeholders
for the other groups that now have ledgers. Replay adopted
shared/tree_digest.lsrk. Its vendored digest is the same as process.

At 31a620780c the join still stops at the same inventory assertion.
No shared file in Loop changed at that merge. The replay check now
links policy's native lo_policy_bounds and its existing loan adapter
for a separate five-test comparison. The main reference overlay
continues to isolate the replay entry points from that substitution.

The simulated active list is private to one invocation. A run lends
state, active, eligible, ends, trace and result arrays and publishes
the trace prefix, including on a denied probe. See the wire contract
in README.md for Locations operation 1 and the index tables. Only
caller-validated catalog text and IDs from the corresponding table
may be lent. Do not pass indexes from another parse to lookup.

oracle/join.py stages the lead's base_module, then uses group_source
for the three files radix, pull and json in replay/vendor/base.
This recipe passed the 89-record, 503-field probe across schedule,
policy and replay on the three K arms. It can be adopted in the
combined driver without a change to types.lsrk.

### Dispatch dependency for replay_tests.rs

The prepared harness calls commands_for and run_one in hourly.rs.
Please publish the prepared-run entry of lo_dispatch_step including
the blocking tier, the command's check, targets and the captured
libtest result. It must invoke artifacts::refuse_empty_tests. The
three inputs are blocking with 1 passed, blocking with 1 ignored,
and nonblocking with 1 ignored. Replay cannot substitute a call to
the scheduler or timing parser for the missing operation.

### Lifetime of timing results

Please provide a shared loan for the text and LoTiming IDs returned by
parse, valid through all layout, dispatch and policy calls. The upstream
Rust signatures return &Timing with owned Strings. A generated safe
Rust owner for an arena would let us retain the typed records across
calls. See repro/reading.lsrk and the lane blocker log.

### Layout dependencies

Supply lo_artifacts_undeclared(unit: u32) -> bool for the representative
ID in the active catalog, along with the optional key and workspace
directory spans. The key query also needs the fallback check string for
commands with no unit. The catalog loan has to be the same one used by
lo_replay_members. Limits::for_all needs dispatch's matching command IDs.

### Replay boundary

Carry real job names and IDs through dispatch's warm and cold views in
one loan. Expose the count and ordered LoRun slice to trace consumers.
A Rust closure that must run at admission time needs a resumable call
or callback ABI. The existing trace output reproduces the prefix but
crosses the boundary only after K returns.
