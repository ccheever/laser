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
path length in payload. Give each call a new session identity. Lend one
zeroed SesRequest row for the ticket. Keep the entire request there
until ses_wait_source or ses_wait_receive consumes its serial. A
consumed ticket cannot issue a second read. Echo resource,
session, epoch and serial, use payload 0 and supply the actual byte
count. Status 0 supplies raw file bytes to ses_wait_source, 4 cancels and
5 carries a UTF-8 host error. Supply at least the diagnostic length or
64 bytes, whichever is larger, for a single-shot host error. A success
needs only the 64-byte diagnostic loan. ses_wait_receive is the existing
UTF-8 completion interface.
A stale answer cannot consume a live ticket. Do not retain source offsets after editing.
ses_wait_prepare checks the probe and fills one SesWaitDraft row. Its
successful result is the exact byte capacity for the name table.
ses_wait_augment takes the app component lines and that draft, calls
ses_compile_wait and writes the name table on success. Keep the table
with the augmented text. Compile that text, call ses_wait_resolve,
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

For the integration tree at 03cc742837, the joined native and wasm32
libraries build. In the session-level oracle/suite.py, include transport
in the list of groups that use oracle/render.py. Otherwise k-only stops
with `transport has no joined vector renderer`. In the waits group use
the regular check.sh path. Its manifest verifies the sample before reuse
and records a compiler per file. The previous lead digest has changed.

For the joined wasm32 replay, archive trace frames require a larger
stack. The cross-module arena loan in shared/abandoned.lsrk rules out
the linker argument. In scratch I moved the exact provider bodies into
the root module with all three ses_pages_* functions private. This
accepts --wasm-ld-arg=-zstack-size=1048576. The checks/oracle/wasm.js
view then detached when archive_pages grew memory. Use the pattern in
waits/oracle/wasm.js, which reads memory.buffer after each call. The
same 1,075 group tests then ran on wasm32, plus 41 shared tests in
their own module. No source changes are needed in the wait group.

The stock suite fails outside waits. Compare failure names against
oracle/stock.json and do not filter the unmodified tests. This host has
a local cache of the exact playwright-core version in package.json.
The two ignored hourly web wait tests can run against that copy.
