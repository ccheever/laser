# Apple tool seeds

Four assigned files total 2,940 Rust lines. All four reached rung 2.
The source file accounts for 189 lines complete under the shared
interface. All three test files replay, accounting for 2,751 lines.
No rows are at rungs 0, 1, 3 or 4. The coordinator assigns rung 4.

[Coverage](coverage.csv) lists the files. [The audit response](AUDIT-RESPONSE.md)
connects G1–G7 to code and checks. See [evidence](evidence.json) for
commands, input digests, test results and the original Rust control.
[Research](research.md) covers the performance gaps, limitations and
earlier runs. No shared files or Rust test sources were edited.

## Scope and ownership

K owns the registry, queries, replacement, diagnostics, release emitters,
staging decisions and cleanup. The host supplies storage and executes
individual file operations and K's range moves. The caller retains the
public Rust types. The JSON input is constant and its K representation is
checked against the actual crate. General-purpose Serde deserialization
of arbitrary third-party formats is outside this interface. The only
external K dependency is the exact snapshot 007 text module.

The two wave suites make their own Rust edits. They exercise the K patch
library through the compiler-input proxy. K must recreate the exact bytes
before real Swift compilation. This evidence covers 47 distinct edited
pairs with 50 hunks and 42 unchanged pairs. It does not establish that
the tests use the production registry. The live run requires macOS.

## Audit checks on Update 7

* Compiler 3214567e built the standalone library without a Rust tree.
  Lean approved 411 of 705 sites. The other 294 retain checks.
* The oracle regenerated 344 Rust patch vectors and verified the fixed
  table, its 240 retired names, 248 patches, 29 files and 1,831
  Debug escape boundaries. Every native O3, ASan/UBSan, Pilot and Wasm
  run passed 398 core checks and 89 wave pairs, 487 cases per arm.
* The original million generated applications included 923,558 refusals.
  A second million edited registries included 708,823 refusals. The new
  population also compares sorted file names, membership and paged
  application. One million raw UTF-8 samples and one million initial path
  transitions for each of three staging functions matched. All 17 real
  filesystem fixtures matched in both ordinary and forced-paging modes.
* Fourteen binding bypasses and 21 targeted mutations failed the checks.
  The exact-fit M3 edit failed its own assertion. The seven-file kmutate
  sample rejected 199 of 209 edits with no timeout. All ten remaining
  edits are [equivalent](mutation-survivors.tsv). The earlier parent
  check and audit M9 also have entries. The unchanged five files retain
  their sweep records from this compiler. Staging and wide edits were
  reswept on their new tests.
* The two original seed cases passed in the adapter-linked library.
  All nine first-wave and seven second-wave simulator tests passed
  without skips. The live trace had 58 and 152 Swift observations
  respectively. The dependent exact-macos library passed 13 tests
  with one ignored.

The separate replay-only command returned zero. The complete and
portable-only reports matched after omitting elapsed milliseconds.
A scan found a single claim for each assigned file across 703
coverage tables after the final merge.

## Limits and handoff

The new K jobs use u64 byte positions across u32 windows. Tests force
small windows and simulate reads, moves and output sizes above 2^32.
The [separate native run](large.json) compared a 4 GiB registry field,
a six-byte match at offset 2^32 and a sparse 4 GiB + 1 file. The
resulting text and the 90-byte staging refusal matched Rust. Peak
process RSS was 12,887,719,936 bytes. Path arguments remain u32 loans.
An anchor too large for even the maximum search loan can require
multiple window comparisons per candidate.

The unmodified lead join at e8e8008207 failed outside this group.

    apple_join.lsrk: K line 27053: [LSR0102] unknown K function `base_toml_get`
    apple_join.lsrk: K line 27126: [LSR0102] unknown K function `base_toml`
    apple_join.lsrk: K line 27771: [LSR0102] unknown K function `base_toml_sorted`

The two readers now have identical hashes. With their shared names
kept in scratch, all 355 sources from 12 groups built with 13,879
of 21,698 sites approved. The subsequent merge resolved this upstream. At
03cc742837 the unmodified lead join built 384 files in 12 groups,
with 14,160 of 22,153 sites approved on both native and Wasm. The
joined Wasm smoke test found 652 exports and made five calls. The
shared declarations and seed files did not change in that merge.

The Update 7 repository gate reported

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.01s.

After merging 03cc742837 the gate timed out on cap tests, issues
and LLP references. It reported "4 check(s) failed in 60.03s."
All four commands passed independently. The budget check covered seven
categories, 22 cap tests passed, issue format passed and ref-check
reported 337 LLP documents and 2,305 references with zero errors or
unchecked references.

## Failures and reruns

The first complete run after adding paged staging used two working
trees with shared Cargo output. The checker returned 4. All simulator
tests and the dependent passed, but Apple reported

    test result: FAILED. 423 passed; 2 failed; 43 ignored; 0 measured; 0 filtered out
    UIKit cannot present Canvas {"rectangle"}: the data crate did not build:
    error: package collision in the lockfile: packages exact-canvas v0.1.0

Cargo found one package path under each scratch checkout. Both cached
carrier libraries embedded the first tree's CARGO_MANIFEST_DIR. The
checker now isolates Cargo output by checkout, including the original
Rust control. The exact failing test passed 1/1 in the affected
checkout after isolation. The rebuilt carrier archive in each checkout
contained only its own root. The second failure was the Swift ceiling.


The final K-linked exact-apple-tool library run returned exit 101.
Both assigned tests, the launch fixture and the image stamp passed.
Only the Swift line ceiling failed. The checker preserved the failure and returned exit 3.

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

Keep shipping Rust. The [raw paired comparison](bench.json) measured
3.55 times prepared Rust on Head.swift All (95% interval 3.49–3.60),
0.059 times the free Rust function (0.054–0.059), and 0.69 times
Rust on development staging (0.49–0.79). The repeated-prefix case
at 2 MiB and 8 KiB took a median 2.74 ms in K and 1.45 ms in Rust.
Peak process RSS was 17,252,352 bytes across both implementations
and the harness. The faster staging sample does not resolve the
prepared-registry regression. The lane excludes external reviewers,
so Astra 6.3, Fable and Neon seats remain open.
