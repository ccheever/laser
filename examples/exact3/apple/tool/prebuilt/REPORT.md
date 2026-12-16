# Apple tool prebuilt

The port is experimental. All eight paths are accounted for. No entire
production file qualifies for replacement. Shipping Rust stays in place.

| Highest rung | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| 0 | 3 | 1,514 | Original tests whose complete behavior has yet to reach K |
| 1 | 4 | 1,630 | Three partial production files and one linked specimen test |
| 2 | 1 | 39 | All warm-stage cases, including the four original refusals |
| 3 and 4 | 0 | 0 | No integrated or independent acceptance |
| Total | 8 | 3,183 | See coverage.csv for the eight paths |

## Changes after Update 7

No row moved up a rung. The full source files still need live providers
and the complete original test paths. See BLOCKERS.md for the affected
line counts and repro/ for the six probes.

* prebuilt.rs now gives K the raw Cargo output. K owns the graph
  traversal, visited set, sorted root and identity rows, membership
  encoding, environment key selection and ordering. The adapter streams
  oversized hash inputs. Rust retains discovery of configuration paths,
  build orchestration, selection map assembly and live publication.
* prebuilt_local.rs now uses the K holder visitor, encoder and final
  verification sequence. Rust retains the real file, deadline, lock,
  ps and catalogue operations. The unmodified test still reads the
  published bytes through serde. Some invalid typed values can still
  differ in diagnostic spelling.
* dev_host.rs now uses K to escape and format invalid commits. The
  pinned Rust toolchain regenerates the Unicode transition table in
  the check. Product creation and recursive copying remain in Rust.
* The test files stayed in Rust. The direct missing-parent seed,
  recursive copy and two interactive session paths still prevent
  full replay. The release and development builders are Rust.

## Checks

The pre-change run on 3214567e is in oracle/baseline.json. It exited
1 on the existing Swift ceiling failure. The subsequent uninterrupted
./check.sh exited 0. The comparison requires the same failing test names
and counts in stock Rust and the linked suite. An incomplete or aborted
suite fails. Both outputs are preserved in evidence.json.

* Lean approved 1,288 of 1,850 sites in the native archive, 3,556 of
  4,172 in the Wasm replay and 17,377 of 27,161 in both 518-source
  joined builds. All 541 fixed probes passed on optimized native,
  ASan plus UBSan, Pilot and Wasm. The joined plan and registry
  probes passed 404 comparisons on each of native and Wasm. All 24
  native pack traces matched the reference calls and filesystem.
* Seed 17 generated 21 million comparisons across 19 entries. Each
  entry had at least one million. Commit validation, SDK version,
  observation and link-map processing each ran 1.5 million. The
  plan generator had 71,278 accepted plans. Counts include related
  operations on shared inputs. The tests contain no float parameters.
* Build controls rejected 41 skipped calls and 41 result substitutions
  across 29 enclosing functions. These source checks run before Rust
  type checking. An audited digest cannot establish runtime coverage.
* Of 68 sampled faults, 64 were refused. The four equivalent changes
  are in mutation-survivors.tsv. The 36 prior samples retain the pin
  and results of their original run. Each new file received eight
  faults with two jobs and a fixed Wasm stage first. The sample is
  bounded. All 11 vendored base files used here match snapshot 007.
* Stock prebuilt passed 31 with four ignored. The focused linked run
  passed 21 with four ignored after excluding the ten device-input
  tests from that subset. All four ignored cases ran separately and
  passed, including corruption and rebuild. The edited Swift input
  matched the pin after restoration.
* The dependent exact-macos library passed 13 with one ignored.
  Resident targets passed three with four ignored. Separate bundle
  sharing and byte specimen runs each passed one. Two interactive
  launches remain ignored. These counts overlap.
* Stock and linked tool libraries each passed 423, failed one, ignored
  43 and filtered the single PID 1 signal test. Both failed
  ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result.
  The diagnostic was “Swift has 23066 lines, ceiling 23000; reduce its source”.
  Both suites returned 101. The ceiling and Swift sources remain intact.

## Repository checks

npm run check passed in 54.48 seconds with all seven budget categories,
22 regression tests, issue validation, 337 LLP documents and 2,475
references checked. Four earlier runs timed out during reference
checking. The direct reference check also passed.

## Earlier failures and corrections

The first benchmark encountered private Rust visibility (E0603).
The harness now includes the unchanged private function at the call
site. The first contract harvest hit “&exact_plan::Rows<BindingsRow>
is not an iterator” (E0277). Using its iter method fixed it. The first
linked digest returned “expected &[u8], found &KeyBytes” (E0308).
The adapter now exposes the binary digest in addition to the hex text.
The first pack harness reported “can't find crate for exact_apple_stamp”
(E0463). The harness now supplies dependency search paths from the
pinned Cargo build. The initial mutation setup reported “the command
does not pass on the unchanged copy” and seeded nothing. It now uses
the parent providers in the original checkout and writes to scratch.
The narrow K join, nested traversal and arena syntax errors are in
BLOCKERS.md. During the update the test-only cargo_home entry first
failed E0061. The adapter now converts that original two-argument
signature. An ignored array with a trailing comma returned a different
diagnostic. The new vector in holder.jsonl checks the corrected text.
See research.md for the interrupted path mutation and clean rerun.

## Handoff

Use order and the lead graph. See NOTES.md for the symbols dependency
and BLOCKERS.md for missing providers and the two live simulator
cases. The next integration step is to supply the resident compile
and verification handles, then replace the remaining discovery,
preparation, product and publication paths. The commit-40 benchmark
has paired samples and memory costs in bench.json and research.md.
The new costs.json pairs show a holder decode regression of 198.88 ns
at the median. The graph delta ranged from −68.92 to +10.07 µs.
The graph comparison and integrated costs remain unresolved.
The lane forbids reviewers. All three design seats remain open.
