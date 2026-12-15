# Game core reads audit

The six assigned paths reached rung 3. Counts use wc -l. The assignment
counts six terminal empty lines in addition to the 1,563 newline characters.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 3, source complete | 1 | 425 |
| 3, tests replayed | 5 | 1,138 |
| 0, 1, 2 or 4 | 0 | 0 |

## Seven checks

1. **Compiler and toolchain.** The full check used 2f0700f0 and Rust 1.100.1.
   All 40 tests passed under optimized native code, sanitizers and Pilot.
   Wasm matched 537 snapshots in 11 batches and 252 clock comparisons.
   The silent findings for game/core concern Pose.
2. **Clean archive.** I exported 9be568c25 with git archive and ran the
   check there on Linux x86-64. Before and after hashes matched. The
   receipt was generated in scratch. I could not execute macOS arm64 here.
3. **Standalone build.** With RUST_TREE unset, native64 and wasm32 each
   approved 193 of 326 Lean sites with 133 residual. The full 170-source
   build approved 5,943 of 10,804 with 4,861 residual per target.
4. **Runtime calls.** The adapter passed 887 active core tests with 19
   ignored by default and 16 Drift tests. The 24 active assigned cases
   matched the original transcript and the other two ran in release.
   The probe rejected early returns from all 27 reads bindings.
5. **Rows and evidence.** The authoritative group ledger counts six
   unique paths. Core generates its parent summary separately. The
   receipt records the compiler pin, binary hash, host, actual Rust
   version, commands, results and vector hashes.
6. **Refusals and limits.** K checks narrow arguments before conversion,
   distinguishes stale and missing rows and preserves a maximum native
   column payload. The same Rust fixture checks both sides. Validation
   precedes cancellation, then capacity checks at each recorder step.
7. **Mutations.** The full check rejected 95 named changes. The separate
   kmutate sweep on all five implementation files rejected 159 of 161
   changes with no timeouts. The two equivalent changes and their reasons
   are in mutation-survivors.tsv. The raw report is mutation-results.tsv.

## Ownership and limitations

K owns the read decisions, observation order, logical storage and mask
growth, duplicate suppression, wake selection, retry and abort. The adapter
retains the Rust frame layout, backing allocations, guard lifetimes and
identity pins. World, resources, store, tree and frame providers remain
separate. Their typed loans and provider errors still come from Rust in
the integrated run. The reads group contains no text parser or serde
decoder. No standalone K game is claimed.

The ordered join handles the remaining shared record layout limit.
The lead owns regeneration of the aggregate ledger. No outstanding
implementation blocker prevents this group from being reviewed.

## Performance

The release rerun missed the 7.68 ms target at 35.04 ms. Rest and
unread met their targets. Earlier runs also missed the rerun target
on stock Rust. The paired benchmark kept all nine counts equal. System
load and the memory measurement change limit comparisons. See
research.md for raw timings, prior failures and memory figures.
