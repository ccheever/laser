## For the lead

Shared declarations need no edits. Join sources in [order](order) and
stage the frozen types and base 006 imports. The draw entry consumes
checked Contract calls. The bridge in oracle/adapter/wire.rs shows the
SurfaceType tags, u32 little-endian lengths, field names and enum words.
Preserve field order. The layout result uses three u32 cells for status,
fixed byte size and writer set. The module reader needs prior general
Wasm validation. See research.md for the evidence boundary.

Stage ignore.lsrk from base 006 alongside the earlier imports for the
signature visitor. web_draw_select_calls now takes all surface calls plus
a framed name table. The three entry signatures in PLAN.md are unchanged.
The file job cannot publish payloads above one u32 slice. A future
chunked protocol must keep the original input available to provenance,
the module reader and the asset publisher until the publication commits.
