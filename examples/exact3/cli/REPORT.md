# Exact CLI lead report

The CLI port remains experimental and incomplete. The lead group owns
the manual, parser and both ops helpers in K. Shipping Rust
remains in place. No other CLI group implementation was available to
join at the last local integration check.

## File accounting

| Rung | Rust files | Rust lines | Evidence |
|---|---:|---:|---|
| 0 | 59 | 17,940 | 34 source files, build.rs and 24 Rust test files |
| 1 | 0 | 0 | No build-only rows |
| 2 | 5 | 1,119 | Four complete source files and a partial parser |
| 3 | 0 | 0 | Three existing integration failures |
| 4 | 0 | 0 | No independent review |
| Total | 64 | 19,059 | Each original file appears in one group |

The lead froze shared.lsrk, committed PLAN.md and GROUPS.tsv, mapped
the public API in README.md, then ported manual and parse. All paths
below are relative to examples/exact3/cli. The coverage.csv ledger
counts no scaffolding or foreign source. The 44 table tests passed
on both builds. Two directly check this group's output. Other tests
in table.rs require the remaining handlers, so that file is still at
rung 0. No test file has full replay credit.

## Checks

* The native and Wasm Lean builds each approved 619 sites with 444
  residual checks across the imported graph. Six base files match
  snapshot 006. No local stand-ins were needed.
* All 108 tests passed on optimized native, ASan/UBSan and Pilot.
  No test exhausted its fuel. The K-only run with RUST_TREE unset
  also passed, including 273 Wasm calls in Node.
* All 52 real rows and 34 synthetic rows matched Rust. The reference
  page matched all 118,591 bytes. Help used 46,287 of 46,327 bytes.
  A separate native probe matched writes, usage and verb on 1,000,000
  generated rows and 852,505,854 output bytes.
* The suite rejected 8 adapter bypasses and 25 directed K mutations.
  The first automatic sample rejected 135 of 138. On all available
  mutations it rejected 289 of 310. Direct record checks, two more Rust
  inputs and a shared target decoder brought that to 300 of 306, with
  no timeout. The six survivors are recorded in mutation-survivors.tsv.
  One assigns an equal width. Three affect only unused counting storage.
  Two differ on an impossible empty JSON result. The grammar literal had
  no automatic mutation sites.
* The two-module record test passed 13 records and 67 fields in both
  directions. The joined build approved 1,300 sites with 865 residual.
  The parser matched 258 cases on all three arms and 1,093 Wasm calls.
  Its Wasm test export adds one approved site. The generated command
  comparison matched 86,014 successes and 913,986 refusals. The parser
  suite detected ten disabled adapter calls and 25 directed changes.
  The automatic sample rejected 189 of 200. Expanded vectors rejected
  eight of the remaining eleven. The last three leave the result unchanged.
  See parse/mutation-survivors.tsv. The parser row stays partial while
  public edits to a constructed command line are under test.
* The repository gate passed all seven budget categories and 22 of 22
  regression tests. Issue format passed. The reference check covered
  299 documents and 1,842 references with zero errors or unchecked items.
* The integrated command ./check.sh exits 1. It retains the evidence
  and fails if either Cargo suite fails. See evidence.json for pins,
  actual commands and outcomes. Full Cargo logs are in the lane's
  scratch/target/xcli directory.

## Integration blockers

No Cargo package depends directly on exact-cli. The real downstream
client was exact-session-verify's cli suite, which invokes the CLI binary.
The isolated adapter replaces five implementations and adds
module and build linkage. All 24 test files and the downstream test were
byte-identical to the originals. All 200 named outcomes agreed.

| Suite | Stock passed / failed / ignored | Adapter passed / failed / ignored | Cargo exit on both |
|---|---:|---:|---:|
| exact-cli | 166 / 1 / 0 | 166 / 1 / 0 | 101 |
| exact-session-verify --test cli | 24 / 2 / 7 | 24 / 2 / 7 | 101 |

1. In every_cli_id_is_produced_by_its_fixture, cli/tests/fixtures.rs
   line 237, the release handler and push.evolution-refused fixture
   disagree on the message. The actual line precedes the expected one.

       The candidate failed the compatibility check: RequiresStagedRecovery { surface: "byte_store", recovery_max_reader: 1, candidate_written: 2 }
       The candidate failed the persisted-state compatibility check: RequiresStagedRecovery { surface: "byte_store", recovery_max_reader: 1, candidate_written: 2 }

2. In seeded_notes_save_reports_the_wire_body_and_replays_the_two_inputs,
   session/verify/tests/cli.rs line 189 splits on a save action followed
   immediately by a newline. Line 60 of apps/notes/app.contract has a
   colon there. The later view marker has the same mismatch.

       called `Option::unwrap()` on a `None` value

3. In seeded_lost_clear_replays_each_edit_and_reports_the_missing_patch,
   session/verify/tests/cli.rs line 217 fails on the initial hostless
   verification counts before the test seeds its edit.

       left: String("incomplete (hostless): 9 held, 0 false, 1 unknown")
       right: "incomplete (hostless): 8 held, 0 false, 2 unknown"

An earlier adapter attempt used a longer temporary path. Its output
included “path must be shorter than SUN_LEN”. It passed 152 CLI cases
and failed 15, then passed 9 downstream, failed 17 and ignored 7.
Both runs now use the same short scratch root. No original code, test,
fixture or expectation was edited.

## Performance and next work

On 15 pairs of 5,200 verb renders, K used 74.66% less time with a
prepared table and 63.34% less with projection than the source Rust
formatter. K took 2.30 and 3.29 times as long as matched two-pass Rust.
Peak RSS was 8,978,432 and 9,011,200 bytes for K and 8,945,664 for
matched Rust. On 760 commands, warm parser medians were 1,090,000 ns
prepared and 1,072,541 ns with the cached projection against 1,120,875
ns for Rust. Neither parser interval establishes parity. Peak RSS was
9,764,864 and 9,879,552 bytes for K and 9,633,792 for Rust. See
research.md and parse/research.md for paired intervals and controls.
These library comparisons omit ThinLTO.

Admission, fix, dev, feedback, release, launch, catalog and process
have frozen interfaces. None of those eight directories is present at
the 07:54 Pacific merge. The coordinator's integration branch remains
at 49a000de2. No shared-type request was pending. The lane brief
excludes reviewers and remote calls. Astra 6.3, Fable and Neon seats
remain open. The port is experimental. Keep Rust in place.
