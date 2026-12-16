# Calling capture

Join in order after controls and selection. The scalar ABI for rendering is
`at_capture_render(op, flags, part, text, edit dst)`. It returns a byte count,
negative exact requirement without writes, or -9223372036854775807 for
invalid UTF-8. Use an empty window to measure. Keep text immutable across
both calls. Parts 0 and 1 are header and Swift, 2 is newline-terminated
root-relative paths except for dialogs where it is the constructor suffix.

| op | flags from least significant bit up |
| --- | --- |
| 0 | AtCommands in order, captured present |
| 1 | captured present for a standalone drain |
| 2 | refusal code for key and guidance |
| 3 | AtLinkSelection in order, clock, shown |
| 4, 5 | worlds, identifiers with worker bit |
| 6 | AtFieldEntries in order with presence bits for handles, selected clock. Pass origin as text. Check at_capture_field_failure first. |
| 7 | at_capture_dialogs result, only on presence |
| 8, 9, 10 | event mask, search mask, keyboard/insets/textarea. Each returns paths on part 0. |
| 11, 12 | no-search Swift on part 0, installers in source order followed by canvas and resident |
| 13 | clock refusal on part 0 with archive as text |
| 14, 15, 16 | clipboard registration with prefix as text, standalone refusal, attach recipe with step and reuse part |

at_capture_plan_inputs takes low flags clock, scroll, companion, dialogs,
share and bits 12/13 for native views and refresh plus selection's plan
columns. at_captured_inputs_for_plan takes the full facts listed in
selection.lsrk. Both return presence, clock, shown in bits 0–2.
at_capture_command folds name and arity with a running mask starting at
zero. Bits 0–2 mean share, open and reply. at_capture_refusal returns
0 for acceptance. Use the plan provider for command iteration.

## For the lead

No shared declaration changes requested. The view projection in the
selection group and its existing dependencies suffice.
