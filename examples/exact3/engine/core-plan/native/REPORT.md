# Native group

The two assigned files have K implementations for their module logic.
Both are complete at rung 2, covering 798 native_tables.rs lines and
524 presentation.rs lines. No files have highest rung 0, 1, 3 or 4.
No Rust test paths are assigned. The shared session owns publication
and release. The adapter supplies the typed edges to the other groups
and scene storage. Retain the Rust reference.

This run used Laser 91ed8193, Exact3 fa6a2bcc and rustc 1.100.1. Both reviews are
addressed in AUDIT-RESPONSE.md. The K-only build also ran from a
clean archive with all Rust sources removed. A second such archive
passed the complete K replay after adding the final Bézier cases.

* 95 replay tests on 540 vectors, including 95 wasm32 exports.
* Lean approved 956 sites in the library and 2,162 in the suite.
  Runtime guards remain at 713 and 798 sites respectively.
* All 18 base files match 006. The math comparison passed 400,064
  cases against libm 0.2.16.
* One million generated rounds including 920,292 autocomplete
  refusals, every Unicode scalar and 734 malformed UTF-8 inputs.
* 31 default, 4 no-std and 44 native scene observations with a
  separate negative control for each. The two constant observations
  compare all 256 masks. The 77 runtime observations count K calls.
* All 51 targeted faults produced failed tests. The release ABI
  comparison passed 70,352 cases in the shared differential path.

The first full run stopped when the Bézier mutation passed 59/59
tests. Adding opacity transitions and a direct conversion test
caught it twice. See AUDIT-RESPONSE.md for all audit cases. Separate
kmutate samples across all eight files refused 119 of 120 faults.
The remaining change writes the same zero bits. See
mutation-survivors.tsv for the argument.

The Settings scan's median paired K/Rust ratio was 1.544 and each
arm peaked at 1,536 KiB. See baseline.json for raw samples. The new
command store follows a compressed binary trie and uses bounded key
windows with 64-bit offsets. Its separate size trial compared 51,764
lookups. At 20,000 distinct names the K adapter took 8.088 ms to
insert them, and Rust took 5.899 ms in this trial. The 4 GiB crossing
used simulated offsets. Plan and mounted property spans still use u32
offsets. Allocator failures were not compared. Measurements are for
Linux. The no-std probe ran on the host. Apple targets and the BSD
time path remain untested here.

## Integrated result

The full `./check.sh` exited 1. Stock Rust and the K adapter each
exited Cargo with code 101. Their 489 test outcomes matched by
package, test binary, name and result. In each build exact-core-plan
had 457 passes and one failure. Its dependent exact-core-cost had
25 passes and six ignored tests.

The sole failure was `app_and_declared_fixture_plans` at
`engine/core-plan/tests/census.rs:344`. Both runs emitted the same
603-line ledger byte for byte. It contains 83 apps and 103 plans,
including `frame` and `web-fixture/routes/appearance`. The pinned
ledger expects 81 and 101. The failure blocks rung 3. The tests,
expected ledger and Rust source tree remain unchanged.

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    error: test failed, to rerun pass `-p exact-core-plan --test census`
    RuntimeError: Integration failed ['stock', 'adapter']

See evidence.json for the command results and census hashes, and
BLOCKERS.md for the Rust-only reproducer.

## Shared build

The eleven-group join at 513a16a27 passed laser check with zero
diagnostics and no changes outside native. See NOTES.md.
The repository’s `npm run check` passed, including 22/22 repository budget
checks and 2,089 references across 310 LLP documents.
