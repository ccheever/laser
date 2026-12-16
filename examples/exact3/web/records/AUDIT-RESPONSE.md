# Web records audit response, round 2

The counts below refer to the audit run. See [the latest checks](research.md)
for the subsequent plan and publication file imports.

The [coverage table](coverage.csv) lists the seven assigned files. The
first-round response is in commit 34d31a5e4. Its regression cases remain
in the main replay. All builds below use Update 7, compiler 3214567e,
and the pinned Exact3 source at fa6a2bcc. The per-file [mutation
results](mutations.json) retain the original compiler for unchanged
implementations and tests.

## F1 · Diagnostic output above 2 GiB

The reviewer supplied 357,913,950 copies of U+0001. Commit 1d516c5ddc
added [the test](oracle/adapter/diagnostic_tests.rs) before the adapter
fix. With the old adapter loop and the native K writer, the size after
2,147,483,648 was 4,294,967,296. The generated binding returned
`OverflowTrap` before K could use that slice.

The [adapter](oracle/adapter/diagnostic.rs) now caps each retry at
4,294,967,295 and drops the previous draft. It begins at a power of
two covering the input message. This avoids scanning the entire input
for every small allocation. The fixed writer returned 2,147,484,258
bytes. The installed `web_records_large_refusal` compares the complete
typed diagnostic with the original Rust answer. The ABI still requires
each input and the complete rendered output to fit a u32-length slice.
A short return at the maximum size fails explicitly. The check needs
several GiB for this case.

## F2 · Using the answer

Three tests compare the installed refusal, compiler refusal and usage
values with the pinned Rust bodies. Skipping each K call in turn must
still be detected by the trace. In a separate run, the instrumented
[binding](oracle/adapter/run.py) changes the first byte of the lost
message in successful K output. The three callers must see that change
and every other field must still match.

The [discard controls](oracle/adapter/live.py) call K on another input,
consume the payload, then return Rust's value. This includes the
reviewer's dummy refusal. All three required call traces still pass.
Each test must now fail specifically at the changed field. The harness
requires the three names and three assertion messages and rejects a
crash or a compilation failure. These switches exist only in scratch.
See `integration.carriers` in [evidence](evidence.json).

## F3 · Exact output capacity

The [capacity test](oracle/replay.lsrk) writes the 19 bytes of
`web.static-required` into 18, 19 and 20 bytes, checks the short
refusal and compares the exact-fit text. The independent N8 mutation
changes the vendored writer's strict space comparison to an inclusive
one. Both native builds and Pilot must fail
`test_web_records_diagnostic_capacity`. The unmodified Wasm replay
runs the same boundary cases. The check applies N8 on its own.

## F4 · Suite failures and nested output

[The comparison](oracle/adapter/stock.py) reads the last libtest
summary and failure list per target. The counts must agree. Nested
browser output is labelled in the saved log. A match requires the
target, test name and panic location. A negative control changes a
location without changing the count. The check compares web with
[the lead's stock log](../oracle/failures/stock-exact-static-web.txt)
and runs the stock server before installing the adapter. It records
both directions of the difference. The final gate rejects any failure
without a stock match. The raw Cargo exits and the suite pass indicator
remain separate from the comparison.

The reviewer's macOS run had 48 web failures and no server failures.
Its mechanism_matrix failure passed on a separate rerun in both trees.
The comparison has no exception for that test or for load. Counts in
[evidence](evidence.json) are for the recorded Linux run.

One failure in this run is absent from the lead log.
`every_browser_fixture_script_parses_without_a_browser` fails at
`web/tests/authored_data.rs:663:5`. Bun cannot load Rolldown's Linux
native binding. An [independent stock run](oracle/failures/stock-authored_data.txt)
on the same machine reproduced it. In another fresh copy of the Rust
pin I ran `cargo test --offline --locked --no-fail-fast -p exact-static-web
--test authored_data -- --test-threads=2` under the same offline and Node
wrappers. Both targets had 12 passes, two failures and one ignored case.
Both panic sites matched using the same comparison. The stock rerun
leaves the lead comparison intact. The clean full run exited 1.
After the stock rerun, I applied the final comparison with
`./check.sh compare` to those same outputs. It passed and retained
both Cargo exits of 101. The supplemental match requires the same
case, panic site and missing Rolldown Linux binding. Changing the
panic site or the cause independently rejected the result. The
comparison also checked all three public functions from diagnostic.rs
and every generated export against the recorded controls.

## F5 · Dependency copies

Commit f0afad43b3 refreshed [host/build.lsrk](vendor/host/build.lsrk)
from session/host including host_build_times. A byte comparison with
the publisher passes. The join selects only reachable declarations.
The check also verifies all seven base copies against snapshot 007.

## F6 · Native timeouts

[The runner](oracle/laser_test.py) gives each native test executable
90 seconds, with a 600-second outer limit. Individual audit seeds use
30 and 180 seconds. The runner checks the exact path, a complete entry,
every test status, totals, exit code and top-level success. Invalidated
entries cannot count as passing tests or as mutation failures.
Reintroducing the N1 root loop in an isolated run with a 500 ms
deadline produced an invalidated native-o3 entry, which the runner
rejected.

## Work on the partial rows

The two [reduced discrepancies](repro/) now pass in the main replay.
The receipt reader accepts positional input and rejects duplicate
optional fields. Provenance handles null, booleans, sequence lengths
and duplicate fields. The installed publisher lends typed map entries
to [the K writer](table.lsrk), which emits the declared field order.
Only the original tests derive Deserialize for that table. The three
fixture files have separate K comparisons for script extraction,
filename escaping and individual byte ceilings. The remaining visitor,
plan and fixture work is named in the coverage table.
