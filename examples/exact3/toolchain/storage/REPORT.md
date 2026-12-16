# Toolchain storage

## Outcome

All nine requested shared interfaces have K consumers. WorkingDirectory
and Parent::held use the same XtcParent. Each of the four implementation
rows changed in its own commit. No row advanced to complete.

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 3 | 454 | Windows tests and junction fixture untouched |
| 1 | 0 | 0 | |
| 2 | 4 | 1,240 | Partial source files |
| 3 | 0 | 0 | No clean dependent run |
| 4 | 0 | 0 | |
| Total | 7 | 1,694 | |

## What moved and what remains

| Row | K owns | Still needed |
|---|---|---|
| local.rs | Parent selection, generation-checked descriptor cells, raw paths, places, overlap and recheck | Rust performs system calls, backs native path results and maps errors. Windows delegation requires NT. |
| cache.rs | Stamp and key loans, ordering and duplicate resolution, Complete binding, comparison, install and admission jobs | Rust still builds public maps, creates private directories directly and supplies Manifest decoding, validation and bounded release reads. |
| local_windows.rs | Working and held parent checks, leases and ancestor identities | Native prefix handling, directory open and handle identity calls |
| cache_windows.rs | Lock and private write leases, full timestamps and bounded Complete decoding | Native enumeration, stream locks, ACLs, private files and marker reads |

The arm64 macOS host cannot run the x86_64 Windows executable, junction
and reparse-point cases. No Windows tests earn replay credit. The lead
needs to stage the siblings named in storage/imports.lsrk and refresh
shared/places on the audit host. See storage/NOTES.md. The full join
through storage/oracle/graph.py verified 3,531 of 5,154 sites.

## Evidence

Storage verified 1,774 sites with 999 residual checks. A build without
Rust source produced the identical library and bindings. The native
comparisons covered eight million generated inputs, 1,024 path cases,
22 keep cases, 75 installs, 25 walks, 40 admissions and 12 trees.

The main suite passed 462 vectors and one private protocol suite on
the three K builds and Wasm. All 100 main mutations were refused.
The native controls caught 14 skips and 14 changed results. The nine
edited implementations refused 53 of 54 sampled mutations. Including
the ten unchanged files, the per-file ledger records 112 refusals and
two equivalent edits, explained in mutation-survivors.tsv.

The marker baseline measured seven alternating pairs of 70,000 round
trips. Median time was 63.16 ms for Rust and 75.83 ms for K. Median
peak RSS was 6,520,832 and 6,815,744 bytes respectively. A repeat Rust
median of 78.89 ms makes a speed ranking unreliable.

The repository gate timed out after 60 seconds on the shared host.
All four checks passed separately, including seven budget categories,
22 cap tests, issue format and 2,371 references with zero errors.
Storage research.md records the compiler, harness and timeout failures.
