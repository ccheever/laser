## For the lead

No new shared type is needed. The live overlay links the module that
imports shared/records.lsrk, shared/rows.lsrk and shared/tables.lsrk.
The original join still runs for the three test arms. Include
publication.lsrk from semantics/order. The codec now supplies the
presence bits through its common projection. The update 3 request for
a separate presence mask is resolved.

Keep lib.rs partial while callers retain a growable Vec after a call.
The ten affected methods and helpers span 130 of 1,499 lines. The
minimal fixed-loan case is repro/lend_rows.lsrk. The remaining change
would require coordinating edits through calls with the other crates.

## Earlier integration notes

The independent audit found plan/src/components.rs and plan/src/lib.rs
in both semantics/coverage.csv and your plan/coverage.csv (lines 18 and
22). The merge at aa1a78cb3 resolves the duplicates. Please keep only
the group rows in coverage.csv files. Your aggregate.csv reports 245
and 1,500. The assigned wc -l counts are 244 and 1,499.
The join uses schema/wire, schema/rows,
generated/constants and generated/typed, with texts/requests directly
after texts/hour. The evidence file is written in scratch. Its path
is the last output line of a full check. Read the run's file there.

No shared declaration changes. Supply schema/rows and generated typed
accessors once. The standalone harness now uses the same generated
K files as the production join. Collect the receipt from scratch.
For components pass tables, cells and the table loan. Table and field IDs
on BadReference are zero-based schema positions. PLAN_NONE denotes the
header. Extra fields are list_maxima.count = 1 and resource_pages.args
and gate = 5 and 6. PlanError.row identifies the subject, x and y hold
payloads, field is the italic flag for DuplicateFace.

For plan_validate_semantics also pass header, string spans into one UTF-8
text loan, value bytes, code and the four u32 slices required by the code
group (five words per derive, slot owner, five words per resource, two
words per argument). The codec must complete structural validation first.

In the production join put paths, sources, components and topology
after schema and before the code/value groups. Add base, validate,
lookups, edits, design and diagnostics after code, values and texts. The check
driver lists the exact prerequisite subset. No shared-type edits.
The staged design API consumes both K structure images and the old
mask. The production plan_redecode caller is now in redecode.lsrk in
semantics/order. It takes the encoded image and original
surface followed by the candidate and scratch arguments of plan_decode.
The normal plan join resolves the codec calls. The adapter is responsible
for projecting the decoded candidate into the Rust types.

PlanSemanticsRegion, Vertex, Edge and TypeStep are local scratch.
All code uses the published base text from the lead once. Do not include
any of oracle/ in the production join.

## Update 2

Add schema/wire.lsrk before schema/rows.lsrk. The schema group's
emit command on ff3c572c6 generated the typed rows (same bytes as
our snapshot, plus one final blank line). Its separate rows join
then failed with LSR0102 on base_validate. Include vendor/base/text
before reader in that join. Our production and mutation joins already
include that definition.

For byte compaction pass three consecutive ranges per resource in
initial, initial_args, placeholder_value order, followed by pages_args
per route. K visits the fields in schema order. Offsets return in input
order. Keep the original plan alive until the new bytes are published.

The diagnostic writer takes eight words and three borrowed labels.
Words are tag, row, x, y, field, code tag, pc and code value. Supply
resolved table, field and nested code labels as UTF-8. WrongSurface
uses plan and host for the first two labels. A short output returns
the required length and leaves the destination untouched.
The isolated schema rows join verified and built in scratch when
prefixed with ../vendor/base/text.lsrk (1,062 Lean approvals and 113
residuals). The schema directory remains unchanged.

## Update 3 (historical)

A Rust builder can construct a present maximum ID in a header before
validation. The lead codec's PlanHeader uses PLAN_NONE for absence.
The semantics adapter therefore supplies four presence bits and uses
a K shim to preserve the reserved words in the wire image for both
encode and structure. The reader correctly rejects each present MAX.
For cross-group use with unvalidated header IDs, please consider a
separate presence mask on the writer input. The current group needs
no changes to frozen layouts.

plan_owner_region takes a region column, an owner presence bit and
a u32 index. plan_route_hold_slot takes a column of widened slot IDs.
Both return u64 with 2^32 for absence. Invalid arm indices yield 2^33.
Do not truncate a returned ID before checking the status.

The lead's production source list at aa1a78cb3 with this group produced
98 inputs and 14,280 joined lines. The current compiler accepted the
join with zero diagnostics, including the forward call to plan_decode.
