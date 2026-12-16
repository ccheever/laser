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

The Update 6 run added per-case argv capture and K fixture replay.
All three test files remain partial. The first unavailable calls are
cli_compile and cli_compile_path_all. The reduced callers in repro/
show the missing driver dependency. They use placeholder result types
until the driver's interface lands. No compiler change is requested.
With a driver, rerun the compiler cases, followed by bake and runner
checks. The CLI pipe case also exercises --help and symbols.
Keep this group experimental at rung 2. See REPORT.md for the two
integration runs and BLOCKERS.md for the failed assertions.
