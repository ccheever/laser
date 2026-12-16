# Contract CLI emit

The experimental K port covers all three assigned source files. The
Rust and TypeScript writers now drive their dependency requests in K.
The module writer was already complete. Keep shipping Rust. The full
suite and performance checks still block adoption.

## Highest evidence rung

| Rung | Files | Brief lines | Scope |
|---|---:|---:|---|
| 0 | 1 | 190 | Three compiler and runner tests with no writer call |
| 1 | 0 | 0 | No build-only rows |
| 2 | 5 | 2362 | Three complete sources, one replayed test file, one partial test file |
| 3 | 0 | 0 | Full integration gate blocked |
| 4 | 0 | 0 | Reserved for the coordinator |
| Total | 6 | 2552 | 1653 source and 899 test lines |

The totals use the brief’s line counts. Rung 2 includes the entire partial test row.
Six rust_shapes cases and eight direct typescript cases have isolated
replays. Two TypeScript subprocess cases use the same declaration input.
The other two check static documentation and source diagnostics. See
[coverage](coverage.csv) and [blockers](BLOCKERS.md) for the line shares
and [the handoff](NOTES.md) for the dependency calls still served by Rust.

## Evidence

The [audit response](AUDIT-RESPONSE.md) covers F1 through F7. I reproduced
the old writer's eight incorrect refusals using the pinned Rust oracle.
K now checks the source result before its arguments and completes the
refusal before any declaration can be written. The ordered byte trie
in [index.lsrk](index.lsrk) replaces sorted-array insertion.

The compiler was 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039, Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1. Native and
Wasm built with Lean and RUST_TREE unset. Each reported 1568 approved
sites and 839 runtime checks. All seven base files match snapshot 006.

The Rust harvest passed 22 tests and regenerated all 90 pinned vectors.
With the 43 diagnostic fixtures that makes 133 whole answers, including
74 refusals. Native and Wasm matched with exact output capacity and
rejected the one-byte shortage. Optimized native, ASan/UBSan and Pilot
each passed 205 tests without fuel exhaustion. The Unicode table, nine
field spellings and one million pairs of generated names matched Rust.

The writer sweep matched all six million calls on one million generated
plans. This includes 24,391 refusals on the default Rust entry and
426,830 on the options entry. Of the latter, 182,920 exercised the
anonymous-record error missed in the prior audit.

The first 196-test run accepted 22 of 150 sampled changes. I added
private boundary checks and reran the entire replay and both mutation
commands on byte-identical libraries, bindings and vectors. The new
tests rejected 147 of 150, including two execution timeouts. See
[the sample](mutation-results.tsv) and [the three equivalent
edits](mutation-survivors.tsv). All 40 directed mutations produced
test failures in the rerun. [Evidence](evidence.json) preserves the
first run under `initial_test_run` and identifies the repeated stages
under `followup`. The original full run is preserved in fea6ec8c6.

The full check exited 1. Stock and adapted Rust each passed 2,295
tests, ignored two and failed the same 116, with no adapter-only
failure. All 21 assigned tests and 19 dependent exact-agent-mcp tests
passed. Both arms used test opt-level 1 for four packages after an
earlier stock stack overflow. The live comparison matched 3,032 results
or batches, including one million editor, parameter and design inputs
apiece. Every control supplying the right answer without a K call was
rejected. See [the paired logs](oracle/suite-output.txt.gz).

The offline repository gate exceeded its 60-second budget during the
first check. Its four commands passed separately with seven budget
categories, 22 regression tests, issue formatting and 2,169 references
in 328 LLP documents. An earlier handoff's npm notifier made an
unrequested registry metadata request outside the lane's allowance.
It installed no packages. This pass disabled the notifier and used
offline mode.

## Cost and decision

Median integrated K/Rust time ratios were 2.17 for Post bindings,
2.36 for Upload and 2.20 for TypeScript. Peak process memory across
the four comparison arms ranged from 8,699,904 to 9,404,416 bytes on
those primary workloads. The additional 4,000-shape case took a median
11.58 ms in the K section and 94.89 ms integrated. The combined peak
for the scale and stress process was 146,128,896 bytes. See [paired
samples](bench.json) and [research](research.md) for intervals,
the Rust baselines and limitations. No primary comparison establishes
parity. Keep shipping Rust pending a separate integrated optimization
pass and independent review.
