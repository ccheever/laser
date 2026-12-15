## For the lead

No schema changes. The join needs base_compare, base_scalar, base_validate
and base_whitespace from base/004/text once. Use join.txt for local order.
The field result packs tag in bits 0..7, index in 8..31. All ones means
absent. cp_paint_field_supports_open_scalar takes a tag.

Read join.txt after the lead's providers. Bytecode supplies base_compare,
the index supplies UTF-8 validation and the shared text tail supplies
base_whitespace. The isolated test uses an unchanged base 004 file.
The linked smoke test exercises cp_literal and cp_links_in_forest.

At aa1a78cb3 the ten-group join fails at oracle/combined.py:117.
The projections now share identical vendor/schema/common.lsrk files.
SC_NONE and sc_flag are absent from selected.lsrk and join0.lsrk.
The links and display manifests already supply the decimals and
PLAN_CODE_LAYOUT. A scratch diagnostic obtained 91 fragments by
taking SC_NONE and sc_flag once from sites/vendor/schema/common.lsrk,
dropping the old peer extraction, and leaving the display and links
providers to their manifests. That scratch source had 14,668 lines.
`laser check combi.lsrk` passed with zero diagnostics. The diagnostic
did not build the owners or full link.

The lead CSV at aa1a78cb3 still has baked.rs and paint.rs at partial
rung 0. Please regenerate it from this group's coverage.csv. Preserve
the original ledger and the five physical line counts.

## Remaining inputs

The styles group must supply linked declarations, guarded forms,
open-style admission, theme resolution, metric and translated values.
The current comparison lends the resulting facts to the K tables.
The session and core reader must provide slot properties and consume
write requests. The window owner must provide generation and count.
K owns plan-generation retention. Acquire before reading, retire once
on replacement, release even on refusal. A new generation can reuse
the store only after all older readers release.
