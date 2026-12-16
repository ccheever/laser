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
The incoming ledger already marked src/rust.rs complete at rung 2.
It now uses all five published modules in the live adapter. This scope
includes the decisions in the emitter file. The file reader, loader,
module records and lowerer are other groups' producers. Their opaque
objects still live in Rust. The K source graph and table own the
ordered IDs the adapter passes to the lowerer. See [the handoff](NOTES.md).

All six rust_shapes cases have replays. Of twelve TypeScript cases,
eight writer cases have isolated vectors, one checks both static
documents and one checks the ordered compiler refusal. Both CLI
cases exercise the writer but still use Rust for arguments, --check,
publication and build. That file remains partial. The three cases in
typescript_refusals.rs still need the compiler and runner. No row was
raised. See [coverage](coverage.csv) and [blockers](BLOCKERS.md).

## Evidence

The [audit response](AUDIT-RESPONSE.md) covers F1 through F7. I reproduced
the old writer's eight incorrect refusals using the pinned Rust oracle.
K now checks the source result before its arguments and completes the
refusal before any declaration can be written. The ordered byte trie
in [index.lsrk](index.lsrk) replaces sorted-array insertion.

The compiler was 3214567e49a7c269f30b969994aa3e2fde1541a2, Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1. Native and
Wasm built with Lean and RUST_TREE unset. Each reported 1,705 approved
sites and 921 runtime checks. All seven base files match snapshot 007.

The Rust harvest passed 22 tests and regenerated all 90 pinned vectors.
With the 43 diagnostic fixtures that makes 133 whole answers, including
74 refusals. Native and Wasm matched with exact output capacity and
rejected the one-byte shortage. Optimized native, ASan/UBSan and Pilot
each passed 211 tests without fuel exhaustion. The Unicode table, nine
field spellings and one million pairs of generated names matched Rust.
The [driver model](oracle/driver.rs) matched one million generated
histories, overlays, graph leases and batches. Wasm also checked each
new export with distinct field IDs.

The writer sweep matched all six million calls on one million generated
plans. This includes 24,391 refusals on the default Rust entry and
426,830 on the options entry. Of the latter, 182,920 exercised the
anonymous-record error missed in the prior audit.

Only driver.lsrk changed among the K implementations. The first
sweep accepted a change to the first module boundary. After adding
a wrong-operation test at every position, all ten sampled changes
were rejected without timeouts. Two directed changes first produced
compiler errors. Revised seeds compile and expose the faults. All
nine directed changes now fail tests. The new command uses laser
test because the imported arenas preclude a custom Wasm stack.

[Trials](mutation-results.tsv) and [pins](mutation-pins.json) keep
150 previous samples on 335a4d45 separately. That run rejected 147,
including two execution timeouts, with [three equivalent changes](mutation-survivors.tsv).
The earlier 40 directed checks are recorded in a584276d15.
The current [evidence](evidence.json) counts only the fresh sweep.

The full check exited 1. Stock and adapted Rust each passed 2,295
tests, ignored two and failed the same 116, with no adapter-only
failure. All 21 assigned tests and 19 dependent exact-agent-mcp tests
passed. Both arms used test opt-level 1 for four packages after an
earlier stock stack overflow. The supplementary Rust test initially failed
to compile with E0597 because the timer case returned references to
local errors. I returned owned diagnostics. The next trace caught an
invalid design fixture that stopped both loaders before the success
path. I retained that refusal and separated the success case.

I reran the two supplementary tests after those harness-only edits.
All 3,038 results or batches matched, including one million editor,
parameter and design inputs apiece. Each skipped call and each changed
answer was rejected. The [archive](oracle/suite-output.txt.gz) and
[evidence](evidence.json) include the initial failures, the unchanged
suite logs and the supplementary reruns.

Three attempts at the offline repository gate exceeded the 60-second
budget at LLP validation. Its four commands passed separately with
seven budget categories, 22 regression tests, issue formatting and
2,288 references in 337 LLP documents. An earlier handoff's npm notifier made an
unrequested registry metadata request outside the lane's allowance.
It installed no packages. This pass disabled the notifier and used
offline mode.

## Cost and decision

Median integrated K/Rust time ratios were 1.91 for Post bindings,
2.35 for Upload, 2.03 for TypeScript and 1.10 for the unknown timers.
The last interval was 0.88–1.41. The other three clearly regress.
Peak process memory across comparison arms ranged from 8,601,600 to
9,912,320 bytes on those workloads. The 4,000-shape case took a median
7.50 ms in the K section and 50.05 ms integrated. The combined peak
for the scale and stress process was 146,554,880 bytes. See [paired
samples](bench.json) and [research](research.md) for uncertainty and
limitations. Keep shipping Rust pending integrated optimization and
independent review. The lane brief excludes additional reviewers.
