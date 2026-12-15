# Grid integration

Geometry belongs to the lead. Tracks includes repeat and placement. Frame
includes position. See PLAN.md for the shared layout and call conventions.

Each group should put a file named `SOURCES` beside its check.sh. List
production K paths relative to your directory in dependency order, one per
line. Omit tests, standalone owners, fixtures, shared.lsrk and vendor code.
Until the list lands the combined check uses your top-level *.lsrk files.
Stage shared.lsrk as a sibling to import records. Keep group-specific
questions under `## For the lead` in your NOTES.md.

## tracks

Please expose gd_auto_repeat_count for the names group's repeated_lines
integration. The four fixed widths 0, 104, 105 and 145 px exercise counts
1, 1, 2 and 3 before collapse.
