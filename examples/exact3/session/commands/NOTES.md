## For the lead

Use sources.order and oracle/render.py replay() in the commands group
for the original 760 portable cases. The extended oracle/rows.py
replay() includes those plus 184 batch cases. The new SesCliTurn,
SesCliSlot and SesCliFinding layouts are command projections only.
SesWorkRecord in shared/work.lsrk is for admitted worker handles.
Engine capability tickets can be zero or the maximum u64.

The source list starts with options.lsrk for the named imports.
Its relative imports use the original session types and three unchanged
base providers. The group exposes replay() from the group directory.
The Rust overlay installs just cli.rs beside an isolated generated ABI
package. Use the lead's aggregate bindings in place of ses_commands
when staging multiple overlays. No types.lsrk edit is needed.

Please register commands in oracle/suite.py::cases for the extended replay. From the group
directory it can use the following isolated renderer to avoid name
collisions with other groups' Python imports.

```python
return subprocess.check_output([sys.executable, "-c",
    "import sys; sys.path.insert(0,'oracle'); from rows import replay; print(replay())"],
    text=True)
```

The ordinary group check uses types.lsrk and
the base snapshot. The scratch copy needs no other sibling directories.
For the supplementary check, ./check.sh joined in the group uses the
lead's assembler with archive, waits, transport, driver, inspect and
commands. The full join stopped on the checks copy of
vendor/contract/syntax/members/test_steps.lsrk. Its owner needs to
synchronize that file before the lead runs the complete join again.

For full dispatch please coordinate publication and release of typed
Op, Answer, Diagnostic and Outcome values with JSON and owned byte pools, a driver completion for
run_case's read callback returning inputs and a checkpoint, and live
wait compilation and inspect publication handles. SesRequest and
SesCompletion can carry their keys. The local adapter keeps one slot
per synchronous invocation. It does not publish private layouts.

The ignored hosts_cli parent can count ten successes without running
the test bodies. support/mod.rs::isolated re-executes with --exact
and omits --ignored. Set EXACT_SESSION_CASE to each selected test's
name, run that one with --exact NAME --ignored --test-threads=1 and
require a named result. Both binaries pass eight and fail two this way.
See hosts.json for the child commands and output. This affects the
interpretation of other groups' hourly named-host totals.
