# Hourly replay handoff

Experimental at Exact3 fa6a2bcc and Laser 3214567e. Shipping Rust stays.
The last local integration merge was 31a620780c. There is no independent
review because this lane prohibits it.

| Rung | Files | Pinned lines | Scope |
|---|---:|---:|---|
| 0 | 1 | 928 | replay_tests.rs reaches K in 10 of 11 cases |
| 1 | 0 | 0 | |
| 2 | 4 | 1,666 | Three partial source files and hourly_timings.rs replayed |
| 3 | 0 | 0 | No dependent |
| 4 | 0 | 0 | Coordinator only |

The [ledger](coverage.csv) covers all five files. Partial credit refers
only to the exercised subsets. The [evidence](evidence.json) combines
the actual group check stages run separately in scratch. The benchmark
ran via bash check.sh bench. The whole parent driver did not pass.

* Lean native and wasm32 each approved 1,384 sites with 995 residual.
  The 88 distinct schedule/location calls plus 97 independent examples
  passed on O3, ASan/UBSan and Pilot. Wasm matched 175 observations
  and 97 examples. Seven vendor files match snapshot 007.
* Stock and adapted tests passed 39/39 each. Capture passed 41/41,
  including two probes, and one separate Rust example generator passed.
  The [runtime log](oracle/calls.tsv) shows K calls in 38 of 39 cases.
  A boundary contract passed. All 25 disabled bindings were detected.
  The K policy overlay passed 5/5 and rejected disabling bounds.
* One million generated inputs per entry passed for six native entries,
  plus 38,779 invalid UTF-8 probes in both JSON readers. Twelve named
  faults were rejected. Of 95 kmutate samples, 79 were caught directly,
  14 on expanded checks and [two were equivalent](mutation-survivors.tsv).
* Schedule, policy and replay passed the three-arm join probe for 89
  records and 503 fields. The full parent check stops at duplicate
  inventory rows. [Output](oracle/combined.log). The lead also needs
  to remove replay placeholders and stage additional base imports as
  described in [NOTES](NOTES.md).
* The first unindexed trial failed two repository fixtures. A later
  serial run lost a temporary git file. The isolated case and the
  two-thread run passed. See [unindexed output](oracle/unindexed.log)
  and [fixture output](oracle/history/fixture.log). The first repository
  check hit its time budget in reference validation. [Output](oracle/history/repo-check.log).

The repository rerun passed all seven budget categories, 22 caps tests,
issue formatting, and 2,477 references in 337 LLP documents.

## Limits and next owner

Cargo metadata finds zero dependents among 203 workspace packages.
Rung 3 cannot be established at this pin. The missing prepared harness
test uses dispatch's commands_for and run_one. The artifacts and
dispatch producers for keys, workspaces, limits and command tables
have no joined interface in this checkout. Rust still owns host calls,
cross-group object lifetimes, parts of the refusal sequence and
diagnostics. Schema error strings, u32 limits, callback timing and
nonstandard overflow settings remain open. See the [study](research.md)
and [interface](README.md). The lead can integrate the group when
those dependencies are available.

The 11-pair serial64 baseline had median K/Rust 1.81 including the
adapter, with requested heap of 17,392 versus 2,768 bytes per call.
A second 11-pair run gave 1.82. No parity claim. Keep the experiment
out of production and measure packing reuse after integration.
