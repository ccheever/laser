# Response to the independent bindings audit

## Earlier findings on Update 6

The audit confirmed the evaluator against Rust. Three faulty versions
also passed. On the refreshed evaluator I reproduced M1, M3 and M7
against the original Wasm suite. Each passed all 4,954 calls.

| Finding | Regression test and change |
|---|---|
| F1 · M1 | [Constant probes](oracle/constants.rs) unwrap Some(5), None and Unit. The [generator](oracle/generated.rs) also pairs Some with Unwrap at one and two levels. |
| F2 · M3 | The Rust compiler supplies empty and one-byte literals and both empty and nonempty delimiters for splitting abc. The generated reader loads a real empty string from its plan. [Private tests](oracle/private.lsrk) also check truncated and oversized wire spans. |
| F3 · M7 | Compile lists of 125, 126 and 400 copies of 0.5. The [native harvest](oracle/stage.py) calls the actual doubling adapter and compares returned values with Rust. The [K replay](oracle/replay.py) and [Wasm runner](oracle/wasm.mjs) lend 256 step words, one word short of the Rust instruction count times two, and exactly enough. The other loans stay large to isolate lowering. |
| F4 | Replaced callback, expressions, lib, traps, types, value and wire with the [pinned provider files](oracle/vendor.json). The [inventory](oracle/inventory.py) hashes each copy and checks base files against the newest snapshot. |
| F5 · M13 | The private row tests compare ab to cd and ab to ab through a borrowed key. The main replay continues comparing full dynamic output slices. |
| F6 | [check.py](oracle/check.py) runs the unmodified module and the [audit faults](oracle/faults.py) with both Rust corpora and both private suites on Wasm. M1, M3 and M7 must also fail laser test. The original seeded faults and export bypass checks remain. |

The dirty memo test observes slot zero after the call (M5). A length
of 4,294,967,278 starting at 24 distinguishes the wrapping guard (M10)
on malformed metadata. Two more programs first load and pop Unit,
then read it again through 62 or 63 initializers (M12). Treating Unit
as final would incorrectly admit the second program at depth 64.

## Rerun

The first reharvest on 335a4d45 passed 951 tests on native O3,
ASan/UBSan and Pilot. All 14 audit faults were refused by Wasm.
M1, M3 and M7 also failed the generated laser test suite. The
[queries](oracle/queries.json) contain 42 constant cases including
3 versus 2 for the split expressions, 5 versus refusal for Unwrap,
and list lengths 125, 126 and 400 (256, 258 and 806 step words).
Both the original Rust and the linked adapter returned Unit for the
62-initializer chain and None for 63.

The follow-up version set increased the [replay](differential.json)
to 984 tests, 244 byte results and 3,251 query rows. All 14 audit faults,
46 other mutations and 29 export bypasses were refused. The integrated
[provider trial](combined.json) passed 22 derive calls into the new K
set. The full bindings source stays partial because Rust still discovers
dependencies and publishes first-use definitions and retained views.

## Initial 14 mutation sweeps

Each of the 14 implementation files has [40 seeded edits](oracle/audits).
The 11 updated sweeps used 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039.
The compiler team's Update 6 exception keeps the unchanged answer,
print and visits sweeps from 9d7587d8ff26367b49c573e7b913cfbdd79e2d64.
I reran every survivor on the new compiler.

The sweeps initially refused 527 of 560 edits with zero timeouts. Seven
row edits exposed missing cases. The [private row probe](oracle/private.lsrk)
now covers a second region at the root, child and other parent, same
and different arms, a nested child, an absent and out-of-range parent,
a nested container and its node class. These edits all fail now.

Splitting repeated operators on a line and deduplicating edits gave
36 [rechecks](oracle/recheck.json) from the 33 surviving rows. On
Update 6, 24 failed and the 12 accepted positions match the
[equivalence ledger](mutation-survivors.tsv) exactly. No timeout or
build failure counted as an explanation. The replay at 22cbb8c2f4
passed with RUST_TREE and LANE_ROOT unset. It includes these last row
checks, also run by [the separate limits suite](limits.json). The
production source hash is unchanged from the full linked run.

## Five additional implementations

The retained [sweeps](oracle/audits) include exclusions, rowplan,
writers, membership and parts. Each used 40 edits, one job and the
Update 6 compiler 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039.
Together these five had 185 refusals, 14 survivors and one timeout.
Disabling the sticky decoder error on writers.lsrk line 20 can leave
a truncated instruction without forward progress. The process reached
120 seconds. The timeout stays separate from a detected fault.

At 7e30514cf9, 712 of 760 edits were refused and 47 survived
the original sweeps. The current [recheck](oracle/recheck.json)
resolves ambiguous operator locations. An empty range at the end
of the buffer is valid. The raw writer test distinguishes it from
an offset past the end. [Append refusal tests](oracle/allocation.py)
copy the frame helpers and change only their append providers. This
makes all four missed refusal paths deterministic without exhausting
the allocator. The ordinary suite still exercises the original helpers.

The Update 7 [replay](replay.json) and [boundary run](limits.json)
require a complete version 2 report, exact test names including private
ones, zero entry errors, successful exit and successful test outcomes.
The deliberate M1, M3 and M7 faults require a completed entry with
actual failed tests. A compiler rejection or timeout cannot pass that
check. The [proof reader](proof-bits.json) also compares every accepted
payload bit across a million inputs per entry point.

At 7e30514cf9 the recheck refused 36 of 51 distinct edits. The 15
survivors match the ledger. Three additions cover the early return on
an equal route name and the minimum lengths of two quoted strings.
The [initial sweeps](oracle/audits) stay pinned to their original
compilers under the exception for unchanged files.

## Constant arithmetic correction on Update 7

The [failure at input 5,570](oracle/nan-failure.txt) was an addition
with a negative NaN. K produced 0x7ff8000000000000. Rust produced
0xfffc224d919a8a2d. The old NaN-class comparison concealed this
difference. The harness now checks the complete wire bytes. The
new K frame loop intercepts arithmetic on NaN operands, including
inside map callbacks. The vendored evaluator remains unchanged.

The additional 27 Rust vectors include the failing example. A separate
405-pair comparison covers all ordered pairs of nine values for add,
subtract, multiply, divide and remainder. Four new injected faults
discard either payload or skip quieting either signaling operand.

Only constants.lsrk changed after the first recheck. Its replacement
[sweep](oracle/audits/constants.tsv) and [repeat](oracle/constant-after.tsv)
used 3214567e49a7c269f30b969994aa3e2fde1541a2 with one job and a
120-second limit. The new [scratch checks](oracle/constant_limits.lsrk)
raised detections from 32 to 38 on the same 40 edits. The two
equivalent edits affect a successful result range and a cached end.
The previous constants sweep remains available at 7e30514cf9.

The 19 initial files in oracle/audits now sum to 710 refusals, 49
survivors and one timeout. Substituting the repeated constants sweep
gives 716 refusals, 43 survivors and one timeout. Rechecking all 49
initial survivors covered 53 distinct operator locations. The current
[recheck](oracle/recheck.json) caught 42. The remaining 11 match
[the ledger](mutation-survivors.tsv) exactly. Three unchanged files
retain the original 9d7587d8 results, 15 retain 335a4d45 and constants
uses 3214567e. No timeout counts as a refusal.

## Shared JSON and active walk on Update 7

Only the two new K sources required new sweeps. Each used one job,
40 edits and the 120-second limit on 3214567e. The [symbol reader](oracle/audits/symbols.tsv)
refused 36 edits and the [membership reader](oracle/audits/observe.tsv)
refused 30. The additional [membership tests](oracle/observe_limits.lsrk)
exercise short scratch, invalid ranges, owner bounds and propagated
walk failures. The isolated recheck caught three of the four original
symbol survivors and nine of the ten membership survivors. The last
two affect an unreachable return and the impossible zero-length
success of the shared handler writer.

Across 21 files the initial sweeps now record 776 refusals, 63
survivors and one timeout in 840 edits. Using the later constants
run gives 782 refusals, 57 survivors and the same timeout. Three
files retain 9d7587d8, 15 retain 335a4d45 and three use 3214567e.
Replaying each distinct operator position behind the 63 initial
survivors gave 54 refusals in 67 attempts. The other 13 match
[the ledger](mutation-survivors.tsv) by file, line and replacement.
The writer timeout remains unresolved.
