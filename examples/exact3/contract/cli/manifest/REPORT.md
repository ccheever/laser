# Contract CLI manifest report

Branch lane/contract-cli-g-manifest, Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Laser
3214567e49a7c269f30b969994aa3e2fde1541a2, rustc 1.100.1, base 007.

## Coverage

| Highest rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0 | 1 | 118 |
| 1 | 0 | 0 |
| 2 | 7 | 2,732 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |
| Total | 8 | 2,850 |

Activities, watch and widgets remain complete at rung 2, totaling 539
lines. Four partial files cover 2,193 assigned lines. The rung for a
partial file covers only its implemented behavior. Declared-source
remains untouched. No row advanced. The stock comparison passed and
the full Contract suite still failed. Rung 3 requires a passing suite
under PORTING.md.

## What moved and what remains

| File | New work in K | Remaining blocker |
|---|---|---|
| manifest.rs, 929 lines | Schedule live and captured reads, choose receipt and stale operations, display raw Unix paths and combine ordered read diagnostics. | The host supplies the live workspace policy through read_app_bytes and executes filesystem calls. A common compiler session must lend the active policy and handle. |
| manifest/schema.rs, 643 lines | Translate Unicode escapes and end assertions, split leading negative lookaheads and order the regex inputs. | Dynamic schema lookup still needs a persistent rule store with general regex compilation and matching. Private tests use Rust for these. |
| manifest/auth.rs, 386 lines | Run web, imported account and build decisions on live projections, including header secrets from the vendored K lower reader. | Join File, Plan, grants and source mappings from the same live compiler graph. Rust still supplies those inputs and resolves paths. |
| strings.rs, 235 lines | Sort directory bytes, preserve the identity of equal displays, request reads by index and publish indexed failures. | A multipart table protocol is needed beyond a single u32 frame. The Rust caller retains policy IO and load_in error wrapping. |
| tests/it/declared_source.rs, 118 lines | No K replay claimed. | The driver must compile the source and imports and run the actual formatter. |

The large-frame limit also applies to the manifest JSON transport.
BLOCKERS.md links the six small examples in repro, including a Pilot
short-prefix discrepancy. NOTES.md describes the requested joins. The
lead's vendor/base snapshot check found every module equal to 007.
New independent helpers cover Unix display, diagnostic text, expression
translation and stable ordering. Lower source files were copied unchanged.

## Full comparison

The unchanged baseline was run first. It passed 1,374 cases per
target, four million generated comparisons and 28 response controls.
It reported both Cargo exits as failures. The expanded run executed
the group and Cargo stages concurrently in separate scratch locations.
The Cargo overlay used the rebuilt bindings. The initial directed
omission control encountered LSR0202 for an unused import. The corrected
fault drops that import. Both clean replays and all four directed
controls were rerun. The recorded commands and results were combined
and their pins, exit codes, hashes and counts checked in place. The
expensive Cargo suites and million-case workloads ran once for this
coverage update. See evidence.json for the commands and retry.

* 1,448 tests passed on each of optimized native, forced ASan/UBSan,
  Pilot and wasm32. These comprise 56 grant, 1,318 manifest, three
  publication, 66 expression, two directory and three table tests.
  The native oracle also replays 1,317 entry vectors with exact and
  short result buffers.
* Fourteen workloads each compared one million inputs. The first
  seven check JSON (355,681 syntax errors), inspections, secret grants,
  construct offsets, widgets, activities and watch. The other seven
  check path display, diagnostic batches, read errors, expression
  translation, directory permutations, header scans and table results.
  Inspection varies the spelling of seven accepted documents. The
  expression recorder checks compiler inputs. Neither count represents
  a million full compilations.
* All 37 entry controls observed the altered K result. All 37 controls
  that returned the original Rust answer instead failed their named
  assertions. Both diagnostic omissions and both ID replacements
  failed Wasm result assertions.
* The stock and adapter Cargo commands each exited 101. Each recorded
  2,274 Contract passes, 117 failures and four ignored tests. The
  failed names matched exactly. All 13 manifest tests and all four
  declared-source cases passed on both builds, as did all 19 tests
  of exact-agent-mcp. The five failing Contract targets were it,
  llp1248_wave1, pages, ported and vnext. See suite-failures.txt for
  first diagnostics and scratch/target/cli-manifest for the full logs.
* npm run check passed the budgets, 22 cap tests, issue formatting
  and 2,371 references in 337 LLP documents with zero unchecked.

## Lean and mutations

| Native archive | Lean approved | Residual |
|---|---:|---:|
| grant_text | 75 | 47 |
| entries | 2,502 | 1,582 |
| headers | 102 | 58 |
| codec | 51 | 41 |
| publication | 93 | 62 |
| expression | 50 | 31 |
| directory | 76 | 56 |

The archives share imports. Counts are per build. All seven passed
verification. Of 239 sampled faults, 229 were refused. Ten survivors
are explained in mutation-survivors.tsv. The four changed modules
account for 151 refusals in 160 faults, with 38 in publication, 39
in expression, 36 in directory and 38 in strings. The initial strings
sample included a timeout. The new hex case exposes the nonprogressing
mutant to the 30-second Wasm runner deadline. kmutate counted this as
a refusal and reported zero outer timeouts on the final pass.

The retained grant sample refused 39 of 40. Thirteen unchanged modules
retain three faults each, all refused. Their original hashes remain in
mutation-lock.json. Some old joined replays predate the added nested
schema and table-error probes. Those probes concern files resampled
separately. The older samples are limited evidence. The two lock files
also record the current joined dependencies, scripts and input hashes.

## Timing baseline

The recorded 200,000-call suffix lookup has median Rust time 10.40 ms
and K time 66.93 ms. Both return borrowed offsets with zero heap bytes
per lookup by inspection. These are the earlier narrow baseline in
bench.txt. They do not measure a whole publication.
