# Schema join

Use the lead's base/join once. Schema uses fixed-width ids and offsets.
The schema freezes a first tracked list, ordered saved, resource, content
and capability slots, list bases and list owners. Descriptor storage
and workspace must remain separate until publication.

The production join consumes GDReader, gd_shape_decode and codec operations
from delivery, which precedes schema. Do not add a second copy.

## Joining schema

The [storage contract](README.md#storage-contract) describes the
descriptor transport. Give gc_schema_new eight u32 words per descriptor,
including maker responses, and keep the parsed name bytes with the
published table. In a describe-only call omit maker rows and pass zero
for makers. gc_schema_check_layouts uses a separate workspace of at most
three u64 words per input byte for the ordered shape stream. A row read
needs eight u64 words per pre-order node including enum alternatives,
one u32 capacity per node (all ones for uncapped), and scratch bytes
equal to the input length. Only GDReader.code zero publishes written.
The production group needs no additional frozen declarations.

## For the lead

The typed gameplay surface remains open. K hooks are indices, so a
closed game needs a generated dispatch owner for maker, boundary, kind,
decode and rebuild calls. Current integration still invokes the real
Rust callbacks through the scratch adapter. For engine marks, supply
merged store rows including restore and fallback marks. The K filter
takes effective presence and live identity separately.

## Activity and typed access

Provide a separate twelve-word u64 state for each activity walk.
Request 1 consumes column marks, including removals. Report dead
indices with event 1 and live ones with event 2, then end with event
3. Request 2 takes a resource answer (3 absent, 4 marked). Request 3
publishes the row count and up to eight live entities, then takes
event 5. Zero completes the walk. Changed pages use a separate
three-word u32 pending run, sorted effective indices and one final
drain. A full page range ends at row 64 or 512, exclusive.

The reads recorder currently stores the resource slot for op 4.
The ignored declarations warning needs the original authored file
and line to travel with an outside observation. Preserve that site
alongside the first observation through presentation and warning
selection. The existing dependency key may still be deduplicated.

### Coverage ownership after the independent audit

R6 requires the top-level coverage.csv to list only lead-owned paths.
Please move the generated aggregate to a differently named report and
remove the six schema duplicates from core/coverage.csv. The authoritative
six rows stay in schema/coverage.csv as PLAN.md and oracle/ledger.py
require. This group cannot edit the lead's aggregate or generator.
