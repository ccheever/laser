# Seeded defect for T2 (orchestrator only)

Laser: in `apply_update`, change `seq <= watch.sequence` to `seq < watch.sequence`.
TypeScript: the equivalent comparison in `applyUpdate`.
The base program's own tests must still pass after the plant (none of the
public fixtures delivers an equal seq twice), which is what makes the bug
realistic; the author must find it from the report.
