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

## Checks

* Native release build with Lean approved 275 of 483 sites. The other
  208 retain checks. A separate five-group build of 205 joined sources
  had 7,421 approvals and 4,462 residual checks.
* All 360 core cases and 89 Swift pairs passed on each of native O3,
  ASan/UBSan, Pilot and Wasm. The Rust oracle supplied 344 patch cases,
  the sorted file set, 240 retired names and 248 rows over 29 files.
  The table and Debug escape ranges matched the pinned reference.
* One million generated comparisons matched, including 923,558
  refusals and a separate UTF-8 sample per iteration. All 17 staging
  outcomes matched the original module.
* All ten binding bypasses and ten targeted faults were rejected. Of
  20 sampled kmutate edits, 18 were rejected. The two equivalent edits
  are explained in mutation-survivors.tsv. The sweep sampled at most
  five faults per implementation file. The literal table had no token
  candidates and received a targeted retired-name change.
* All 18 assigned Rust cases passed. The two seed tests used the
  adapter. The 9 and 7 wave cases ran on a private iOS simulator with
  no skips. Their Rust tests make independent edits. K processed 210
  Swift compiler inputs with 50 recovered hunks. Unchanged inputs and
  assembled probes also went through K before Swift compilation.
* The dependent exact-macos library passed 13 tests with one ignored.
  It links the adapted Apple tool. Those tests do not directly invoke
  the seed API.
* I ran the stages of check.sh separately, including its build and
  bench modes. The library failure below keeps the default check red.
  The unfiltered library targets and the assigned integration binaries
  are the scope of this run. Other groups own the remaining binaries.

## Failures and reruns

The first K-linked exact-apple-tool library run returned exit 101.

    test result: FAILED. 423 passed; 2 failed; 43 ignored; 0 measured; 0 filtered out

The prebuilt image stamp failed with "fatal: not a git repository".
The pinned archive lacks Git metadata. After git init in the scratch
tree the exact same test passed, 1/1. The checker initializes scratch
Git metadata on fresh runs.

The other failure is ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result
at apple/tool/src/ratchets_tests.rs:119. Both the original Rust and
adapted binaries reproduced exit 101 in isolation.

    Swift has 23066 lines, ceiling 23000; reduce its source

Changing the Swift files or their ceiling is outside the assignment.
This blocks rung 3. The evidence keeps both failures.

The npm run check gate reported the following.

    budgets: spawnSync node ETIMEDOUT
    caps tests: spawnSync node ETIMEDOUT
    issues: spawnSync node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    5 check(s) failed in 60.15s.

All four commands passed separately. Budgets checked seven categories,
caps tests passed 22/22, issue format passed and ref-check found zero
errors or unchecked refs in 328 LLP documents and 2,169 references.
The initial benchmark linker error "ld: library 'seeds' not found" was
fixed by using the computed absolute scratch directory.

## Adoption

Keep shipping Rust. In eleven rotated release pairs on Head.swift, K took
3.28 times the prepared Rust time (95% bootstrap interval 3.01–4.04).
It took 0.049 times the free function time including JSON loading.
Integrated staging took 0.93 times Rust (0.69–1.35). This leaves parity
unresolved. Process peak RSS was 4,358,144 bytes for the combined
harness. Raw timings are in bench.json. No adoption or independent
review. The lane prohibited reviewers, leaving Astra 6.3, Fable and
Neon seats open.
