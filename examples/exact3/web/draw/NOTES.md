## For the lead

Shared declarations need no edits. Join vendor/base/006 once, types once,
then the sources in the order listed by oracle/check.py. The draw entry
consumes checked Contract calls. The bridge in oracle/adapter/wire.rs
shows raw SurfaceType tags, u32 little-endian lengths, field names and enum
words. Preserve field order. The layout result uses three u32 cells for
status, fixed byte size and writer set. The module reader needs prior
general Wasm validation. See research.md for the evidence boundary.
