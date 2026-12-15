# Viewport audit response

The independent audit found gaps in the tests. Its 1,120,198 direct
comparisons found no wrong answer in the original K. The three fixes
below extend the oracles and rejection tests. The production changes
concern the three partial files.

## F1 · Paint guards and Boolean constants

The stock publisher builds six small apps in oracle/guards.py. The check
extracts the complete pending-paint script from each page and requires
byte equality with oracle/guards.jsonl. These include a whole pixel ratio,
whole reduced motion, reduced motion compared with true and false, color
compared with dark, and a height threshold. The height case exercises
the size count opposite the pixel ratio case. Both K replay paths compare
the complete output, including validation, default, visibility and reveal.

The audit's M2 changes the ratio default from null to undefined. M10
counts the first non-size input as a size. M12 reverses the Boolean
constant. oracle/recheck.py rebuilds each change separately. Each must
compile and then fail a Wasm assertion.

## F2 · Field lengths

oracle/fields.rs runs the original six Rust field names through
Field::named with the last byte dropped and with an extra s, space, NUL
or invalid byte. It also checks leading space and broken UTF-8 inside a
name. An invalid byte string is rejected before conversion to a Rust str.
oracle/fields.tsv holds all 198 results including the exact names.
oracle/generated.rs now lengthens names during the million-case run
and includes 5,000 repetitions of devicePosture. The Wasm recheck weakens
each of the six exact length tests separately, including M7 on posture.

## F3 · Unsupported comparison operator

The ordinary plan never requests the invalid operator. The test links
the unmodified Rust comparison function and its quoting helpers into a
standalone oracle using the libraries Cargo reports for the publisher.
Opcode Return supplies the Rust rejection. K receives 6, 1006 and 2006
for the same unsupported operation. Both Boolean values exercise the six
supported operators and all three unsupported codes. The replay checks
the status, length and exact diagnostic. M5 admits 6 and must fail.

oracle/comparisons.jsonl also covers escaped strings and decimal output
including signed zero, infinities, NaN and a subnormal. The observable
result of this formatter is text. No NaN payload equality is required.
oracle/comparisons.rs compares a million generated expressions, alternating
numbers, Booleans and strings, plus a separate million valid and malformed
scalar replies. Large checks include a 3 MiB quoted input and the validity
predicate on a 16 MiB input with exact and one-byte-short output space.

## Other audit observations

* M11 wraps cursor subtraction. A sticky negative cursor returns before
  subtraction and a successful write advances by at most the available
  space. See mutation-survivors.tsv.
* The full check prints the repeated fixture result and retains the
  ordered writer calls, two stock page comparisons and five engine frames
  in oracle/repeated-check.json. Browser execution remains outside this
  fixture.
* Every writer operation has a seeded early-success check. The linked
  test also requires all 14 operations the Rust suites exercise. It
  removes each in turn from the observed counts to test the requirement.
  The K-only command replays committed inputs. Generating new Rust
  expectations and testing the Rust adapter require the full command.
* All 19 base files including the evaluator's nested math files are
  checked against the newest snapshot. Snapshot 006 matches and the
  current compiler uses its original number formatter.
* A live Rust plan still supplies external facts and owns the buffers.
  K now follows enclosing node and arm indices, indexes declarations
  after specialization, requests gates in order, and stores and retrieves
  the three encoded replies per pointer derive. See NOTES.md for lifetimes.
  The generic Rust specialization closure edits a live Plan and captures
  host state. The K function parameter accepts a named K function with
  scalar inputs and output. It cannot represent this closure. The
  callback and other remaining host work are listed in coverage.csv.

## Default mutation sample

The default seed tried 40 faults in each of nine production files.
oracle/audit/current contains the first completed samples. Of 360 changes,
340 were refused and 20 survived. The new tests in oracle/audit_limits.lsrk
exercise a cursor at byte zero, a scheme field beside optional and required
pixel density, a repeated arm, invalid arm and sample indices, independent
column lengths and clearing a missing derive. oracle/pressure.py compiles
an additional copy of the tested branch with a child queue budget. It
checks successful insertion with one slot and failure with none, including
any seeded edit in the branch. This models a failed push without inducing
a machine allocation failure. The normal branch is tested unchanged too.

A test draft held a shared view over the next exclusive write. The
unchanged-copy precheck stopped before seeding pointer and wire faults.
The test now borrows for one call. Both sweeps then ran from the beginning.

The three reruns in oracle/audit/current/repeat match all 120 original
fault identities. Across the nine files, 350 changes were refused and the
remaining ten are documented equivalents. No timeouts count as refusals.
Run `python3 -B oracle/samples.py` to check the tables, source lines and
equivalence entries. oracle/audit/*.tsv retains the earlier compiler's
sample for additional rechecks. The separate seed 1879 sample refused
26 of 27. The change at list.lsrk line 111 is equivalent because the
replacement skips the second cursor marker in one step. The full check
keeps its raw survivor flag. The comparison reports the survivor separately
and rejects any unaccounted result.

## Replay results on 335a4d45

The K-only run with an absent Rust tree passed 1,086 tests on native
optimized, ASan/UBSan and Pilot builds. Wasm compared 1,065 writer calls
and 198 names. The separate repeated run passed 12 tests, comparing six
calls and six limits. Capture produced the same selected inputs as the
committed replay. Its single failure was the stock pointer_style budget.
The fixture's two pages matched stock at 18,481 and 286 bytes. Its five
engine frames and ordered calls are in oracle/repeated-check.json.

oracle/audit.json records the private suite of 41 tests on all three
test arms and Wasm, the latter with 1,071 calls and 198 names. Rechecking
both generations of saved survivors tested 60 token positions including
ambiguous tokens on one line. It refused 43 and confirmed 17 documented
equivalents. All ten fresh review changes compiled and failed runtime
assertions. The separate rejection sweep refused 65 changes to error
codes. See oracle/refusal-faults.json. The default sweep, recheck,
rejection sweep and seed 1879 overlap. Their totals are separate.

## Integration and decision

The full command recorded compiler 335a4d4504ee, 799 Lean approvals and
289 residual checks on each target. All 12,964 captured calls agreed.
The linked suites reached all 14 required operations in 54,138 calls.
The explicit viewport-free control passed. Web reported 1,041 passed,
43 failed and 250 ignored. Routes reported 86 passed, 5 failed and
21 ignored. The 43 exact stock reruns and the stock routes suite failed
at the same locations with the same first diagnostics after normalizing
temporary paths. See oracle/comparison.json. The full command exits 1.
These failures prevent rung 3. Matching failures cannot demonstrate
correct behavior beyond the failing assertions. Keep shipping Rust.

The integration branch advanced to 549c1a092f after the full run. It
published snapshot 007 and changed the shared sanitizer and two adapters.
All 19 base files match both 006 and 007. The full run recorded 006.
The new checkout retains the measured sanitizer, shapes bridge and
analysis kernel from b6a8643bd under oracle/vendor. Their hashes are in
vendor/inputs.json. A second K-only run and dependency build on 007
reproduced all five native archives and viewport.wasm byte for byte.
The generated Rust bindings agree after removing the command comment
naming the scratch directory. All 16 staged Rust files match the linked
run exactly. The comparison passed again. The shared web join can use
the lead's current sanitizer. Its integrated behavior is outside this run.

For an additional compatibility check I repeated the K-only path of
oracle/check.py with ../sanitize/sanitize.lsrk substituted for the
measured sanitizer in scratch. All 1,086 tests and 12 fixture and limit
tests passed on each native and Pilot arm. Wasm matched all 1,065 calls
and 198 names. See oracle/live-sanitize.txt. This separate test did
not rebuild Cargo with the newer sanitizer.

The combined repository check exceeded 60 seconds. Its four commands
passed individually on the merged checkout, including 22 budget tests,
the issue check and 2,233 references across 328 LLP documents. See
oracle/failures/audit-merged-gate.txt and audit-merged-parts.txt.
