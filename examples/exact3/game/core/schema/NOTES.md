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
