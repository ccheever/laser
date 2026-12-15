# Assembly

Use `base.txt` and `sources.txt` in the lead join. The group uses
`cl_text`, `cl_put`, `cl_same` and `cl_decimal` from foundation. Its
standalone build reads foundation/bytes once. Plan semantics sources,
number UTF-8 and style words now resolve to the shared vendor files.
The eleven base modules agree byte for byte with snapshot 006.
The earlier parent-manifest and duplicate-ledger findings are resolved.
The group writes only its own coverage rows.

## For the lead

The local synchronous ABI supplies zero-filled u32 slots with room for
twice the count plus one at these boundaries.

* `cl_assets_visit` retains the table throughout one ordered visit list.
* `cl_assets_sound_step` retains it from the first source through completion.
* `cl_icons_declare` retains it while forms are appended. After all
  declarations `cl_assets_icon_commit` clears and reuses that storage for
  the resolved names. Discard unpublished output on failure.

The sfnt reader takes a u64 logical file length and a flag for an already
selected table. Result 5 requests another loan at the offset and size in
the first two words. At `cl_assets_font_step` the corresponding command is
15 and the range is in words 5 and 6 of the face. The confined-read byte
count was already u64. None of these changes modifies shared records.

Two issues remain for a full K job.

1. Give the lowering generation ownership of the icon name, SF name,
   refused, used and font stack indexes. The enclosing stores must
   invalidate or update the indexes at declaration, replacement, clear
   and generation change. Keep the first match for duplicates, including
   the original map iteration order on case-insensitive family lookup.
   In the interim Rust projects the enclosing stores on each query.
2. Provide leases for paged text, rows and output from the syntax and
   file providers with u64 logical offsets and u32 window sizes. The
   current ABI cannot represent an arbitrarily large Rust string or a
   packed collection as one slice. The group retains checked conversions
   and records this as a gap in its ledger.

See [the audit response](AUDIT-RESPONSE.md) for checks and limitations.
