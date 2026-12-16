# Core-plan rows on compiler 3214567e

## Coverage

All seven assigned files have rung 2 evidence. No file reached rung 3.
No test paths were assigned. Partial counts include the full length
of each affected source file.

| Rung | Complete files | Complete lines | Partial files | Partial lines |
|---|---:|---:|---:|---:|
| 2 | 3 | 296 | 4 | 2,401 |
| All other rungs | 0 | 0 | 0 | 0 |

The audit regressions were committed before the fix. All three
affected paths were temporarily partial. Positions, cells, patch spans
and lookups now retain their full width and the adapters use checked
conversions to narrow fields. Index, readers and runs are claimed at
rung 2 pending coordinator review. The [audit response](AUDIT-RESPONSE.md)
maps each finding to code and tests. The four partial paths still need
the provider operations listed below.

## Shared kept batch

- rows.rs now publishes each rendered occurrence in CpKeptBatch.
  K retains the key and item, checks generations and serves the row.
  The bridge creates a K plan store per occurrence, supplies a fresh
  generation and pins the original allocation for heap identity.
- rows/remade.rs uses CpKeptFrame links and value loans for enclosing
  paths in both remake paths. A temporary view lasts for the callback.
- rows/install.rs retains the parent for a nested change and the
  previous batch across replacement. The final holder releases it.
- rows/runs.rs now uses CpKept for recurring key, item, own and
  charge reads. K already owned the patch and selection algorithms.
- append.rs takes a dynamic membership view. The rows implementation
  already queries K for prefix length and collisions. The provider
  also accepts Standing and Fresh. No rendered CpKept exists for
  candidate suffix entries. Added differential checks for both queries.

## Checks

The harness replayed 47 weighted selections, 100 map operations and
159 trace records. It compared 4,096 generated site batches and
4,096 run and installation transitions with original Rust. One million
generator iterations included 1,125,000 kept-value comparisons and
4,608 frame and replacement cases. Raw-bit inputs cover both zeros,
subnormals, infinities and two NaN payloads, including in nested keys.

- 54 local and two shared kept tests passed on optimized native,
  forced checks with sanitizers, Pilot and wasm32. Lean approved
  1,505 of 2,379 suite sites and 547 of 1,147 library sites. The
  remaining 874 and 600 sites retain runtime checks. The shared kept
  Wasm build had 518 approved sites and 195 residual checks. The K-only
  command passed in a fresh build directory with RUST_TREE unset.
- Both tie changes and 20 named faults failed at runtime. Checks
  refused all 73 generated binding skips, 16 direct map skips and
  12 direct run method skips. The method guards require the specific
  K call even when the answer is correct. The 29 masked observations
  failed as expected, as did a direct substitution of the original
  Rust map_old function.
- The sweep uses two workers at most, 40 faults at most per changed
  implementation and a fast fixed-vector check first. Unchanged
  samples retain their original pin. The manifest includes scripts,
  fixtures, providers and the result and survivor tables. The 20 units
  account for 546 samples. Tests refused 540. Each of the six
  equivalent survivors has a reason in mutation-survivors.tsv.
- All seven alternating benchmark pairs agreed on checksums
  for 188,000 selections per arm. Median times were 43.87 ms Rust
  and 36.03 ms K. Median peak RSS was 10,752 KiB for each arm.
  This measures run selection only. It excludes batch conversion costs
  and per-map Session allocation. Pair times varied with machine load.

## Repository and parent checks

The repository gate passed 22 budget tests, issue validation and
reference checks. The seven rows entries match the assignment, Rust
line counts, kinds and local files. At aa4e82d684 the parent ledger
failed resolving clocks/session/live_store.lsrk. The 20-group build
passed 100 of 110 steps. Mixed indentation in admission/direct.lsrk
blocked the joined library and owners. The diagnostic 19-group run
without admission passed 112 steps, including the supplemental
whole-archive link of CpRowsBatch with all other owners. Lean proved
10,218 of 17,746 joined sites. Both runs are in the combined evidence.

## Integration

A clean local clone of 2507d1a665 ran `./check.sh` with the supplied
compiler, Rust tree and Cargo target. It created a new overlay and
returned 0. Its `git status --porcelain` output was empty after the run.
The two JSON reports were copied from the build directory after review.

The final stock and adapted runs matched on all 637 named outcomes.
The two census files are byte-identical. Each build passed 457
core-plan tests. The dependent exact-engine-origin passed 177 tests
including its doc test and ignored two. Stock and adapted Cargo each
returned 101. The default check now gates on named outcomes,
completed runs and census equality.
The individual Cargo failures remain in the report. The pinned
app_and_declared_fixture_plans assertion in tests/census.rs reports

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger

The shared census SHA-256 is
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The original reference, ledger and assertions are unchanged.

## Remaining ownership

| Partial file | Lines | Moved into K | Required provider operation |
|---|---:|---|---|
| rows.rs | 1,473 | Kept values and generation, reads, slots, charges and visit order | Share heap identity and invoke the renderer on the mounted scope and graph |
| rows/remade.rs | 471 | Enclosing paths and value loans, site grouping and deduplication | Resolve context and lazy calls and restore the live scope |
| rows/install.rs | 329 | Batch pins, transfer order, overrides and positions | Publish or retire the staged Instances<Value> graph |
| append.rs | 128 | Plan page resolution, landing requests, suffix selection and charges | Borrow Book, key ledger and Forest::appended over the original Scope |

See BLOCKERS.md and repro/ for the reduced K programs and diagnostics.
The lead's shared mounted handles select the correct provider. They
still need the provider operations listed under For the lead in NOTES.md.

## Handoff

The four remaining rows need the provider operations above. Rung 3
also requires the pinned fixture ledger to agree with the stock run.
The checked-in evidence retains the failing exits. The supplemental
combined build and mutation samples are in oracle/combined-evidence.json
and oracle/sweep.tsv.
