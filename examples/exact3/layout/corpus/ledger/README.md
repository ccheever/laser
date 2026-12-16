# Corpus ledger group

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md)
and RUST_TREE pointing at Exact3. Run `./check.sh replay` for the committed
observations alone. The parent [plan](../PLAN.md) defines the exchange
records and source order. The table gives the interface, including planned
entry points. See [coverage](coverage.csv) for what runs today.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| ledger::Outcome (Matched, Unpublished, Differs, Refused, Trapped), Outcome::from_reading | LcOutcome, lc_ledger_from_reading | The scorer borrows one reading, frames or a digest and reason bytes. It retains a difference only for development. |
| ledger::scored | lc_ledger_scored | Compare both verdicts before accepting a development row. Release the digest scratch after comparison. |
| ledger::STRATA, strata | lc_ledger_stratum, lc_ledger_strata | Static labels and seven membership bits per borrowed tree. |
| ledger::shape | lc_shape_key modes 0 and 1 | The caller retains the byte prefix until the variety index is released. |
| ledger::recoverable | lc_ledger_recoverable | The set owner indexes development frames by length and checks the held-out key. |
| ledger::verify, refresh | lc_ledger_verify, lc_ledger_refresh | Own replay counts, match sets and pending writes across both sets. Refresh holds a directory lock from the first floor read through the last publication. |
| representatives::verify | lc_representatives_verify | One declaration index per corpus. Discard each parsed tree after checking its frames, difference and key. Retain failures in row order. |
| reduce::Reduced | LcReduced | A live reduction retains its tree and two frame lists. The witness refers to the original difference. |
| reduce::inspect, one, all | lc_reduce_inspect, lc_reduce_one, lc_reduce_all | Development only. Release losing candidates per batch. Retain the first minimum per key through publication. |
| reduce::verify_clusters | lc_reduce_verify_clusters | Borrow the ledger, cluster bytes, rules, reducer sources and capture header. Release differing seed storage after validation. |
| shape::key | lc_shape_key mode 2 | One depth counter and an output prefix. The caller owns backing storage. |
| binary run, main | lc_main_run, lc_run | K parses the command and selects work. The host supplies argv, I/O and process exit. |

The binary has no public library API. The rows include crate-visible items
and the private command boundary. The original source of the reducer and
shape is part of the stored digest. An adapter must keep those bytes intact.
The Rust test module remains the oracle, including its ignored browser case.
