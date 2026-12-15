# Apple tool seed lane

Four files and 2,940 Rust lines reached rung 2. One production file
(189 lines) is complete for the embedded registry. All three Rust test
files (2,751 lines) replay. Rungs 0, 1, 3 and 4 have zero rows at their
highest rung. [Coverage](coverage.csv) and [evidence](evidence.json)
give the paths, compiler and Rust pins, commands and results.

K owns the table, edited registry queries, match counts, diagnostics,
replacement, Swift release emitters and staging state. The host lends
windows, runs filesystem requests and adopts the returned values. No
shared record changes. The only external K copy is base 006 text.
The adapter exposes the pinned registry and editable fields. It omits
the derived Serde interface for other formats. See README.md for the
u32 frame limits and research.md for the ownership and measurement notes.

## Update 6

The lead's integration branch still had the hook-only commit 8c5adb717.
The lane's own coverage had no partial, adapter or untouched files.
No row changed status or rung in this pass. The 189-line source row now
also has K-owned diagnostic text for invalid frames, invalid UTF-8,
zero writes and the three protocol refusals. The adapter checks order
before converting K's sorted distinct names into Rust's required set.
It performs open, read, write, close, mkdir and metadata calls. No
compiler limitation holds back a file. No float parameters occur here.

## Checks

* Native release build with Lean approved 286 of 494 sites. The other
  208 retain checks. A separate five-group build of 205 joined sources
  had 7,432 approvals and 4,462 residual checks.
* All 366 core cases and 89 Swift pairs passed on each of native O3,
  ASan/UBSan, Pilot and Wasm. The Rust oracle supplied 344 patch cases,
  the sorted file set, 240 retired names and 248 rows over 29 files.
  The table and Debug escape ranges matched the pinned reference.
* One million generated comparisons matched, including 923,558
  refusals and a separate UTF-8 sample per iteration. All 17 staging
  outcomes matched the original module.
* All 11 binding bypasses and 11 targeted faults were rejected. Of
  20 sampled kmutate edits, 18 were rejected. The two equivalent edits
  are explained in mutation-survivors.tsv. The sweep sampled at most
  five faults per implementation file. The literal table had no token
  candidates and received a targeted retired-name change. The initial
  sweep after changing stage.lsrk reported "5 seeded, 0 refused, 0
  timed out, 5 SURVIVED". Five new boundary tests rejected those same
  five faults. See [before and after](oracle/stage-mutations.tsv).
* All 18 assigned Rust cases passed. The two seed tests used the
  adapter. The 9 and 7 wave cases ran on a private iOS simulator with
  no skips. Their Rust tests make independent edits. K processed 210
  Swift compiler inputs with 50 recovered hunks. Unchanged inputs and
  assembled probes also went through K before Swift compilation.
* The dependent exact-macos library passed 13 tests with one ignored.
  It links the adapted Apple tool. Those tests do not directly invoke
  the seed API.
* I ran the unchanged ./check.sh before edits. Its evidence is at
  5d5ea4350. After edits I reran the stages separately, retaining the
  same-pin mutation results of the four unedited production files
  per Update 6. The library failure keeps the default check red.
  The unfiltered library targets and the assigned integration binaries
  are the scope of this run. Other groups own the remaining binaries.

## Failures and reruns

The final K-linked exact-apple-tool library run returned exit 101.
Both assigned tests, the launch fixture and the image stamp passed.
Only the Swift line ceiling failed. The checker preserved the failure.

    test result: FAILED. 424 passed; 1 failed; 43 ignored; 0 measured; 0 filtered out

The first K-linked library run in the earlier port also returned exit 101.

    test result: FAILED. 423 passed; 2 failed; 43 ignored; 0 measured; 0 filtered out

The prebuilt image stamp failed with "fatal: not a git repository".
The pinned archive lacks Git metadata. After git init in the scratch
tree the exact same test passed, 1/1. The checker initializes scratch
Git metadata on fresh runs. The stamp passed in the unchanged Update 6
run, which also reported 423 passed, two failed and 43 ignored. This
time the second failure alongside the Swift ceiling was in
launch::tests::any_refused_launch_is_one_refusal_with_its_fix.

    assertion `left == right` failed: held
    left: "the phone refused the launch, or the app ended before its mark; unlock the phone, check the cable and that both products are installed"
    right: "a launched app did not end itself after its mark, so its round is refused; end it on the phone and run the reading again"

The same launch test passed on its own in both binaries without timeout
changes. The unchanged checker wrote its evidence and raised
"RuntimeError: exact-apple-tool incomplete, see evidence.json". The
outer zsh wrapper also rejected an assignment to its read-only status
variable after the checker exited. The saved log contains the checker
traceback.

The other failure is ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result
at apple/tool/src/ratchets_tests.rs:119. Both the original Rust and
adapted binaries reproduced exit 101 in isolation.

    Swift has 23066 lines, ceiling 23000; reduce its source

Changing the Swift files or their ceiling is outside the assignment.
This blocks rung 3. Earlier failures remain in commits 6acf5fa0c and 5d5ea4350.

The npm run check gate reported the following.

    budgets: spawnSync node ETIMEDOUT
    caps tests: spawnSync node ETIMEDOUT
    issues: spawnSync node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    5 check(s) failed in 60.15s.

The Update 6 retry cleared budgets, then reported ETIMEDOUT for
caps tests, issues and the LLP check with "4 check(s) failed in 60.05s".
All four commands passed separately. Budgets checked seven categories,
caps tests passed 22/22, issue format passed and ref-check found zero
errors or unchecked refs in 328 LLP documents and 2,169 references.
The initial benchmark linker error "ld: library 'seeds' not found" was
fixed by using the computed absolute scratch directory.

## Adoption

Keep shipping Rust. In eleven rotated release pairs on Head.swift, K took
3.32 times the prepared Rust time (95% bootstrap interval 3.29–3.40).
It took 0.056 times the free function time including JSON loading.
Integrated staging took 0.59 times Rust (0.26–2.79). This leaves parity
unresolved. Process peak RSS was 4,341,760 bytes for the combined
harness. Raw timings are in bench.json. No adoption or independent
review. The lane prohibited reviewers, leaving Astra 6.3, Fable and
Neon seats open.
