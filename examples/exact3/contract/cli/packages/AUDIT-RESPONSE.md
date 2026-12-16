# Contract CLI packages audit response

The independent review of 31a620780c confirmed the two complete
rung 2 rows, declaration/json.rs and declaration/permissions.rs.
It found no different answers in over 15 million inputs. Those are
the reviewer's results. The local runs are listed separately in
[evidence.json](evidence.json) and [REPORT.md](REPORT.md).

## G1. Full rerun

The review stopped at 33 minutes on Darwin arm64. Its missing stages
were Wasm, the mutation sweep and the integrated suites. The Linux
check uses the environment's Laser, rustc, Cargo and Rust tree. The
first clean rerun reached all four Wasm groups. I stopped its first
permissions sweep because two edits caused infinite loops. No result
from that interrupted sweep is retained. The first three comparisons
also had differing CPU-budget test outcomes outside this group.
[Earlier attempts](oracle/audit-attempts.json) retain the names and
timing output. The default check now finishes differential work
before starting either Cargo arm. The isolated timing probe produced
both outcomes on one unchanged executable. The controlled Linux run
used the same two CPUs for both suites. The final gate compares
every named stock and adapted outcome and requires a complete trace
of the 16 packages.rs cases. Matched stock failures still preclude
rung 3.

The controlled run from a clean Linux checkout at 078439e9a0 took
13 minutes 16 seconds and exited 0 with no failed steps. Both arms
had 2,274 passes, 117 failures and four ignored in Contract. All 19
dependent tests passed in each. The 764 K tests also passed without
a Rust checkout on native, ASan/UBSan, Pilot and Wasm.

## G2. Replay and generated checks

I reran J3, J4 and P2 against the old replay and observed all three
pass. The new vectors come from the original Rust functions.

| Edit | New check |
|---|---|
| J3 removes the closing bracket test in is_json | test_cli_json_68 rejects `option<json<x>a`. The next case accepts `option<json<x>>`. |
| J4 removes the closing bracket test in json_holds | test_cli_json_71 rejects the malformed nested option with a trailing backtick inside the outer brackets. The next case accepts the closed inner option. |
| P2 omits target ordering | test_cli_perm_15 places a z cycle before an a cycle. Rust reports the a cycle first. The next case reverses their input order. |
| P5 skips map ordering | test_cli_perm_compacted_targets checks the stored map and targets after decoding duplicate keys. Two raw inputs also reverse escaped and literal spellings of the same key. |

The JSON vectors include neighboring lengths. Raw permission vectors
also exercise last-key wins, competing cycles and a target with no
cycle before one with a cycle. The private checks cover header
initialization, exact and short reservations, and exact and short
output. The original cases that refused J1, J2, J5, J6, P1, P3, P4
and P6 remain in the replay.

The updated kmutate runs use two workers and a maximum of 40 edits
per file. Both stages must pass on the unchanged tree. Wasm runs
the fixed replay first. For the tiny permission cases it also checks
that a root walk terminates within 65,536 iterations. This check
refused both looping edits. It is absent from the deployed source
and the native comparison. Timeouts earn no refusal credit.

Surviving mutations get a native release build and fresh comparison
against Rust. JSON first runs the additional 100,000 predicates. The
million-round generator records two RNG states per round. The fault
harness regenerates the same types or permission graphs, computes
the Rust answer and calls the changed K library. The check stops on
the first difference. I separately linked the native J3 and P2
mutants and observed refusals in the predicate stage and on grammar
input 5140 respectively. The stored hashes cover the joined K, replay
inputs, dependencies, pin, runner and generated workload. Unchanged
earlier replays keep their original commands and scope.

## G3. Duplicate targets

The target collection appends occurrences. Before the walk,
`cli_m_order` in [modules/json.lsrk](../modules/json.lsrk) stably
sorts them and writes the distinct count back to the row. The walk
uses that updated length. The compaction test checks both an input
object with a repeated key and the distinct target table across
objects. Both must contain exactly a and z in that order. Leading
nulls also catch using the byte cursor as the row count.

## Limits and remaining rows

The per-loan length is still u32. No 4 GiB loan was tested. The
capture store now holds 64-bit attempt tokens. Rust's test counter
and K cross 2^32 on failures followed by a retry and cache hit.
A stale low-word reply is rejected. Rust still retains Arc leases
and performs filesystem calls. That row stays partial. The remaining
ownership and test gaps are recorded in [coverage.csv](coverage.csv).
The base check compares all 20 files with the latest snapshot. These
ABIs contain no floating-point parameters.

## Reviewed sweeps

| File | Possible edits | Sampled | Refused by fixed replay | Compared on generated inputs | Equivalent |
|---|---:|---:|---:|---:|---:|
| json_types.lsrk | 213 | 40 | 33 | 7 | 7 |
| permissions.lsrk | 106 | 40 | 40 | 0 | 0 |
| store.lsrk | 48 | 40 | 38 | 2 | 2 |

All nine survivors in these three files passed their generated
checks. [mutation-survivors.tsv](mutation-survivors.tsv) records
the equivalences, including the extra scan to the payload cursor.
No timeout is included. The table covers the code directly involved
in G2. Full sampling results, including the separate capture change,
are in [oracle/mutations.json](oracle/mutations.json).
