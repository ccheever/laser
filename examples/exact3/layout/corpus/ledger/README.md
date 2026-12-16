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

Use `./check.sh replay` for the committed observations alone,
`./check.sh integration` for the connected suites and `./check.sh bench`
for five pairs of strata scans. `./oracle/sweep.sh outcome` samples two
faults in outcome.lsrk. Additional stems select additional files.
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
| ledger::verify, refresh | lc_ledger_accept, lc_ledger_summary, lc_ledger_finish, lc_ledger_verify, lc_ledger_refresh | K checks counts, admission and match sets, then sequences pending reads and writes. Refresh holds a directory lock from the first floor read through the last publication. |
| representatives::verify | lc_representatives_declarations, lc_representatives_parse, lc_representatives_verify, lc_representatives_reply | One declaration index per corpus. Discard each parse draft after comparing frames, difference and key. Retain failures in row order. |
| reduce::Reduced | LcReduced, LcWitness | K retains candidate IDs and change values. The host backs the live tree and frame lists. |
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

Production K is 2,057 lines across 21 files. Scaffolding is counted
separately. The 15 local Rust forwarding and transport fragments have
1,252 lines. Assembly borrows 784 more lines from geometry, generator
and styles. Other Rust probes and recorders have 1,156 lines. The driver
has 754 Python lines, 607 K test lines and 38 shell lines. These are
physical lines including blanks, excluding generated bindings, the
other groups' overlays and data. None count toward the ported total.
