# Provider probes

Use the joined build in TMPDIR/joined. Append the body of a probe to
a scratch copy of apple_join.lsrk, merging any types import into the
first line, and run laser verify on the copy with --lean. Unresolved
names are proposed provider entries. These failures identify missing
integration, not defects in the K compiler. The workspace probe is a
positive control. It can compile but the unmodified missing-parent
seed never calls the port. It passes its own Rust closure to its own
Rust helper. No call to this K can observe it.
