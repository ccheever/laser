# Response to the timer audit

The review compared revision 549c1a092f on macOS arm64. The new checks
run on Linux x86-64 with the compiler and Rust pins recorded in
[evidence.json](evidence.json). The 390 previous Rust answers are
unchanged. The [fixture](oracle/vectors.tsv) adds 14 rows, six clock
cases and two handoffs. The original narrow K entry points remain
available to other web groups.

## F1. Offsets and carries

[The harvest](oracle/harvest.rs) calls the original wall emitter for both
resources at offsets 2³²−7, 2³²−6, 2³²−2, 2³²−1, 2³², 2³²+1 and 2⁶⁴−7.
The first seven-field row ends exactly at 2³²−1 and the next crosses it.
The final row reaches the largest unsigned 64-bit value. WebAssembly
also checks that adding one more to that row's offset returns the invalid
descriptor status. A generated subset cycles the last eight u32 offsets.
Mutation m08 in [the deliberate edits](oracle/seeds.py) narrows the
addition before widening. It must fail an output assertion.

## F2. Epoch without an action clock

The wall fixture now also runs with `elapsed = 1` in place of
`elapsed = performanceNow()`. The harness checks the epoch read and
the absence of an action clock before harvesting the exact runtime from
the review. A blank plan omits the suffix, while epoch-only plans with
and without a repeating timer require it. Each runs with development off
and on. The deliberate m13 edit drops this branch and must fail replay.

## F3. Enabled timers and adapter substitutions

Each of the [million generated iterations](oracle/generated.rs) checks
a disabled clock and an enabled one. Five compiled plans in two modes
exercise keys, repeating and one-shot timers, frames and wall clocks
with and without action timing. Each plan and mode must both succeed
and refuse. The generator varies the order and contents of hooks,
delivery and handoff. It compares both preflight and final output with
Rust, including diagnostic bytes. The enabled calls produced 631,321
successes and 368,679 refusals.

[The probe](oracle/bypass.rs) observes the specific expected K export
after the call in a test-only copy of the generated Rust binding.
Returning early fails the equality and call checks in all 15 entries.
Returning the original Rust answer satisfies equality but fails the
call check in all 15. The normal adapter satisfies both. Package tests
link the original uninstrumented binding.

## F4. Host linker and clean checkout

The check takes the compiler, trees and build directories from its
environment. It replays Wasm before native linking. On macOS it probes
Clang with lld. If that link fails, the native test uses Clang's default
linker with the remaining arguments unchanged, including sanitizer
flags. The probe error and linker choice are recorded. I tested the
driver with a sanitized C program on Linux. The original macOS 27 SDK
failure remains unverified on that host. A native failure still fails
the check.

All 412 tests completed on optimized native, ASan/UBSan and Pilot with
no entry errors or exhausted fuel. Wasm matched the same answers and
passed 96 misuse checks. A second run in a clean archive with no Rust
tree, no prior build cache and a symlinked target directory produced
identical native and Wasm binaries. The runner resolves TMPDIR before
creating fixtures as requested in the lead notes.

## F5. Host values at 2³²

The [pre-fix run](oracle/failures/wide-before.txt) reproduced the 16 row
panics and one handoff panic at 2³², plus a handoff panic at usize::MAX.
The forwarded values now travel as two u32 words. K reconstructs the
number, checks projected addition and writes unsigned decimal digits.
The [wide_values test](oracle/generated.rs) now matches the Rust answers
in all 35 comparisons. The earlier signedness survivor in the decimal
writer is no longer equivalent with the expanded input domain.

This change covers numeric values. Actual slice lengths and positions
are still u32 under the porting convention. A single input or output
above 4 GiB cannot cross that ABI. I did not allocate a multi-gigabyte
test string.

## F6. Direct dependencies and coverage

[Coverage](coverage.csv) lists the direct text and number dependencies.
The vendored number module imports fields for other functions, so the
file remains in the build tree. All three match snapshot 007 byte for
byte. No Rust body moved into the adapter.

The three source rows remain complete at rung 2. The root-repeat test
is replayed. Two traces in web/tests/clock.rs call only the core
runner, and two tests exercise local byte and line budgets. None of
those four enters an assigned timer body. The file remains at rung 0
under the every-case rule.

## Other mutation sites

The first clock sweep found three more changes the vectors accepted.
The [clock limit tests](oracle/clock_limits.lsrk) check short and
exact-fit arenas for copying an ordinary byte and replacing the release
hook. The scratch builder also takes the actual private helper body
from the candidate under test and makes its template an input, so a
missing or doubled reduction anchor must fail. The production functions
still run every clock vector unchanged. The repeat sweep refused all 40
edits, including the three new cases.

The wall sweep caught 39 of 40 edits after adding a malformed end
position just inside the final field name and a valid position exactly
at its end. The writer sweep caught 37 of 40. The four remaining edits
are equivalent for the reasons in [the table](mutation-survivors.tsv).
The turn work source and its 36 vectors were unchanged. The full check
verified both digests and kept [the previous sweep](oracle/turn-sweep.json)
with its compiler pin. That sweep caught 30 of 30 edits.

## Full run and reruns

The full check ran the Rust comparisons and all linked tests. It
returned nonzero when it collected the initial clock sweep failure
after integration. [The evidence](evidence.json) retains that failure
under `reruns` and includes the successful focused sweeps, deliberate
mutations and clean K replay. The implemented K, harvested answers and
linked binaries remained unchanged during these test additions.

All 11 assigned Rust tests passed. The complete web suite returned
1,033 passes, 51 failures and 250 ignored tests across 88 targets. The
routes dependent returned 85 passes, six failures and 21 ignored tests.
The web bundle test cited in the lead notes passed. The failing names
match the previous run and the stock failures described in
[the study](research.md). Both packages exited 101, so no row advances
to rung 3.
