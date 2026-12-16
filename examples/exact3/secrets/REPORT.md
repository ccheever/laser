# Secrets lane

Partial Linux integration on lane/secrets. Whole-crate rung 3 remains
open. The experiment is in laser/examples/exact3/secrets. Shipping Rust
is unchanged. Rebuild with ./check.sh in that directory, then run
./check.sh bench separately. The repository copy of this report is
relative to that directory.

| Highest demonstrated rung | Source rows | Test rows |
|---|---:|---:|
| 0 | 1 untouched | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 5 partial | 5 replayed and 1 partial |
| 4 | 0 | 0 |

None of the six source files is complete. Rung 3 applies to the
integrated portions listed in coverage.csv. Five test files ran all
their cases on Linux. The OAuth test file ran 31 of 36. One additional
test is inline in lib.rs. See README.md for the interface, state owners
and scaffolding counts.

## What changed

K now orders the permit callback, mutex release and reacquisition, lease
attempt and delay. K classifies entries, chooses temporary names and
handles missing deletes, directory recovery and OAuth attachment checks.
It keeps the sorted in-memory records, selects the desktop store, reads
checksummed slots, writes journal events and drives publication. Slot
parsing now sorts offsets with a tie break on input position and uses
the base 007 reader for deeply nested ignored values. The port vendors
three files from grants at 286e1814e and copies two unchanged files from
base snapshot 007. Schema and Android helpers are local. No missing
Exact3 crate was reimplemented.

The audit follow-up moved the decoded slot buffer, the index arena
and output sizing into K. The previous capacity rule charged six times
the encoded input. Only incoming key and value bytes get that multiplier
now. A new test exposed a duplicate-key ordering error on empty pairs.
It failed on all three engines before the fix. K now preserves a distinct
position per pair. AUDIT-RESPONSE.md maps the findings to the tests.

## Outstanding work

* lib.rs needs the native persistent owner interface on wasm32. The
  eight-byte arena limit and Wasm local arenas are separate issues
  resolved by the updated compiler. The host still supplies the mutex
  bit, guards, clock and callbacks.
* desktop.rs retains public serde traits on SecretScope and
  FallbackJournalEvent. A malformed journal produces the corruption
  variant with a generic reason. Matching the full message, positions
  and extreme lengths is still open.
* file.rs requires Windows handle identity and reopen results.
  directory.rs needs platform ACLs and permission-anchor operations.
  oauth.rs needs non-Unix attachment, lock and marker completions.
  Rust retains OS work, some path and error decisions, descriptor and
  pin lifetimes, and sync. The vectors do not reconstruct every failure
  and cancellation trace.
* windows.rs stays untouched under the platform rule. Five OAuth tests
  need Apple, Android or Windows targets. Those runners and the missing
  host completions come next. BLOCKERS.md gives affected regions,
  minimal K examples and compiler output.
* The Darwin wrapper selects the active SDK and native Apple linker.
  Local routing checks passed. The link and subsequent sanitizer hang
  in the independent audit still need a Mac. Unix file vectors now come
  from the same Rust test constructor on both hosts.

## Verification

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. A fresh comparison with Rust
passed one million seeded iterations across eight entry points. Rust
and Cargo used toolchain 1.100.1. The complete ./check.sh run passed.
See evidence.json for the commands, hashes and witness tests.

* Lean approved 612 sites with 326 residual on each of native64 and
  wasm32. The native SecRecords owner had 20 approved and 49 residual.
  Rust also passed cargo check on wasm32-unknown-unknown.
* Optimized native, ASan/UBSan, Pilot and Wasm each passed 187 cases
  comprising 159 Rust vector tests and 28 private tests. All 98 seeded
  faults were rejected.
* Offline locked Cargo passed 86 exact-secrets cases and three
  exact-pkg-local-auth cases in each tree. All 89 names matched. The
  scoped secret test in the dependent called K. The other two dependent
  tests exercised unrelated paths. Three additional adapted probes
  passed. All 53 bindings had failing witnesses for a skipped call and
  for a changed successful answer. The guard also rejected a missing
  call and an ignored return in the file entry adapter.
* Four new kmutate sweeps sampled 160 changes. The tool reported 145
  refusals, including one nonterminating growth loop. Of 15 initial
  survivors, additional tests caught 11 and four were equivalent.
  The retained Update 6 samples cover 56 changes in nine other modules
  with one equivalent survivor. See mutation-survivors.tsv and
  AUDIT-RESPONSE.md. Counts from these samples are separate from the
  98 permanent negative tests.

The prior toolchain changed during the adapted tests. That superseded
process was stopped with `signal: 15, SIGTERM: termination signal`.
The first run with Update 6 reported
`AssertionError: ('unreached K adapter calls', ['sec_platform'])`.
A public constructor probe now covers it. The symlink test also now
calls K on the open path. Neither failure is counted as a pass.

The benchmark compared both name predicates on 80,000 inputs per pair.
All eight pairs matched at checksum 130000. Through check.sh the paired
executable reported 23,832 KiB peak RSS. A direct launch of that binary
reported 2,352 KiB. The raw timings and the launcher caveat are in
research.md and oracle.

## Earlier repository gate

On the earlier run npm made an unintended automatic version lookup.
Its log recorded `http fetch GET 200 https://registry.npmjs.org/npm`.
No package was installed. The Update 6 rerun used offline mode with the updater
disabled. The combined repository check timed out under disk load.

```
caps tests: spawnSync /home/ccheever/.volta/tools/image/node/24.18.0/bin/node ETIMEDOUT
issues: spawnSync /home/ccheever/.volta/tools/image/node/24.18.0/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.05s.
```

Further attempts hit the same timeouts in 60.07, 61.10, 60.41 and 61.36 s.
All four commands passed individually after the final source changes.
Seven budget categories, 22 regression tests and the issue format
passed. The reference check found 2,169 references across 49,091
files and no errors.

## Update 7 repository gate

Both offline attempts at `npm run check` reached the same time limit.
The output included these lines.

```
caps tests: spawnSync node ETIMEDOUT
issues: spawnSync node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.08s.
4 check(s) failed in 60.09s.
```

The Node executable paths are abbreviated. Running the four commands
separately passed seven budget categories, all 22 regression tests,
issue format validation and the reference check. The latter examined
337 LLP documents and 2,288 references across 58,248 files with no
errors or unchecked references. The combined gate remains red.
