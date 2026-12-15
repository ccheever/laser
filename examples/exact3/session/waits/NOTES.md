# Session integration

## For the lead

No change to the shared types. Use the existing SesRevisions declaration
for ses_presented. The scalar projection is ses_wait_revisions. The group
build uses types once, then sources.order with private imports resolved
and vendor ABI markers removed. Only join one instance of each base,
num, syntax, Plan and observation dependency. The evaluator, core-route and Plan codec use separate archives.
See oracle/check.py, oracle/evaluator.py, oracle/route_image.py and
oracle/plan_image.py. The last join prefixes five overlapping helper
names in scratch. The vendored sources remain unchanged.

A wait borrows one snapshot. ses_wait_read returns a SesRequest for
app.contract with op 1, directory resource 1, serial 1 and a relative
path length in payload. Give each call a new session identity. Keep
the three-word ticket until ses_wait_receive consumes it. Echo resource,
session, epoch and serial, use payload 0 and supply the actual byte
count. Status 0 carries UTF-8 source, 4 cancels and 5 carries an error.
A stale answer cannot consume a live ticket. Do not retain source offsets after editing.
Return bytes and name offsets from ses_compile_wait are one candidate.
On success copy the names, compile the augmented source, check its type,
derive schema and paths, then retain the plan, schema, paths, names and
expression as one SesObservation in the resident via ses_wait_freeze. In the adapter this
last owner is Until::State. Discard the candidate on error or trap.
No group call writes a revision, advances a checkpoint or holds a lease.

The status in the high half of a u64 is 0 for success, 1 for space, 2
for invalid input, 5 for refusal. The low half is a length, count, ID
or required capacity. Ignore scratch on failure except for a complete
refusal message. A space result without a size requires new workspace.
ses_wait_derive and ses_wait_scope use u32 sentinels. ses_wait_next uses
its own synchronous operation codes, documented in README.md.
The evaluator loans last only until synchronous return.

The stock suite fails outside waits. Compare failure names against
oracle/stock.json and do not filter the unmodified tests. This host has
a local cache of the exact playwright-core version in package.json.
The two ignored hourly web wait tests can run against that copy.
