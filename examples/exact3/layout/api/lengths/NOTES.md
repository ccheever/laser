## For the lead

No shared changes requested. CalcTable storage travels as a LaCalcTable
descriptor plus a synchronous Slice[u32] loan. Each expression occupies
seven words in order (px low/high, fraction low/high, coefficient low/high,
exponent). One table ID addresses one expression. The descriptor carries
the live count and comparison flag. Side bits are TRBL from bit zero.

## Call sites

The `LaCalcTable` descriptor and its words belong to one tree. Access a
row via `la_lengths_read_expr(data: rows, at: id*7)` after checking
`id<table.count`. Use `la_lengths_reads` and `la_lengths_linear_at`
for the two CalcExpression methods in style.rs. Use
`la_resolve_comparison(rows:, id:, basis:)` on a selected comparison.
The style.rs insert path must turn an infinite fraction's px into NaN.
The calculation builder alone publishes real headers.

Read `LaResolvedSides.diagnostic` before using its TRBL values. For text,
project the current `LaTextProperties` slot with
`la_shared_text_properties_from_text_properties`. The two unsupported
operations take the presence of the style's line height, plus paragraph
presence and writing or measurement writing. Both return zero on success.
The root host service takes the unchanged LaHostBlock and an editable
LaHostStyle. Only a terminal action with request zero publishes fields.

## Math snapshot

The lengths manifest includes snapshot 005 of base/libm for powers and
floating selection. Join these vendored files once. The Rust probe driver
needs `-Clto=thin` when Apple's linker cannot read rustc's LLVM bitcode.
The check writes evidence both alongside this file and under CARGO_TARGET_DIR.

## Audit handoff

The lead corrected the line-count check at f192f3361. All five lengths
rows use the brief's convention. The same manifest and shared types
still apply with compiler update 3. Run the gate with K_PIN or LASER_PIN
set for the selected compiler. The parser and adapter bypass checks use
the generated bindings and do not enter the production manifest.
