# Corpus ledger group

Run `./check.sh` here with the tools in [PORTING](../../../PORTING.md)
and RUST_TREE pointing at the pinned Exact3 checkout. The driver uses
locked offline Cargo and builds in CARGO_TARGET_DIR. It compares a fresh
Rust recording with [the vectors](oracle/cases.jsonl.xz), runs the
three test backends, checks Lean and Wasm, compares generated inputs,
injects faults and runs the Rust suites through a disposable overlay.
[evidence.json](evidence.json) records the results. The integration step
checks agreement with stock, including failures. Check `rung3_passed`
and both exit codes before drawing conclusions about the suite.

Use `./check.sh replay` for the committed observations without a Rust tree,
`./check.sh integration` for the connected suites and `./check.sh bench`
for five pairs of strata scans. For an edit, run
`./check.sh quick ledger_batch` to exercise the module tests and a
smaller differential. The other stems are `shape`, `witness_context` and
`representative_rows`. This development run does not update evidence.

After changing a module or its test inputs, use
`./oracle/sweep.sh ledger_batch` with that stem. It checks up to 40
mutations with two workers. An exit status of one requires review of
the results in oracle/sweeps. See [the equivalences](mutation-survivors.tsv).
The default check verifies the inputs of the recorded sweeps.
The older two-fault samples are historical, with their original pin
and reconstructed baseline hashes in oracle/mutation-sample.json.

[Coverage](coverage.csv) lists only this group's six Rust paths.

The binary has no public library API. The following table covers the
crate-visible items and the private command boundary.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| ledger::Outcome, Outcome::from_reading | LcOutcome, lc_ledger_from_reading, lc_ledger_index, lc_ledger_row | One reading arena per call. Match, unpublished, difference, refusal and trap have distinct tags. Only development retains a first difference. |
| ledger::scored | lc_ledger_scored, lc_ledger_hook | Compare both verdicts. The masked test projects pieces onto one reserved zero rectangle without overwriting the development input. |
| ledger::STRATA, strata | lc_ledger_stratum, lc_ledger_strata | Static labels and seven membership bits per borrowed tree. |
| ledger::shape | lc_shape_key modes 0 and 1 | The caller retains the byte prefix until the variety index is released. |
| ledger::recoverable | lc_ledger_recoverable | One development capture index per corpus. Match held-out digests only against frames with the requested node count. |
| ledger::verify, refresh | lc_ledger_accept, lc_ledger_observe, lc_ledger_summary, lc_ledger_finish, lc_ledger_members, lc_ledger_verify, lc_ledger_notice, lc_ledger_refresh | K appends observation spans and checks counts, admission and match sets. Live and stored matches are ordered prefixes in borrowed seed buffers. K controls read and write order, diagnostic rollback, formatting and temporary extensions. Refresh holds a directory lock from the first floor read through the last publication. |
| representatives::verify | lc_representatives_declarations, lc_representatives_parse, lc_representatives_next, lc_representatives_seed, lc_representatives_frames, lc_representatives_verify, lc_representatives_reply | One declaration index per corpus. K advances the line cursor and renders refusal messages. Discard each parse draft after comparing frames, difference and key. Retain failures in row order. |
| reduce::Reduced | LcReduced, LcWitness, lc_reduce_target | K resolves persistent IDs and parent displays with a stack, then stores change values. The host backs the live tree and frame lists. |
| reduce::inspect, one, all | lc_reduce_inspect, lc_reduce_one, lc_reduce_all, lc_reduce_session | K selects a development seed, orders edits and batches, checks witnesses and groups by full key. Rust retains the live handles and the reduced documents through publication. |
| reduce::verify_clusters | lc_reduce_binding, lc_reduce_verify_clusters | Borrow ledger, cluster, rules, reducer sources and capture header. Release differing seed storage after validation. |
| shape::key | lc_shape_key mode 2 | One depth counter and an output prefix. The caller owns backing storage. |
| binary run, main | lc_main_run, lc_run, lc_main_status | K parses the command, selects work and chooses exit status. Rust supplies argv, calls siblings, prints and exits. |

## Boundaries and size

See [NOTES](NOTES.md) for missing shared operations and [research](research.md)
for the remaining Rust work. The group loads the lead's declarations
and owners in place. The original source of the reducer and shape is
part of the stored digest. The adapter saves those bytes in scratch before
installing any forwarding bodies. Rust tests keep their original bodies.

Production K has 2,370 physical lines across 24 files. The 15 Rust
forwarding and transport fragments have 1,404 lines. Assembly borrows
784 more lines from geometry, generator and styles. Other Rust probes
and recorders have 1,477 lines. The driver has 935 Python lines, 973 K
test lines and 71 shell lines including the reproduction scripts. Four
K reproductions add 43 lines. Counts include blanks and exclude generated
bindings, the other groups' overlays and standalone data files. Only
the Rust paths in coverage.csv count toward coverage.

## Reproductions

Run the scripts from this directory. The ledger case tests the pinned
digest length and fails against the current shared constructor. The
representatives case reproduces the Wasm arena export refusal. The
reducer and test cases demonstrate the session transitions when the
transport cannot start or announce readiness.

```sh
./repro/check.sh ledger
./repro/check.sh reduce
./repro/check.sh representatives
./repro/check.sh reduce_tests
```

After a full or integration run, use `./repro/browser.sh` with the
same LC_GATE_SLOT to run only the original ignored browser test.
The K session reproduction cannot supply the live geometry it needs.
See [the handoff](REPORT.md) for the actual test failures.
