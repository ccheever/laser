# 3D group integration

The shared layouts are frozen. No change request had landed at the
initial check. The lead owns mesh as well as rotation. Send shared
layout questions in your group's NOTES.md under `## For the lead`.

## Joining

Put a file named `join` at your group root. Each nonempty line names
a production .lsrk file relative to that directory in build order.
Do not include a second copy of the shared schema or any stubs. Put
your independent check.sh and coverage.csv beside join. Test the
release join with `../check.sh build-joined` from the group root.

Five integer records can cross files. See PLAN.md for generating
fields.lsrk and for the remaining layout restrictions. All other
working types need a single joined source.

## Mesh

The lead is implementing the sealed tables, plane and feature queries
in mesh. The frozen P3Mesh will refer to numeric tables loaned by
the shape owner. No private handles or duplicate shared types are needed.
