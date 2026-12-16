# Viewport audit response, round 2

## F1 · Pointer comparisons

The Rust publisher builds eight more paint guards. Equality and
inequality against fine, coarse, none and other cover truth masks 0–7.
The Fine sample occupies bit 0, Coarse bit 1 and None bit 2. Whole-script
comparisons include the two cases with no script. See oracle/guards.py,
oracle/guards.jsonl and the pointer_guards entry in evidence.json.

Both `./check.sh` and `./check.sh k` build each of the auditor's wrong
programs separately. oracle/pointer_guards.py requires a clean control
and an exact set of output mismatches from the Wasm runner.

| Mutation | Masks that reject it |
|---|---|
| A3, omit None from the direct mask | 4, 6 |
| B1, use the direct mask in the complement branch | 1, 3, 5, 7 |
| B2, omit None from the complement | 1, 3 |

## F2 · Clean check and stock controls

The differential now runs the entire stock web suite alongside the
linked experiment in separate Cargo targets. The same viewport selection
runs in stock and capture. Routes runs on both. oracle/compare.py checks
the actual test names, failure counts, panic sites and first diagnostic
lines. The check keeps Cargo exits and logs for matching failures.
A build error, missing tests, different failures, or a failed comparison
still stops the gate. The ignored control and repeated fixture must pass.

The bypass driver derives the operation set from the K dispatch. At each
of 22 writers and the name lookup an early return must fail. A separate
build marks the K result and confirms it reaches the caller. Replacing
only that answer by the recorded Rust value must fail for the same
entry. All 23 skips and 23 substitutions were detected. These controls
cover the public writer boundary. The nine shared plan and walk probes
have skip tests. They do not certify all private callbacks in the three
partial sources.

## E1 · macOS SDK

check.sh respects an existing SDKROOT. Otherwise it queries pkgutil
for the installed Command Line Tools 26.5 SDK on Darwin. If no suitable
receipt exists it uses the local default. The diagnostic for an
unrecognised arm64e.x1 target explains how to select a compatible SDK.

## F3 · Private dependencies

The sanitizer, plan analysis viewport reader, evaluator and windows
code now match the integration sources. After the first clean run
started, integration advanced again. The harness now reads the shapes
and timer writers and their Rust adapters directly from the owning
groups. This removes 19 private copies. oracle/snapshot.py verifies
the remaining 45 entries, including two local order files by digest. Both
check modes also compare the seven base and twelve libm files byte for
byte with the newest snapshot (007 here). The lead's shared types,
plan view, walk and version ordering still come from the checkout.

## Field size and memory

A segmented ABI carries user text over multiple calls. See NOTES.md
for the draft and sanitizer state. The Rust adapter no longer passes
oversize topology fields as a single slice. Its contiguous growth
saturates at u32::MAX. A new driver forces seven-byte pieces on all
244 retained topology calls and compares six large cases to the flat
writer, including placeholder bytes, multibyte characters, script
endings and quotes. The growth tests exercise the transition past
2 GiB and the last representable capacity without allocating 4 GiB.
No physical 4 GiB allocation, allocator failure or browser playback was
tested. The host still needs room for the input and finished String.

## Independent mutations and updated checks

The seed-1 sweep covered topology.lsrk, viewport_parts.lsrk and
viewport_bake.lsrk. Initially 110 changes were rejected and ten survived.
The new tests cover the accessibility sample, raw script characters,
nonzero Boolean constants, failure propagation, empty end spans, malformed
comparison records, inconsistent output lengths and rejected code ranges.
See oracle/round2_regressions.lsrk and oracle/audit/round2/initial.

The final sweep rejected 118 of 120 with zero timeouts. The two survivors
at viewport_parts.lsrk lines 12 and 63 test for zero on paths where a
successful result has emitted at least two quotes or a nonempty input
and operator. Both are explained in mutation-survivors.tsv. All nine
seed-1879 samples and all 14 individual error-code changes were rejected.
The other eleven implementation files retain their historical results
under their own compiler pins. peers.lsrk has only imports.

Both clean checkouts ran the complete Rust comparison. The initial
checkout 144e2ca9f8 recorded 44 stock and 43 linked failures. Only the
stock mechanism matrix failed for navigation-listener+design-mode.
The gate returned 1 and the full evidence is under
oracle/audit/round2/initial. The same test passed on both sides at
1cdc9bec90. Keep the earlier discrepancy open as an intermittent result.

The refreshed Rust-free run replayed 1,110 tests plus 12 fixture checks
on optimized native, ASan/UBSan and Pilot. Wasm replayed 1,073 vectors
and 198 names. The boundary recheck also ran the six repeated inputs
and 59 private checks. The compiler reported 1,010 approved sites and
415 residual checks on each target, up from 946 and 403 before the new
functions. The independent release test compared one million generated
graphs and caught both a skip and a stock answer replacement.

## Final result at 1cdc9bec90

The clean detached check and the separate comparison both exited 0.
They used compiler 3214567e, Rust fa6a2bcc, rustc 1.100.1 and the macOS
26.5 SDK. The Cargo targets were warm. This does not measure the time
needed for an empty Cargo cache. The final run took about 40 minutes.

| Suite | Passed | Failed | Ignored | Difference from stock |
|---|---:|---:|---:|---|
| Web | 1,041 | 43 | 250 | None |
| Routes | 86 | 5 | 21 | None |
| Viewport capture | 28 | 1 | 1 | None |

The 12,964 captured calls selected the same 910 records. The bypass
made 54,182 writer calls over the 14 required operations. The ignored
control passed explicitly. The two pages and five engine frames matched.
The browser needs playwright-core. The differential result leaves
topology complete at rung 2, three sources partial there and three test
rows replayed. No test suite failure was waived for promotion.

# Earlier audit on 335a4d45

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
