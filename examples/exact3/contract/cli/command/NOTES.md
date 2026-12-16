# Integration notes

## For the lead

No shared record change requested. Use the byte offset of each argument
in a pinned NUL-terminated sequence, with 0xffffffff absent. Discard
unpublished output on every nonzero status of cli_build_options. Eight
u32 cells contain input, output, flags, stdin-as, entry, terminal,
dep-root and target. Bits from low to high encode JSON, errors only,
map, stdin, dev and skip typecheck.

## Waiting on producers

Driver must supply compile_path_for_build, surface and clock advice,
source map costs and check results. Snapshot must supply widget selection
and admission. Edits owns revision-stable fixes, overlays and formatting.
Symbols and gallery own partial reports, preview validation and gallery
cells. Forma server owns request execution and native owns package binding.
None of these groups supplied executable modules at interface freeze.
