# Loop artifacts ownership pass

Keep shipping Rust. This experimental lane covers eight assigned files
at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The compiler
is 3214567e49a7c269f30b969994aa3e2fde1541a2, with rustc 1.100.1.
The three implementation files remain partial. All five test files
are replayed. The 19 K files total 2,308 lines
before vendoring. The adapter and oracle counts are in README.md.

| Best evidence | Files | Rust lines |
|---|---:|---:|
| Rung 0 | 0 | 0 |
| Rung 1 | 4 | 2,826 |
| Rung 2 | 4 | 2,298 |
| Rungs 3 and 4 | 0 | 0 |
| All assigned paths | 8 | 5,124 |

The line counts are whole-file weights. No source file reached
complete. The original tests are byte-identical in both indexed trees.

## What moved

* hourly/artifacts.rs now decodes and indexes Cargo JSON in K. K
  selects packages and executables, writes run headers, formats
  diagnostics, builds the ordered tool map, emits package variables
  and specifies guard environment changes. Rust still owns the live
  Plan, temporary files, dispatch layout, native process and path
  effects, some error construction and publication.
* hourly/artifacts/evidence.rs now lends K framed target declarations.
  K builds typed rows and their selector index, then publishes the
  LoOutput change and log suffix. Rust copies the result and
  materializes steps and input bytes for existing callers.
* hourly/artifacts/workspaces.rs now uses the shared unit catalog in K.
  K selects and deduplicates manifests, looks up sorted names, assigns
  workspaces and grows a reply loan without repeating an effect.
  Rust calls Git, Cargo, canonicalize and is_file.
* tool_paths_tests.rs advanced from partial to replayed at rung 1.
  Seven isolated calls now run the K line and fixture rules. K also
  matched the audit helper on 24 fixture inputs and 8,945 full-table
  source inputs. The selection case uses the K unit catalog. Rust's
  private regex still supplies candidate spans. No claim of complete
  regex support or three-arm replay of the entire inventory.
* tests/artifacts.rs advanced from partial to replayed at rung 1.
  Two child fixtures cleared the observation variable. Rerunning them
  with tracing restored demonstrated K calls across all 14 cases.
  The new dispatch functions processed seven processor cases and four
  worker settings. The original tests still exercise hardware detection
  and log text. The other three test files retain their replay status.

## Verification

The unchanged run at a63ee84d8d found 48 stock and 49 adapted passes.
The extra stock failure was the fallback verdict. The Cargo products
run at 49520a2ac0 passed 49 on both sides with 18 million generated
comparisons and 24 binding controls. Earlier failure logs are in the
corresponding commits. The final run used the same indexed pin in
scratch. The checkout summary verified the source signature, installed
adapters, Rust test bytes, compiler, vendor snapshots and mutation
manifests before importing the results.

* Both release builds with Lean reported 1,898 approved and 1,511
  residual sites. Optimized native, sanitized native and Pilot
  passed 454 main, 29 plan, eight protocol and 351 additional cases
  each. Wasm ran the 454 main vectors, the 351 additional cases
  and boundary checks. All 12 supplementary dispatch cases passed on
  the three arms. Four independent debug and overflow switch
  combinations passed 32 count and time comparisons.
* Seed 1981752218 generated 23 million comparisons for 22 entries
  in a million iterations. Metadata has two calls per iteration.
  The mixed set contained 583,696 valid and 416,304 invalid inputs.
  The other set exercised a million malformed inputs. The oracle
  also tested 256 byte tags. No float-valued ABI parameters occur.
* All 30 generated bindings rejected skips and changed returns.
  Replacing a challenged result with the expected stock or protocol
  answer failed the required sensitivity test at each binding. The
  fixture checks scalar results. They cannot prove the absence of
  arbitrary Rust payload recomputation. All 12 targeted mutations
  produced assertions. The stock and adapter counterexamples passed.
* Five new samples of 40 mutants produced 196 refusals and four
  equivalents after boundary follow-ups. The prior 112-site record
  remains pinned with 107 observed failures, three nonprogress
  faults and two equivalents. See oracle/changed, oracle/sweep and
  mutation-survivors.tsv. No timeout is counted as a refusal.
* The seven-group scratch assembly exercised 89 records and 503
  fields. Both release builds reported 7,547 approved and 7,103
  residual sites before the merge. See oracle/graph.json.
* At 2eb275736a the combined check stops at oracle/check.py line 114
  because the parent retains eight artifacts placeholders. The joined
  build separately fails at replay.lsrk line 5 on a missing json.lsrk.
  A scratch probe routed the six imports from replay and trace to the
  same sources already compiled into process. All 16 groups then
  built on native and Wasm with 12,027 approved and 10,192 residual
  sites each. The 89-record and 503-field checks passed. See
  oracle/children/joined.json. This probe excludes service archives.
  Only the lead can change the common ledger and driver. The later
  merge of 6af607bf61 left the loop source tree unchanged.
* The final npm run check passed in 29.40 seconds after three
  attempts exceeded the 60-second aggregate budget. The successful
  run covered 22 cap tests, issue format and 2,549 references across
  337 LLP documents and 83,079 files, with zero errors or unchecked
  items. The timeouts are recorded in the lane BLOCKERS.md.

## Indexed original cases

The command in evidence.json includes ignored tests, runs offline
and locked, and uses separate Cargo targets. The gate compares the
names of failures. The underlying test commands both exit nonzero.

The first adapted run passed 48/51. The account-simulator archive
case timed out in the host command lookup before Guard environment
emission. The comparison correctly rejected the additional failure.
The individual test passed on adapted and stock without changes. See
oracle/timeout for the original failure, both isolated retries and
the rejected evidence. The table uses the full adapted repeat against
the same stock run. The deadlines and comparison are unchanged.

| Group | Stock | Adapted repeat |
|---|---:|---:|
| Evidence | 11/11 | 11/11 |
| Workspace | 8/8 | 8/8 |
| Cargo admission | 10/10 | 10/10 |
| Hourly artifact cases | 13/14 | 13/14 |
| Tool paths | 7/8 | 7/8 |
| Total | 49/51 | 49/51 |

The shared failures are the profile ancestry assertion and the ignored
whole-table tool-path audit. The audit lists four fixed lookups and
command ownership violations. See oracle/stock-failures.log and
oracle/adapted-failures.log. No exemption or assertion was relaxed.

## Limits and costs

The missing Plan lease holds hourly/artifacts.rs at partial (1,343
lines). A segmented token and log view is needed for evidence.rs
(546 lines). The shared digest loses 25 possible path lengths to
framing and needs a continuation for workspaces.rs (141 lines).
See repro/, NOTES.md and the lane BLOCKERS.md.
The pin has no real workspace dependent. Neither a full-crate
replacement nor rung 3 is claimed. The brief excludes outside
reviewers. No substitute review was performed.

Guard Command creation, variable application and drop took a median
1.25 times Rust across 12 paired triples. The range was 0.95 to 1.54
and the outer controls drifted by 22.1%. Rust allocation requests
totaled 456,173 bytes on the adapted path and 318,339 bytes on stock
for 128 commands. These figures exclude foreign allocations and do
not measure peak memory. The earlier count-only benchmark had a
median ratio of 9.34 with a range of 8.25 to 9.71. See
oracle/guard_bench/results.json and oracle/sharedbench.json.
No integrated performance parity has been established.
