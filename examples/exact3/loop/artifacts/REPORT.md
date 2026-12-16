# Loop artifacts lane report

Keep shipping Rust. The eight assigned paths have experimental K
coverage. No implementation file is a complete replacement. This lane
does not claim rung 3 or an adoption result.

| Evidence rung | Rust files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 4 | 2,826 |
| 2 | 4 | 2,298 |
| 3 or 4 | 0 | 0 |
| Total | 8 | 5,124 |

Three source and two test files are partial. Three test files are
replayed. The ledger assigns a whole file's line count to its best
supported rung. It does not say that every line in a partial file has
been replaced. The K implementation totals 1,526 lines before vendoring.

## Checks at the pin

The Exact3 pin is fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The compiler reported 3214567e49a7c269f30b969994aa3e2fde1541a2 and
rustc reported 1.100.1. See evidence.json for commands and counts.

* The three K builds passed 454 main cases, 29 additional Cargo cases
  and eight effect or script checks. Node ran 454 vectors plus Wasm
  boundary checks. Both release Lean builds have 1,332 approved and
  1,098 residual sites.
* The adapter contract rejected all 21 binding bypasses. All 12 targeted
  faults produced assertion failures in a fresh run after a separate
  attempt exceeded the Node watchdog. Both stock and adapter passed
  the extra manifest and quoting regression.
* The 112-site sample produced 107 observed check failures, including
  a scalar probe of the length guard. Three faults prevented loop
  progress. Two equivalent changes are explained in mutation-survivors.tsv.
* The independent scratch assembly joined schedule, process, inventory,
  policy, storage, artifacts and units. All 503 fields of 89 records
  crossed the three builds and Wasm. The two release targets had 7,226
  approved and 6,822 residual sites each. This is a build and record
  probe. The lead's combined gate remains blocked at its ledger.
* The latest twelve paired optimized scan samples give a median K/Rust
  ratio of 9.34 with range 8.25 to 9.71. Both share 11,136 input bytes
  and neither allocates on the heap inside the loop. No integrated
  performance or peak memory claim. See oracle/sharedbench.json.

## Unmodified group suites

The checks used separate Cargo targets on two indexed disposable copies
of the same source, offline and locked. They included ignored cases.
The core check, suites and final comparison ran as separate stages.
The suite command in evidence.json names the 51 group cases. The full
crate and a dependent did not run through a complete K replacement.

| Original tests | Rust passed | Adapter passed |
|---|---:|---:|
| Evidence | 11/11 | 11/11 |
| Workspaces | 8/8 | 8/8 |
| Cargo admission | 9/10 | 10/10 |
| Artifacts | 13/14 | 13/14 |
| Tool paths | 7/8 | 7/8 |
| Total | 48/51 | 49/51 |

Both sides fail Cargo profile ancestry and the whole-table tool-path
audit. The audit names four lookups in three files and related command
ownership violations. Two Android cases out of the 75 admission probes
timed out inside one stock test. The unchanged Rust retry passed. No
new failing test name appeared. The top-level passed field in
evidence.json reports this comparison. The suites retain their failures. See oracle/stock-failures.log,
oracle/adapted-failures.log and oracle/stock-admission-retry.log. The
initial 40/51 Git-free run is preserved in oracle/unindexed.log.

## Integration blockers

* No real Cargo workspace dependent exists for exact-loop. PLAN.md
  excludes its own binary as a substitute. The lead's common driver
  first reports duplicate inventory ledger rows. It also retains the
  eight artifacts placeholders. Only the lead can edit that ledger.
* The K implementation owns parser, decision, guard, digest and
  execution-fold logic. Rust still builds unit candidate sets and
  layouts, performs Git and process calls, decodes Cargo metadata,
  constructs environments, retains snapshots and publishes results.
  Discovery uses a finite reply loan and a generic malformed JSON
  diagnostic. See README.md for each item. Plan and preparation still
  need the integrated dispatch and process lifetime drivers.
* The evidence adapter retains target projection and applies Output
  changes. Pure Rust regex cases in the tool-path tests have no K
  call. Broader dispatch and processor assertions still use Rust.
  These two test files stay partial.
* After earlier timeouts the unchanged npm run check passed in 36.65
  seconds. It checked seven budget categories, 22 cap tests, issue
  format and 2,477 references across 337 LLP documents. Earlier
  diagnostics remain in the lane BLOCKERS.md.
* The brief excludes reviewers and remote commands. The three review
  seats stayed open. No language change or substitution is proposed.
