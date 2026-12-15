## For the lead

No schema changes. The join needs base_compare, base_scalar, base_validate
and base_whitespace from base/004/text once. Use join.txt for local order.
The field result packs tag in bits 0..7, index in 8..31. All ones means
absent. cp_paint_field_supports_open_scalar takes a tag.

Read join.txt after the lead's providers. Bytecode supplies base_compare,
the index supplies UTF-8 validation and the shared text tail supplies
base_whitespace. The isolated test uses an unchanged base 004 file.
The linked smoke test exercises cp_literal and cp_links_in_forest.

At 9a723f226 the combined join stops before checking with
`ValueError: SC_NONE defined in both sites/vendor/schema/selected.lsrk and native/vendor/join0.lsrk`.
A diagnostic join omitting native then lacks base_read_decimal,
base_padded and PLAN_CODE_LAYOUT. Neither workaround is a production
join. Paint requests no changes to shared types.

## Remaining inputs

The styles group must supply linked declarations, guarded forms,
open-style admission, theme resolution, metric and translated values.
The current comparison lends the resulting facts to the K tables.
The session and core reader must provide slot properties and consume
write requests. The window owner must provide generation and count.
K owns plan-generation retention. Acquire before reading, retire once
on replacement, release even on refusal. A new generation can reuse
the store only after all older readers release.
