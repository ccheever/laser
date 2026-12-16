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

## Ownership changes

No row changed status or rung. This pass removed retained state,
formatting and decisions from the Linux adapter.

| Source | Work moved into K |
|---|---|
| file/directory.rs | Inspection and repair order, pinned identity, birth timestamp and aside names, marker comparison and child selection |
| desktop.rs | Index growth on demand, escaped byte counts, publication names, component and file errors, and JSONL boundaries |
| file.rs | Link and detour records, native path bytes, component comparison and replay state |
| lib.rs | XML comment workspace allocation and release |
| file/oauth.rs | Lease marker bytes, pending-discard state and the list of flight candidates |

The port uses three unchanged grants files from 286e1814e and the
radix and ignore files from base 007. The check compares the latter
two byte for byte with the newest snapshot. No missing Exact3 crate
was reimplemented. The histories and failure reproductions are in
research.md, BLOCKERS.md and AUDIT-RESPONSE.md.

## Outstanding work

* lib.rs needs the native persistent owner interface on wasm32. The
  eight-byte arena limit and Wasm local arenas are separate issues
  resolved by the updated compiler. The host still supplies the mutex
  bit, guards, clock and callbacks.
* desktop.rs retains public serde traits on SecretScope and
  FallbackJournalEvent. A malformed journal produces the corruption
  variant with a generic reason. Matching the full message, positions
  and extreme lengths is still open. The previous 2 GiB cutoff is
  gone. K can take successive journal rows, though individual fields
  and records larger than a u32 slice still need streaming support.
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

The final ./check.sh passed on compiler 3214567e49a7c269f30b969994aa3e2fde1541a2
and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. See evidence.json
for the commands, hashes, case names and failing witnesses.

* The seeded native release comparison passed 1,000,000 iterations
  covering 16 entries. There are no floating-point parameters.
* Lean on the portable join reported 651 approved and 313 residual sites
  on native64 and 651 approved and 313 residual on wasm32. Native SecRecords
  had 20 approved and 49 residual, SecTrail 25 approved and 16 residual and
  SecHeld 8 approved and 0 residual. The Rust Wasm check passed.
* Optimized native, ASan/UBSan, Pilot and Node Wasm each passed
  238 cases, including 196 Rust vectors and 42 private cases.
  All 120 fixed mutations were rejected.
* Offline locked Cargo passed 86 exact-secrets tests and
  3 exact-pkg-local-auth tests in each tree. The 89 names matched.
  The dependent's scoped secret test exercises this integration.
  There were also 3 adapted probes. All 66 bindings had failing
  witnesses for skips and altered successful answers. Compiled controls
  caught 66 removals and 66 ignored returns. Their fixture answers
  include hand projections of private action tags. The adapter body
  for file entry also has two independently compiled negative controls.
* Five updated kmutate samples used at most two jobs and 40 faults
  each. Of 200 changes, the fast stage refused 199. One equivalent
  equality change in inspection.lsrk survived both stages. The next
  condition rejects a zero difference. See mutation-survivors.tsv.
  The check verifies input and result hashes in oracle/sweeps.
  Earlier samples for unchanged modules retain their original pins
  and are excluded from this count.

## Failures encountered

The first focused Wasm link reported
`clang: error: unable to execute command: posix_spawn failed: No such file or directory`.
The focused runner now uses the same rust-lld path as check.sh. A 40-link case
then failed under Node due to a detached result view after memory
growth. The runner now reads from the current buffer. The initial
OAuth test build failed at oauth/tests.rs:465 with
`error[E0433]: cannot find type Cell in this scope`. The import is
available under cfg(test) again. An early focused slot invocation
reported `FileNotFoundError: oracle/sweeps/slot.order` before the
order file was copied into the checkout. All were rerun successfully.
The first mutation samples and added regressions are in research.md.

The prior toolchain changed during the adapted tests. That superseded
process was stopped with `signal: 15, SIGTERM: termination signal`.
The first run with Update 6 reported
`AssertionError: ('unreached K adapter calls', ['sec_platform'])`.
A public constructor probe now covers it. The symlink test also now
calls K on the open path. Neither failure is counted as a pass.

## Benchmark

All eight alternating pairs matched at checksum 130000 over 80,000
names per pair. Through check.sh bench the paired executable reported
24,444 KiB peak RSS. The same executable run directly reported 2,356
KiB. See research.md for the medians and launcher caveat.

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

## Earlier Update 7 repository gate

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

## Repository checks for this ownership pass

The offline combined command passed the seven budget categories and
then timed out. The Node path is abbreviated below.

```
caps tests: spawnSync node ETIMEDOUT
issues: spawnSync node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.03s.
```

All four commands passed individually on the same checkout.
The budget checker passed seven categories. Its regression suite
passed 22 of 22 tests. Issue format passed. The reference checker
examined 337 LLP documents and 2,371 references in 66,368 files
with zero errors and zero unchecked references. The combined command
remains a timeout.
