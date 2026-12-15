## For the lead

No shared type change requested. The command consumes NUL-terminated UTF-8
arguments, one terminator per argument after vocab. Zero bytes means no
names. Pass separate output and error loans and three u32s in the order
exit code, stdout bytes, stderr bytes. Retry -1 with those sizes. Consume
neither stream until success. To interleave the streams, pass
4 + 2 * argc words. Word 3 counts pairs. For each pair emit stdout and
stderr up to the two cumulative ends, then emit any remaining bytes.
Use the three-word form when only independent streams matter. See oracle/prepare.py and oracle/stage.py
for the join. Link the generated module independently to avoid duplicate
lower and syntax symbols in a shared source assembly.

The reference main test target aborts with a stack overflow in stack_depth.
Retain the failing invocation and rerun missing cases separately. Stock
vocabulary tests have six failed assertions even in isolation. No rung 3.

Final comparison on compiler update 6 showed identical failure lists
and one identical stack abort. Keep this group experimental at rung 2.
The local command ABI, per-entry offsets and K-only build are described
in README.md. The six focused failures are detailed in BLOCKERS.md.
