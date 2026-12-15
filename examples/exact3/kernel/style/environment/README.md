# Environment and cells

Run `./check.sh` with the same environment as the parent project.
The standalone check builds the joined library, tests the group and
runs both Cargo suites. When invoked by the parent in a disposable
copy, the child runs focused controls and faults. The parent does the
shared library build, vectors, generated inputs, skipped calls and
Wasm execution once for all groups.

The [interface](NOTES.md) describes the output words. The public item
inventory is in the [parent README](../README.md). Oracle examples
exercise the unchanged Rust bodies. Two private functions are exposed
to those examples by pass-through functions in a scratch tree. K
receives raw binary32 or binary64 words. The cell rounding oracle checks
the platform ceil against libm 0.2.16. Computed NaNs compare by class.
Every other result compares by bits, including the sign of zero.

Run `kmutate environment/env.lsrk --root . --run 'python3 -B
environment/oracle/run.py'` at the parent, then repeat for cells.lsrk.
See [survivors](mutation-survivors.tsv). The scalar table has no
storage lifetime beyond a call. K decides the result and how much
output to reserve. Rust carries the page and comparison handles.

There are 646 lines of Rust test and generator code and 195 lines of
Rust adapter code. Neither is included in ported line counts.
