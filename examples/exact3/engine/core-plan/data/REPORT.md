# Session data lane

All five assigned source paths have partial K implementations. They
account for 2,195 physical Rust lines. The row counts measure files
with tested behavior. No entire source or Rust test file is claimed.

| Highest rung | Partial files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 5 | 2,195 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The five rows cover graph, Book and queue decisions (869 lines),
delivery and retained regions (466), route guards (396), scheduling
and the native journal (118), and terminal carry selection (346).
The implementation is 860 lines of production K excluding vendors.
See README.md and coverage.csv for the limits of each row.

## Verification

The baseline uses Exact3 fa6a2bcc, rustc 1.100.1 and compiler 3214567e.
The standalone native and wasm32 builds each have 245 of 379 checks approved by Lean
and 134 remaining checks. The ordinary owner and a 16-byte write
arena variant passed independent native tests. The five Rust
fixture probes and the extracted address function produced 620
expected answers and one type table. All 46 batches passed on the
optimized and sanitizer builds, Pilot and Node wasm32.

All 62 final sampled faults across eight production files were
refused. The initial sample had nine misses and an expanded source
sample exposed one more. The original reports and final samples are
under oracle/sample and oracle/mutations. The differential harness
refused all 20 targeted changes. The two sets overlap. The samples and
fixture harvest are incomplete.

The address baseline ran nine alternating pairs of one million
operations with matching checksums. Combined peak RSS was 1,638,400
bytes. See baseline.json for individual timings. The host was busy
and the test measures an isolated operation including the ABI.

## Integration and blockers

Both original suites ran against stock and the final K overlay.
Each passed 457 exact-core-plan tests with one failure, and 177
exact-engine-origin tests including a doctest with two ignored.
Both Cargo invocations exited 101. The group check exited 1.

```
test app_and_declared_fixture_plans ... FAILED
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: 1 target failed:
    `-p exact-core-plan --test census`
```

Both candidate ledgers have the same 16,499 bytes. SHA-256 is
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
The committed default census lists 81 apps and 101 plans. The
pinned tests found 83 apps and 103 plans. The new app rows include
frame and web-fixture/routes/appearance. Other counts also differ.
The upstream ledger is unchanged.

The integration does not qualify for rung 3. The adapter still drives
Rust session operations even where tests pass. See BLOCKERS.md for
minimal compiler examples and the unresolved Book, graph, value
identity, callback and plan lifetime requirements by file. Completing
these rows needs coordinated changes to the providers and session.
The updated overlay compiles with warnings for unused TypeKind and
FIRE_LIMIT after moving type and credit checks into K.

## Repository checks

The parent ledger accounted for all 115 paths. Its join selected the
group's owner once. The repository command timed out on the shared
host after completing the budget scan.

```
caps tests: spawnSync node ETIMEDOUT
issues: spawnSync node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.10s.
```

All four parts passed separately as directed by COMPILER.md.

| Command | Result |
|---|---|
| `node scripts/caps.mjs` | All seven budget categories within cap |
| `node scripts/caps.test.mjs` | 22 of 22 passed |
| `node scripts/issue.mjs check` | Issue format passed |
| `python3 ref-check` | 337 LLP docs and 2,305 references in 60,934 files, zero errors or unchecked references |

The lead's joined source passed verification with Lean at 9,874
approved sites out of 17,147. This includes other groups and earns
no additional coverage here. My first standalone check of the
combined owner used the invalid scratch module name data-owner.lsrk.

```
native K build: expected a named .lsrk module and valid identifiers
```

Using joined_data.lsrk with the same contents built CpDataJournal
successfully. The native journal harness linked against this archive
and passed the independent-session, teardown and reuse checks.

A final retry of `npm run check` passed all four checks in 23.67
seconds. The earlier timeout is retained above for reproducibility.
