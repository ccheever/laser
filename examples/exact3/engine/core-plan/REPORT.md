# exact-core-plan lead

The port remains partial. The pin is Exact3 fa6a2bcc with Rust 1.100.1
and the current compiler is 3214567e. The frozen interface has 90 records, 473 public
integer fields and 910 inventory entries. Native and wasm32 each
certified 181/181 sites in the import graph. The native three-arm
test passed 1/1 and Node passed the same exchange. Both native
owners import shared types. Executable owner helpers still need a
join. A mutable arena loan across ordinary modules now works. See BLOCKERS.md.

## Coverage

All 115 paths remain in their original groups. The lead keeps session
with 6,581 production K lines. The index handoff preserves 1,770
production K lines in place. All 21 other groups are open and every
group is ready. Shared modules contain 2,845 production lines.
Eighteen collaborator directories have landed through 6af607bf61. The
lead answered their notes without changing the shared layout. All
521 vendored K files and four bridge files match upstream. All
55 group base copies match snapshot 007. See LEAD-NOTES.md.

| Highest rung | Files | Physical Rust lines | Status |
|---|---:|---:|---|
| 0 | 13 | 7,949 | Untouched test files |
| 1 | 21 | 9,537 | 10 partial and 11 replayed test files |
| 2 | 81 | 39,912 | 34 complete, 36 partial and 11 replayed test files |
| 3 or 4 | 0 | 0 | No integrated or audit credit |
| Total | 115 | 57,398 | 34 complete, 46 partial, 22 replayed and 13 untouched |

The brief counts a trailing empty split on every file, 57,513 lines.
Run `python3 -B oracle/ledger.py --all` for all physical counts at the pin.
The Rust line totals include the unported portions of every partial
file. The K index owns its tree, keys, generations, edit journal,
window calculations, previews, anchors and work counts. The caller can interleave sparse preview loans over a
read-only tree. Native handles now support those same loans. Some
refusal charges and allocation refusal parity remain open.
The session owner stores clocks, attachments, modal order, command
and journal queues, host frames and dense or sparse root tables. K can stage direct
writes, evaluate numeric, Boolean and bounded value actions and check one candidate derive.
K serializes the canonical clock and slot prefix, router and visit map, resource and mutation cells, modal names, timer deadlines and the scene in preorder.
A commit selects the first occurrence of each UTF-8 journal line.
The full evaluator, arbitrary values, hooks, inspection, mounted graph, resource and
layout turns still use Rust. See the two group READMEs.

## Checks
The earlier index and session checks through op 137 used 335a4d45.
The region join and 412-case replay used 3214567e.
The schema exchange also passed on 335a4d45. The clock comparison
and clock faults ran before both compiler changes.

| Check | Result | Scope |
|---|---|---|
| Lists group evidence | 823/823 on native and wasm32 | 16,190 replies over 815 plans, 173/176 mutations caught and three reported equivalent |
| Index scalars | 1/1 and Node | 54 Rust vectors |
| Index owner | 40/40 native and wasm32 | 2,490 operations in 35 traces plus five private tests |
| Native index surface | seven fingerprints, 18 thread samples, 187 membership operations, 505 measurement and geometry calls, 12 preview edits, two refused replacements and nine error displays matched | Original indexed, splice, resize and anchor observations |
| Session owner | 412/412 native and wasm32 | 11,240 operations in 329 traces, 82 private tests and one provider test |
| Session portable subset | Node passed | 293 portable cases before the timer store split |
| Native session adapter | 11,240/11,240 stock operations matched | Mounted plan, batch commands, timers, geometry, names, write sites and scalar actions |
| Joined graph | 39/39 | Eleven groups through op 141 on base 007 with the upstream static site archive |
| Repository gate | Passed | 22/22 budget tests, issue checks and 2,233 references in 328 LLP documents |

Lean certified 672/1,344 sites on the index trace, 7,180/9,806 on the
session trace through region handles and 9,271/16,042 on the joined helpers. Focused replay evidence is separate from the
older full evidence. Seven targeted mutations for replacement and
splice work and four more for the end buffers and resize failed as expected. All ten preview mutations and eight measurement and splice mutations were detected. All eleven
targeted end, rollback and visit mutations were detected. All five error formatting mutations, seven resource visibility changes, six page failure changes and two journal rollback changes were caught. The earlier 1,059-call command slice
caught all 87 seeded mutations. All nine site and role mutations and eight write-site mutations were caught. All eight payload mutations were caught on 9d7587d8. All 53 canonical encoding mutations were detected. All nine component mutations, nine observer mutations, eight argument mutations, six guard mutations and 12 walk mutations were caught. All five preorder mutations were caught. The 3,866-call mounted harness observed 227 parameter checks, 18
numeric actions and 31 stores, six nonempty journal batches, 21 journal
views, 50 geometry
calls, 589 name lookups including 273 resource, page and mutation queries,
56 resource visibility decisions, 100 failure target selections, 23 failure observer events, 101 walk steps, 20 component chains, four component arguments, 14 guard entries, 116 write-position reads, 14 timer snapshots, 45 completions,
111 canonical prefixes, 101 each of the router, graph cell and modal/timer sections,
25 scene visits, 38 canvas and design steps, 26 surface requests, 60 window pages, 24 terminal rows, 194 site lookups, 10 role queries, 20 handler queries, 105 payload decisions,
six dialog queries, six router checks, ten predicate drains and seven
named or full drains. See research.md for interim results.

The index stage of the full run from 5f310b60b on 9d7587d8
caught 146/146 mutations and matched all 2,117 mounted operations
in that snapshot. Its evidence.json records the census
failure with the same candidate hash in both configurations. Each
passed 457 plan tests and 25 cost tests, with six cost tests ignored.
The catalogue stage caught all 60 mutations and 44 bypasses.
Each side also passed 457 plan and 25 cost tests, ignored six cost
cases and failed only the census, with the same hash. I stopped
the older coordinator after catalogue to rerun on base 006.
The newer focused checks use the updated canonical encoder and observer. The
upstream data book still supplies its history and ticket map.

The mounted route and state tests passed 5/5 and 2/2. The mounted page failure test passed 1/1. With the clocks adapter
installed the original timer tests passed 3/3, expressions passed
4/4, regions passed 34/34 and events passed 3/3. Cost phases passed four, ignored one and held 153,952 bytes for
one row and 81,682,036 for 10,000 rows. The preceding overlay used
Rust gate evaluation and held 153,860 bytes for one row. The second manual build initially linked the two
owners with the same base symbols. Using the full runner's cps_
prefix corrected this. The full check at f871cbfb9 ran across a compiler change. I stopped
the outer runner after the index finished to avoid mixing pins. Its stock and
adapted plan tests each passed 457 and failed the census with the
same candidate hash. Both cost runs passed 25 and ignored six. The
older 1,774-call harvest in this snapshot matched. The later static
site overlay held 153,864 bytes for one row and 81,681,948 for
10,000 rows. It passed timers 3/3, expressions 4/4, regions 34/34,
events 3/3 and phases four with one ignored.

## Completed combined run at the earlier snapshot

The 57ddbe47c run stopped when the compiler changed. The next combined
run on 2f0700f0 used the ten groups at 9a723f226 and the 1,081-operation
lead session. All nine joined stages passed, with 4,206 of 8,408 sites approved.
The default check exited 1. The index detected all 84 mutations. Both unmodified and adapted
exact-core-plan passed 457 and failed the census. The candidate files
are identical. Both exact-core-cost runs passed 25 and ignored six.
Stock held 149,600 bytes at one row and the overlay held 153,422.
All 1,081 mounted operations matched. Catalogue passed 41/41.
The bytecode group passed 482 and ignored six across both packages on
each side. Its single failure on each side was the same census. The
files and test results matched. Clocks passed 1/1 schema and 40/40
on both native and wasm32. It detected 12 mutations. The stock
census and the adapted plan run failed the same census with identical
output. The latter also passed 457 tests. The adapted cost tests
passed 25 and ignored six. Paint passed native and wasm32 replay.
Its stock tests repeated 457 passes and the census failure, and 25
cost passes with six ignored. Both adapted builds failed before tests
with a missing paint_ffi.rs at engine/core-plan/src/lib.rs:470:52.
The shared Cargo target still contained clocks.rs. See LEAD-NOTES.md.
The isolated paint build from that snapshot failed with E0432 at
paint_field.rs:41. The newer adapter now imports the bindings in the
host build. A fresh isolated run of that adapter built the census and
produced a byte-identical candidate. Links passed 142/142 with 877
Rust vectors. Both plan suites passed 457 and failed the census with
identical output. Both cost suites passed 25 and ignored six. Display
passed 114/114 on native and wasm32. Its stock plan run passed 457
and failed the census. Its adapted suite repeated that count and passed
176 exact-engine-origin tests with two ignored. Both doctest targets
also failed with E0463 for missing dependencies. A separate Cargo
build used the shared target during this run. The new combined runner
isolates the Cargo target for every group.

The first focused session replay after the merge stopped at Cargo
exit 101 after waiting on the shared target. The truncated diagnostic
only showed a failed build. The isolated retry passed 61/61 and
81 portable cases. The older combined run failed at the same Cargo
step. Sites passed 1/1 over 113 vectors and detected one mutation.
Native passed 16/16 over 113 vectors and detected seven mutations.
Display matched 535 calls in 206 distinct scopes. Of 503 mutations,
497 were caught and five survivors explained. The extra survivor
at blocks.lsrk:47 is caught in the newer group's recorded sample.
The display totals in the combined evidence include the three manual
seeds. The original runner summarized one batch as one mutation. The
corrected totals come from the retained group evidence.

## Earlier failures and corrections

The mounted overlay initially reported E0425 at state/list/feedback.rs:762.
Routing that journal through K let it match 1,059 stock operations.
The unmodified expressions suite passed 4/4. The phase suite passed
four and ignored one, holding 153,984 bytes for one row.

The first two integration runs each had identical stock and adapted
outcomes. exact-core-plan passed 457 and failed the census, with
no ignores. exact-core-cost passed 25, ignored six and failed none.
The census outputs had the identical SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The third run had the same plan outcomes and stock cost result.
The six-arena overlay failed the one-row cost test, passing 24,
failing one and ignoring six. It held 156,072 bytes at a 155,000
limit, reproduced serially against 149,600 stock. Sharing queue
storage reduced the generated slot allocation by 2,128 bytes. The
fourth overlay also had a compile error E0061 in a private test. The
corrected install signature passed the focused installation test and
the compact queues passed all four active phases tests with 154,008
bytes for one row. The adapted harvest matched all 724 operations.
The fifth paired run again matched 457 passes and the single census
failure on each side. The dependent passed 25, ignored six, and failed
none on both. An additional overlay using the new numeric action
bridge matched all 775 operations with 17 actions and 30 stores
observed in K. The unmodified expressions suite passed 4/4 on it.
The default command returns failure.

Catalogue, bytecode, links and sites passed 1/1, 8/8, 8/8 and 1/1
respectively. The native default check reports a collision between the
executable words and ABI directory words. The separate native slice
passed 16/16 and caught seven mutations. An independent stock harvest
to scan_words matched all 113 native vectors. At d45a2a5d3 the links check
also fails. Its new column harness needs exact_core and exact_plan.
These failures and the clocks error are assigned in LEAD-NOTES.md.
The next links revision supplies both extra dependencies.

## Baselines

The recorded prefix workload had median paired elapsed K/Rust ratio
1.89 and process peak RSS medians 4608 KiB for K and 5376 KiB for Rust.
The modal workload had ratio 2.20 and peak RSS medians of 3840 KiB for
both. Each had nine measured pairs with matching checksums. The
measurements are noisy and include different boundary costs. Retain
shipping Rust.

## Blockers

The stock tests/census.rs:344 assertion reports
`census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
The ledger expects 81 apps and 101 plans. The pinned app tree gives 83
and 103 including frame and web-fixture/routes/appearance and changes
the apple-appearance counts. Neither fixtures nor expectations were
edited. The stock layout allocation and census errors and missing
clipboard fields in other dependent probes remain in research.md.
Rung 3 requires the passing reference and the missing linked paths.
The clocks standalone check at 95645d51d omits base_floor and
base_validate. Both are defined in the combined graph, which passed
all seven stages. Requested the standalone fix in LEAD-NOTES.md.
The clocks and native groups have since supplied corrections in
9a723f226. The clock replay now passes. The original census still fails. The lead is
integrating the remaining group work as it lands.
The K session uses one local core Constraints conversion. Persistent
wasm32 owner handles remain unavailable. A separate K observer now aggregates work per thread.

The second combined process started before the action reader landed
and its final build reported LSR0102 for ce_instruction and CE_BAD.
The current recipe selects the vendor definitions and the fresh joined
build passed. The upstream blank lines in three plan/semantics files
are preserved to keep vendor snapshots identical.

The earlier owner binding generator emitted an unescaped Rust 2024 keyword
for the regions parameter gen. The minimal example in BLOCKERS.md
fails on 2f0700f0. A separate native regions build and its Rust 2021
binding compile with the same vendored declarations. The minimal
owner now compiles at 9d7587d8 with positional argument names.

The first eleven-group build failed with “K line 3485: imports
require a native K project or a script entry”. The lead had left
the import in the shared decimal reader. Routing that reader
through the import check restored all ten build stages for the
eleven groups. The new lists check passed two tests on both
targets, matched one million generated inputs and caught its
third-length mutation.

The stock and adapted full index tests on base 006 each passed 457
plan cases and failed only the census. The two candidate files match
byte for byte. Both cost suites passed 25 and ignored six. Against a
155,000 byte limit, the adapted one-row run held 154,936 bytes and
stock held 149,396. This run used the 2,764-operation session snapshot.
The later visible-path adapter matched 101 walk steps and all 2,989
operations. The first helper name collided with the router and the
first overlay replacement matched two loops. Both were corrected
before the passing replay.

The completed index stage at the 006 transition caught 146/146
mutations and matched 2,764/2,764 operations. The two census
failures keep the stage red. The latest index evidence supersedes this snapshot.

The op 69 overlay passed the original design update and page
failure tests one each, as well as routes 5/5, state 2/2 and
regions 34/34. The cost phases passed four and ignored one.
One row held 154,936 bytes again. The helper build passed ten
stages. During the next catalogue run I overlapped separate
checks with two mutation workers and two Cargo jobs, exceeding
the four-process allowance. I paused the mutation workers to
restore the limit and separated those checks.

The shared traversal arena matched 3,031 mounted operations, routes
5/5, state 2/2, regions 34/34 and two focused original cases. Four
cost phases passed and one was ignored. One row held 153,318 bytes
and 10,000 held 81,681,964. The first test failed on stale site
bits. A later mutation survived on stale peek bits. Clearing those
words isolated the boundary and all twelve mutations were caught.
During the concurrent checks a scheduler resumed catalogue before
the separate canvas build had completely ended. I serialized
subsequent transitions between these checks.

K now checks typed action arguments in the mounted path. It matched
all 42 focused answers and all eight seeded mutations were caught.
One million generated values yielded 607,544 successes, 364,351
type errors and 28,105 nonfinite errors in each implementation.
Another 62,500 malformed loans were rejected. Four string boundary
cases passed. The mounted adapter checked 221 arguments, matched
3,074 operations, passed routes 5/5, state 2/2, regions 34/34 and
the two focused cases. The cost phases passed four and ignored one.
The readings were 153,880 bytes for one row and 81,681,964 for
10,000 rows. The initial Rust E0277 and K LSR0105 harness errors
and their fixes are in session/research.md.

The canvas stage passed 215/215 on both targets and the joined
build passed ten stages. Seven mutations were detected. One
million drawer queries and one million literal scans matched.
The stateless Boolean plan refused admission with evaluator.unlinked.
The static number and text plan returned no surfaces because the
three slots had no node site. The initial adapter build returned
E0599 on MountedState::is_some. I corrected the borrow with as_ref.

The catalogue stage on base 006 passed 89/89 on both targets over
5,367 vectors and caught 60 mutations and 44 bypasses. The two
plan runs passed 457 and failed the census with identical candidate
files. The two cost runs passed 25 and ignored six.

The session reads the declared window fields through core-data and
selects terminal sources through plan. One million page comparisons
and one million terminal filters matched. All ten targeted mutations
were caught. The new overlay matched 3,206 operations and passed
routes 5/5, state 2/2, regions 34/34, page 1/1 and design 1/1.
Four cost phases passed and one was ignored. The readings were
153,318 bytes and 81,681,964 bytes. The joined graph passed 10/10.


The lists evidence at 74a884c05 records 457 plan passes and one
census failure in each of stock and adapted runs. Both cost runs
passed 25 and ignored six. See lists/mutation-survivors.tsv for
three changes equivalent on the validated domain. The lead's prior
margin-only run passed 2/2 on both targets and caught its one mutation.

The op 75 run checked 458 writes, 12 derives and 22 replies in
the mounted plan and one million of each through the native ABI.
It matched 329,883 row visits in the generated cases. Native and
wasm32 passed 225/225, with all eight targeted mutations detected.
The overlay passed routes 5/5, state 2/2, regions 34/34 and five
individual cases, including 10,000-row matching. Four cost phases
passed and one was ignored. The retained readings were 153,318
and 81,681,964 bytes. The bytecode stage also started its parallel
workers while I was running focused checks. I paused the overlap
and serialized the subsequent stages within the shared allowance.

The op 76 adapter matched 3,301 operations and checked 248 orders
and 12 router positions. Both targets passed 227/227. The separate
native comparison matched all 1,000,004 ordered batches and detected
all five targeted mutations. The expanded lists graph joined in ten
stages. The new repository gate passed, including 22/22 tests and
2,233 references in 328 LLP documents.
The mounted checks passed routes 5/5, state 2/2, regions 34/34
and five targeted cases. The cost phases passed four and ignored
one, retaining 153,880 and 81,681,964 bytes. The new ticket
probe initially collided with the fold build in the shared Cargo
target and returned E0460 for exact_core and contract_syntax.
Serializing the Rust harvest fixed the probe. It passed 229/229
native cases. The next guard probe passed 233/233 native cases.
These are pending integration.

The ticket and guard replay now passes 233/233 on both targets,
with 3,450 operations. All 13 targeted mutations were detected.
The joined build passed all ten stages on base 006. K decides
whether to spend on a refused turn, when to run a derive and how
to stage the provider's guard verdict. The data book and predicates
remain outside this slice. The mounted check is pending.

The mounted adapter through op 82 matched 3,738 operations and passed
routes 5/5, state 2/2, regions 34/34 and seven targeted tests, including
the two ticket tests and 10,000 rows. Four cost phases passed, one
ignored, retaining 153,880 and 81,681,964 bytes. The harness observed
391 callback checks, ten demand batches and 20 mixed actions with
36 stores. All 16 targeted mutations were detected. Both targets
passed 238/238. The first fixture triggered analyze-read-after-assign,
the K buffer name out triggered LSR0002 and the inline replay copy
failed Lean cutpoint checking. See session/research.md and BLOCKERS.md
for the fixes. The 16:54 UTC merge remained at 74a884c05.

Work across owners now accumulates in K. Index replay passed 35/35
on native and wasm32 and matched all 18 observations on two threads.
All four counter mutations were detected. The joined build passed
all ten stages. Free disk space recovered to 18 GB before any new
cleanup. The full run resumed with the bytecode mutations.

The index now matches the original Debug spelling and work for all
seven fingerprints. Native and wasm32 passed 36/36, all ten targeted
mutations were caught and the eleven-group build passed 10/10.
The first replay failed the Lean cutpoint check described in BLOCKERS.md.
A separate kmutate run hit Errno 28 copying the intents fixture.
I removed disposable Cargo debug outputs in two retired temporary
combined builds. Their evidence, logs and the shared compiler caches
are intact. The four gate samples were refused. Both samples will be
rechecked with free space.

The 17:05 UTC merge still had 74a884c05. I released the finished
index and catalogue Cargo profiles in the current scratch replica.
The combined script now releases isolated build products after
collecting a group's results. The scratch isolation check passed.
The gate and intents kmutate samples passed on rerun with four
refusals each and no timeouts.

The op 84 overlay matched 3,866 operations, including 310 graph
reads and 42 ordinary derive callbacks. The other combinations
come from the isolated Rust receiver, fixed after E0308 and E0599
on an owned set. Both targets passed 240 cases and the targeted
suite detected all 11 changes. The overlay passed routes 5/5, state
2/2, regions 34/34, seven individual tests and four cost phases.
One cost case was ignored. The retained readings were 153,880 and
81,681,964 bytes. The eleven-group build passed 10/10.

The bytecode group on base 006 passed 463/463 and 467/467 expanded
cases on both targets and detected all 141 mutations. Both Rust
runs passed 457 plan tests, failed the one census case, passed 25
cost tests and ignored six. Both candidate hashes still start with
7158f7fd. The stage returned 1 for the failed package integration.
The toolchain changed during clocks and the joined owner build
reported a Lean cutpoint failure beginning with base_scale10.
The earlier stage results remain attributed to 9d7587d8.

## Clock contexts and compiler 91ed8193

Op 85 matched 240 comparisons and the mounted countdown staged two
of five calls. The initial Rust build failed with E0433 in turns.rs.
Qualifying the parent module fixed it. The adapter matched all 4,107
operations. Routes passed 5/5, state 2/2 and regions 34/34. Eight
individual cases passed including the midnight edge. Four cost phases
passed and one was ignored. The retained readings were 153,788 and
81,681,964 bytes. All eight targeted mutations were caught.

On Update 5 the standalone session and both replay targets passed.
The joined build passed all ten steps after refreshing the evaluator,
plan schema and launch sources. The previous mixed-pin clocks run
reported "rustc-LLVM ERROR: IO failure on output stream: No space
left on device" and a linker bus error building the dependent examples.
I released disposable ELF executables from older scratch runs. The
original failed log and compiler caches are retained.

## Settings and clocks retry

The clocks stage ran 48/48 tests on each target over 380 rows, refused
16 adapter skips and 16 mutations and matched 1.5 million inputs each
for math, text and keys. The mounted plan passed 457 cases, failing
only census. The stock census test and adapted output still agree
byte for byte. My first cost retry omitted CLOCK_ABI and failed at
build.rs:120. Restoring the original provider path gave 25 passed
and six ignored. I stopped the old combined coordinator after clocks
because its compiler pin changed during the run.

The settings probe initially reported "site lookup calls differ from
Rust" because the checker reused a local variable. After separating
the expectations, the mounted run matched 4,623 operations. The
original store saw the three loads and one accepted save. Nine
selected cases, routes 5/5, state 2/2, regions 34/34 and four cost
phases passed with one cost case ignored. The K replay passed all
246 cases per target and rejected seven mutations. The eleven-group
build passed all ten steps. The affected source files remain partial.

The settings overlay retained 153,880 and 81,681,964 bytes. The
17:34 UTC sync was unchanged. All 440 K vendor files and both
regions adapter sources matched. The frozen scratch tree now gives
sites the real repository gate, which passed in 13.56 seconds. A full
eleven-group rerun started on compiler 91ed8193 through op 86.

## Viewport sample and resize

The initial name cp_session_width conflicted with the queue reader
and produced LSR0102. Renaming it fixed the build. An incorrect
scratch target caused the first overlay to fail its directory check.
With the intended target the mounted calls matched 5,103 operations,
including 179 viewport initializations and four replacements. Routes
5/5, state 2/2, regions 34/34, nine selected cases and four cost phases
passed. One phase was ignored. The retained readings were 153,880 and
81,681,964 bytes. The replay passed all 258 cases on both targets and
all one million generated comparisons including 740,404 changes.

At 513a16a27 the two display rows returned to rung 2 after the
component-mode fix and 40 adapter entry checks. The group reports
122/122 on both targets, 499 of 503 samples rejected and four
explained survivors. Paint reports 76/76 on each target and 91
named faults caught. See research.md for the two sample survivors.
I refreshed eight K dependencies and the regions compiler wrapper.
All 440 K files and both regions adapter files match upstream.

The source sizing and initializer slice matched 5,711 operations,
including 170 graph sizes and 374 initializer decisions. Both targets
passed all 268 tests, with 2,800 of 4,105 trace sites certified.
Routes 5/5, state 2/2, regions 34/34, nine selected cases and four
cost phases passed. One phase was ignored. The retained readings
were 153,880 and 81,681,964 bytes. The evaluator refresh landed
during this check. The next session run will use the fresh provider
throughout. The complete eleven-group rerun remains frozen at op 86.

The op 88 join with the refreshed providers passed all ten steps.
Lean certified 5,910 of 11,602 sites.

## Guarded boot order and full-run allocation failure

Op 91 passed 283 cases per target, with 2,856 of 4,188 trace sites
certified. The generated run matched one million boot orders. All
6,073 mounted operations matched, including a two-derive boot with
a guard between them. Routes 5/5, state 2/2, regions 34/34, nine
selected cases and four cost phases passed with one phase ignored.
The retained readings were 153,788 and 81,681,964 bytes.

In the frozen op 86 check the stock plan passed 457 with the one
known census failure. The adapted plan passed 456 and failed two,
including the same census hash. The extra failure was at
state/list/work_tests.rs:356 in drawn_turn_work_counts_index_entries_and_allocated_bytes.

    1000000 append: [1, 0, 1, 521, 67155988] exceeds [1, 0, 1, 1024, 98304]
    1000000 prepend: [1, 0, 1, 517, 67176240] exceeds [1, 0, 1, 1024, 98304]

The parameter and write adapters both construct whole-list byte
vectors. The bounded loans passed the full op 93 retest below.

The op 86 overlay cost run passed 25 cases and ignored six. Its
retained readings were 153,788 and 81,681,964 bytes. The local
dimension helper has been retired. The core provider matched one
million comparisons against Constraints::from_points with 612,035
refusals. The session passed 283 cases on both targets and the
portable subset passed all 226 vectors.

The 18:01 UTC synchronization was unchanged. All 440 K files and
the two mounted regions sources matched. The op 91 join after the
constraint conversion passed 10/10 steps with 5,954 of 11,675 sites
certified, including the forced link of both owners and regions.

## Bounded list loans and resource comparison

The unmodified million-row test now passes. The two end edits
allocated 47,140 and 67,392 bytes against the original 98,304-byte
limit. The mounted check through op 91 still matched 6,073
operations and passed routes 5/5, state 2/2, regions 34/34, ten
selected tests and four cost phases with one ignored. The retained
measurements were 153,788 and 81,681,964 bytes. The entire adapted
suite is rerunning with the subsequent comparison and window changes.

The first new generator stopped at
`assertion failed: number_pages(&schema, mode, name, ty.0, &mixed).is_none()`.
A scalar declaration had correctly refused the outer list. The test
now checks that exact refusal and zero visits, plus the full fallback
and visit count for list declarations. All three million-case
comparisons passed. Number lists used multiple pages in 7,753 cases
and included 1,943 mixed inputs. Of the structural comparisons,
512,999 pairs were equal. The parent test selected 95,707 windows.
The native and wasm32 session each passed 289/289 tests through op 93.

The 18:15 UTC merge was unchanged. Through op 93 all ten joined
steps passed, with 5,990 of 11,738 sites certified. The mounted
portable run saw all four parent reads. The warm AppKit build stopped
at engine/core-plan/src/regions.rs:9:5 with E0463 for exact_core_regions.
A retry rebuilds the mounted dependency against the current ABI.

At 18:30 UTC the branch and compiler guidance were unchanged.
All 440 K files and both regions sources still matched upstream.
Through op 94 the session replay passed 291/291 on each target.
The 238 traces covered 6,293 operations alongside 53 private tests.
Lean certified 3,017 of 4,397 sites. The marked action fixture
checked ten pending slots and a duplicate through refusal and retry.

Recompiling mounted regions against the current archive restored
AppKit. All 6,275 op 93 operations matched the mounted adapter.
All ten viewport mutations failed their unchanged replay.

Through op 95, both targets passed 294/294 tests with 6,319
operations and 54 private checks. Lean certified 3,115 of 4,526
sites. Framed action resolution matched a million comparisons,
including 24,210 bindings and 105,255 depth or lookup errors.
The full suite running concurrently is the op 93 adapter.

At 18:40 UTC the integrated head and compiler notes were unchanged.
The op 95 join passed ten steps with 6,070 of 11,849 sites certified.
The op 93 mounted plan matched every stock test by name and outcome.
Both passed 457 and failed one. The only failure was the original
census at tests/census.rs:344. The two output files were identical
with SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The million-row test passed with 47,140 and 67,392 bytes on the
two end edits. This resolves the extra full-suite failure at op 86.

The op 93 dependent run matched all exact-core-cost outcomes,
25 passed and six ignored. The retained first revision measured
153,880 bytes for one row and 81,681,964 for ten thousand. The
root npm gate passed in 32.01 seconds with 22/22 budget tests,
issue format and 2,169 references in 328 documents over 47,024 files.

The first op 96 replay raised "pinned session vectors changed"
because the new journal trace went to stderr and the stock replay
combines that stream with stdout. The trace now requires the mounted
CP_TRACE_NUMBERS flag. The expected rows are unchanged. During an
overlapping AppKit build a scratch-only URL probe using saved direct
rustc flags hit E0460 for exact_core and contract_syntax. It passed
after Cargo restored the portable dependency set. The normal check
asks Cargo for dependencies separately before each rustc invocation.

The op 96 retry passed 296/296 on both targets with the unchanged
stock rows. All million generated comparisons matched. In 568,736
cases the graph cell was private and the test asserted that the old
value was never read. K reported 207,508 changes and 223,756 equal
pairs. The full set included 15,625 lists with 255 to 519 entries.

The 18:53 UTC synchronization was unchanged. All 6,319 operations
matched the op 95 mounted session. The marked action made five K
snapshot reads, including the empty post-commit read. The two
component invocations selected argument ranges (4,0) and (5,1).
Both tests of exact-core-link --test components passed unchanged
through this adapter. This is a focused dependent run.

The first op 96 mounted trace failed its harness assertion
"missing zero-sign change or private cell". The first turn gave
[(0,0), (1,0), (2,1), (5,4)]. The harness had assumed slot 3 for
the derive, missing the two reserved delivery cells. The corrected
check requires the private stop at 5 on turns zero, one, three and
five. The adapter and stock output are unchanged.

The op 96 mounted retry matched 6,338/6,338 operations. The
component tests passed 2/2 and the million-row work test passed
1/1 with the same 47,140 and 67,392 bytes. The eleven-group link
passed all ten steps with 6,072 of 11,851 sites certified.

The first op 98 replay stopped at "missing session replay results"
after 301/301 native tests passed. Its count included 244 traces
and 56 private tests but omitted the imported test_loc_policy. The
checker now enumerates provider tests separately on both targets.
No test or expected answer was removed.

## Window commands and latest index evidence

The corrected replay passed 301/301 native and wasm32. All million
selectors and million URLs matched the pinned Rust implementation.
The initial adapter install probe raised "substring not found"
because the new filter replaced a guard install marker. Installing
the guard projection first preserved both edits.

The frozen op 86 index stage has finished on 91ed8193. It caught
160/160 mutations and matched 4,623/4,623 mounted operations. The
new evidence.json preserves its failing result, "2 integration runs
failed or diverged. See rung 3." Stock passed 457 and failed the
census. The overlay passed 456 and failed the census and the end
edit allocation test. The full op 93 retest above confirms the fix
for the latter. Both op 86 cost runs passed 25 and ignored six.

The 19:09 UTC fetch found 513a16a27 unchanged. All 461 vendor K
files and the three adapter inputs matched upstream. The op 98
mounted replay matched all 6,485 operations including 31 URL
calls. Both dependent component tests and the million-row test
passed. The joined check passed all ten steps. Lean certified
7,484 of 14,657 joined sites.

## Resource and member callbacks

Op 99 passed 304/304 native and wasm32 and matched the original
ordering on one million generated batches. The mounted comparison
initially reported "unexpected K name lookups 589" because I reused
the name expectation variable for the answer sequence. The adapter
TSV matched byte for byte. After separating the variables I reran
all the assertions on the saved trace. All 7,509 operations, 589
names, three live ordinary answers and three page answers matched.
The separate recheck script first needed its missing Counter import.
The component and allocation tests were skipped by that early exit.

The op 99 join passed 10/10 with 7,508 of 14,688 sites certified.
The next index probe failed two cases, test_cp_exhausted and
test_cp_last_generation, both returning 697. K had reported
generation exhaustion before validating duplicate keys. The fix
preserves the error order, anchor and work count. The rerun passed
38/38 on native and wasm32 over 2,368 operations. All four seeded
faults were caught.

The op 102 replay passed 307/307 on both targets and matched a
million preparations including the saved pane query count. Mounted
execution matched all 7,613 operations. It consulted K 271 times
before settlement and 269 times each for saved styles and effects.
The unchanged component tests passed 2/2 and the million-row test
passed 1/1 with end edits still at 47,140 and 67,392 bytes.

The op 102 join passed 10/10 with 7,509 of 14,689 sites certified
on the index before the generation edits. The new mixed index test
reported "assertion left == right failed" on a fingerprint. Checking
every fingerprint localized the first difference from batch 49,
step 79 to step 73. A negative zero gap was kept in the row after
resize. After that fix the second failure was batch 768, step 83.
A refused splice restored the old tree head while Rust refilled the
previous leaves at the centre of the tree. K now reuses the candidate
nodes for that refill and preserves the exact rollback preimage.

The scratch vector append check initially raised AssertionError
because it still excluded the preceding two trace names. Excluding
only zero_gap and refill verified that all earlier answers stayed
unchanged. The retry passed 40/40 native and wasm32 and matched
all one million calls, including 156,977 refusals and 45,786 rollback
requests. The existing splice_reject_undo mutation now removes the
actual refill instead of the deleted estimate of its work.

The 19:24 UTC fetch merged 7ed7c602af. Bytecode now reports
code.rs at rung 1 pending its audit of optional arm equality,
Call decoding, guards and callback depth. The reduction of 1,000
lines at rung 2 is reflected above. The eleven-group verifier
passed. The lead session source is byte-identical to the op 102
replay. All 463 vendor files and three adapter inputs agree with
their providers. Three collaborator files still need base 006.
All five refill and signed-gap mutations were caught.

All ten joined checks passed at 7ed7c602af with the new index
and session op 102. Lean certified 7,525 of 14,756 joined sites.
The next slice moves the pending binding order and deferral queue
across the route guard boundary.

Ops 103 to 108 order ready bindings and retain deferrals in the
session arena. The native three-arm run passed 309/309. The
additional 99 operations include closing a pending set before
drain, reopening, and waking the same id again. The 19:39 UTC
fetch found no newer group or compiler changes.

The op 108 replay passed 309/309 on native and wasm32 and
the portable test passed in Node. The 8,192 generated batches
matched across 3,179,046 calls. They included 2,393,019 pops,
552,358 duplicate offers and 215,079 deferrals. The first run
recorded the boot and queue counts under one deferred key, so
the boot count overwrote the queue count in JSON. The checker
now separates them. A second run of the same seed with op 111
reported the queue counts above.

Op 108 matched 7,712/7,712 mounted operations. There were 273
opens and closes, 83 wake batches, 373 next requests, two deferrals
and five pass transitions. Both unchanged component tests and the
million-row allocation test passed. Append allocated 47,140 bytes
and prepend 67,392 bytes.

Ops 109 to 111 passed 313/313 native tests. A first isolated Rust
generator build reported "expected expression, found keyword fn"
at region_reference.rs:2. Moving the include to module scope fixed
the harness. All one million region trials matched. The wasm32
and mounted results in the table still refer to op 108.

All 68 targeted mutations covering mount through the changed-slot
journal and all 27 covering window commands through effects failed
replay as intended. The op 108 mounted plan suite matched all
457 passes and the same census failure with identical census bytes.

Op 112 passed 334/334 native tests and one million generated bodies
against exact_core_eval::run. The first owner build reported a Lean
cutpoint error. See BLOCKERS.md for the two-loop workaround. The
first synthetic action failed analyze-read-after-assign. Reading the
original slot before assigning it made the program valid. The first
generator plan had no slots and failed with "Malformed { pc: 3 }".
It now compiles a two-slot plan. An initial private test used the
reserved name out and failed LSR0002. The first native replay then
passed 315/316 with test_cp_session_value_actions returning 488.
The fourth operation tried to reopen a mounted session. Giving each
independent Rust launch its own K trace fixed the harness.

## Compiler 335a4d45

The 19:55 UTC sync merged b6a8643bd7. There were no new core-plan
group changes or requests. All 463 vendored K files and three adapter
files still match. The compiler switched at 19:45 UTC. I stopped
the earlier combined coordinator after its index stage to avoid
mixing pins. The op 108 overlay used the 91ed8193 archives. Its
cost suite passed 25 with six ignored, matching stock. Held bytes
for one and 10,000 rows were 149,600 and 81,677,684 on stock and
153,880 and 81,681,964 on the overlay. I removed retired standalone
test executables and the old combined index's disposable Cargo
profiles to recover space. Logs and compiler caches remain intact.

The first 335a4d45 schema experiment failed LSR0202 for unused
names. Selecting only used imports built CpSizeIndex and CpSession.
The separate exchange exercised 90/90 types and 473/473 fields,
181/181 verified sites on each target. The mutable nested record and
arena probe passed 1/1 three-arm and in Node. The first op 112
trace verification failed in cp_session_abi_trace. Splitting the
two new replay loops into helpers certified 4,838/7,777 sites.
See BLOCKERS.md for both reproductions and the owner import limit.

All 13 joined steps passed at b6a8643bd7 with both owners importing
23 shared records each. Lean certified 7,581/14,895 helper sites.
The index passed 40/40 native and wasm32 on 335a4d45 including
all 2,490 operations. The million-step sequence still matched with
156,977 refusals and 45,786 rollback requests. All ten queue faults
were caught. Value action root reads now use the same K pending
slot lookup as the original callback adapter.

The new full run on 335a4d45 froze 7a1f147452 with all eleven
landed groups through op 112. Ops 113 to 115 subsequently moved
the active action id into the K session. The standalone owner
built, the native test passed 335/335 and one million generated
history calls matched. The frozen full run excludes these last
three operations.

The 20:12 UTC merge was current at b6a8643bd7. The focused
session run on 335a4d45 passed 334/334 on both targets. The
subsequent op 115 join passed all 13 checks. The first isolated
launch could not locate ../../base. Supplying CP_BASE_DIR to the
scratch copy resolved the path. I also recovered 971,137,192
bytes by removing retired probe executables when shared free
space dropped under 3 GB.

Ops 116 and 117 moved direct primitive storage and submission
order into K. Public references still need a native value view.
The 8,231-operation suite passed 337/337 in three-arm tests and
337/337 on wasm32, which certified 4,902/7,854 sites. A separate
million-call run compared 2,217,522 pending values. The previous
marked_site fault matched three lines after the change. Extending
its context restored a single target. The mounted check for this
latest change is pending. The 335a4d45 full run reached the same
stock failure in app_and_declared_fixture_plans at tests/census.rs,
"census differs at line 1".

The repository gate initially failed cap:lines on session.rs at
1,772 lines against the 1,500 limit. Splitting the action and
publication adapters left 1,220 lines. The rerun passed, including
22/22 caps tests, issue formatting and 2,169 references in 328
LLP documents, with zero unchecked references.

The op 112 constructor extension passed 343/343 native and wasm32
with 8,266 operations. The wasm build certified 4,920/7,880 sites.
An initial nested-record fixture failed analyze-read-after-assign
on model. It now copies the original field before assigning model.
The two million generated actions agreed, including 1,500,000
record constructors. The mounted adapter has yet to exercise
these additions. The current stock cost run held 149,396 bytes
at one row and 81,677,684 at 10,000 rows. The stock plan census
still hashes to 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
I released this run's finished stock Cargo profile once the
overlay build started. Shared free space was then below 2 GB.

The 20:27 UTC merge was current at b6a8643bd7. Ops 118 and 119
use the plan value pool. The 8,286 operations passed 345/345
native and wasm32 with 5,101/8,238 certified sites on wasm32.
All 13 joined steps passed and the five new record faults were
caught. The first joined source duplicated PlanBytes and PlanRange.
The first pool build also truncated two functions, causing LSR0105.
Both projection issues are fixed. The million-case value pool run
matched the Rust decoder and slot model, including 51,663 refusals.
I reclaimed another 2,198,413,048 bytes from obsolete harvest programs.

The frozen full overlay through op 112 reached 456 passes and
two failures. Its census is byte-identical to stock. The other
failure is state::list::work_tests::a_replacement_in_the_kept_order_changes_its_rows_in_place
at state/list/work_tests.rs:577. The exact assertion was
"after.keys_compared - before.keys_compared <= 8". The value
action adapter decoded a directly stored parameter, losing its
row sharing. I am testing a repair with K reporting the source
of each unchanged loan.

K now reports the original request position when an action stores
a loan unchanged. On the repaired adapter, the unmodified
a_replacement_in_the_kept_order_changes_its_rows_in_place passed
1/1 for both 100 and 10,000 rows. The new session replay passed
346/346 in native three-arm testing and wasm32. The latter certified
5,118/8,265 sites. Both million-body comparisons checked the
source of each unchanged loan. The private test reverses distinct
inputs with identical bytes. Reusing an old scratch Rust target
first gave E0463 for exact_core_regions. Rebuilding the regions
crate with its current ABI exposed E0592 and E0034 for a duplicate
payload method. The pending value reader is now pending_payload.

Stock and overlay through op 112 both passed 25 cost tests with six
ignored. Overlay held 153,880 and 81,681,964 bytes. The first
mounted run matched all 8,209 operations. The isolated stock and
overlay Cargo profiles in this run disabled incremental compilation
and debug symbols for disk space. Debug assertions remained on.

The full index stage at 7a1f147452 refused 168/168 seeded faults
including the unit faults. Its evidence retains "2 integration runs
failed or diverged. See rung 3." The combined run continued into
catalogue. The newer mounted adapter through op 119 matched all
8,286 operations. It recorded 210 action starts, 477 attributed
stores, 24 value actions with 38 stores, eight pending batches and
three reads from the K value pool. The exact-core-link components
suite passed 2/2. The million-row allocation test passed 1/1.
These focused reruns do not replace the earlier full failure.


## Command execution and delivery

The queue-only run passed 349/349 on native and wasm32 with
5,201/8,411 sites certified on the wasm32 trace. One million
queue operations matched a reference vector including 107,035
exceptional loans. With command execution the replay passed
355/355 on both targets. One million generated action bodies
matched the Exact3 evaluator across two million commands and
26,465,565 bytes. All 13 joined checks passed at b6a8643bd7.
The focused replay refreshed both evidence files at bb54ed476d.

At bb54ed476d the adapter matched all 8,353 stock operations with
45 commands, one exceptional loan, 29 bounded value actions, 41
stores and six command instructions in those actions. The original
kept-order regression passed 1/1, the allocation case passed 1/1
and the components suite passed 2/2.

The full plan rerun in that overlay passed 457 cases and failed only
tests/census.rs:344. All outcomes and the census bytes matched the
stock run at 7a1f147452. The cost suite passed 24, failed one and
ignored six. The failure was the_first_revision_holds_what_its_rows_use
at engine/core-cost/tests/phases.rs:158. Output was "HELD first
revision: one row 156056 bytes, 10,000 rows 81684140, 8153 a row"
and "156056 bytes at one row". The one-row budget is 155,000.
This measurement includes the two new arenas for pending values
and the command cache. The six-arena owner failed the budget.

The 335a4d45 full run at 7a1f147452 finished catalogue. It passed
112/112 on native and wasm32 across 5,403 vectors, caught 74
sampled changes, both audit faults and 46 entry bypasses. Both
stock and adapted passed 457 plan tests and failed the census
with identical output. Each passed 25 cost tests and ignored six.
The group reports "Rust integration failed, see evidence.json".


## Combined command and dialog publication

K stages modal order and queued commands in one operation. Restoring
a command does not replay a modal effect. The traversal arena also
owns the delivered command prefix. A new private test suspends both
a document walk and a pending agenda across a drain. Both native and
wasm32 passed 358/358 and the 13 joined checks passed. The updated
one-million-step queue comparison checked modal counts and positions,
including 86,926 exceptional loans. Mounted calls matched 8,409/8,409
through 61 queued commands. Components passed 2/2. The kept-order
and million-row allocation tests each passed 1/1. The full overlay
suite passed 457 plan tests and failed the census with the same
case outcomes and candidate bytes as stock.

At 1d196be1f4 the full adapted cost suite matched stock with 25
passes and six ignored. The same allocator reported 154,968 bytes
for one row and 81,683,052 for 10,000 rows, 8,153 per added row.
That leaves 32 bytes below the one-row limit. The reduced owner
and on-demand caches saved 1,088 bytes. All four seeded delivery
faults were refused by the three-arm tests. The repository gate
passed 22/22 budget tests, issue checks and 2,169 references
across 328 LLP documents and 49,140 scanned files. The full
combined run resumed with bytecode. The plan census remains red.

## Pending values on first borrow

The session has 3,254 production K lines. Native and wasm32 passed
358/358 across 286 traces, 71 private tests and one provider test.
The wasm32 build certified 5,320/8,604 sites. Two million mixed
pending operations matched, including lookups after each operation.
Mounted replay matched 8,423/8,423, including nine pooled first
borrows and three pooled settlement reads. Components passed 2/2,
the kept-order regression 1/1 and the allocation test 1/1. This is
a focused result. The combined run still uses the earlier snapshot.

## Source size integration hold

The session adapter is now split by responsibility. In
`session/oracle/adapter/`, `session.rs` retains the session interface
and includes `action_bridge.rs` for action evaluation and pending
values, `publication.rs` for publication, `command_bridge.rs` for the
command queue and `journal_bridge.rs` for the journal projection.
The files are 1,039, 361, 275, 131 and 126 lines respectively.
The installer copies all four included files to the Rust overlay.

The other file above 1,300 lines was `session/oracle/generate.rs`.
It now has 1,056 lines. The 316 lines in `action_generate.rs` check
value execution, action attribution and pending writes. The harness
copies both it and `command_generate.rs` before invoking rustc.
Expanding the two new includes reproduced both previous Rust sources
byte for byte. Across the six requested extensions, the largest
file is now `session/oracle/adapter/overlay.py` at 1,218 lines.
All 282 tracked files in scope are within 1,300 lines. The repository
gate passed in 15.26 seconds. This includes all 22 budget tests,
issue formatting and 2,169 references in 328 documents across 49,142
files. The mounted adapter matched 8,423/8,423, including six journal
batches and 21 journal views. Components passed 2/2, the kept-order
and allocation checks 1/1 each.

The interruption ended the full 7a1f147452 run during bytecode.
A direct check of all 29 native seed locations found one missing
target, reproducing `AssertionError: op==38 and args[0]>=` for the
third row. The correction belongs to bytecode. See LEAD-NOTES.md.

The split at 0e414392be passed the full session replay on compiler
335a4d45. Native three-arm and wasm32 each passed 358/358 across
8,423 operations. The portable check passed 263 vectors. The
extracted action generator matched a million cases in each of
value execution, record construction, attribution, pending prefixes
and pooled writes. See `session/replay-evidence.json` for the
commands and counts.

The rebuilt adapter passed 457 plan tests and failed only
`app_and_declared_fixture_plans` with "census differs at line 1".
All outcomes and the census bytes matched the stock run. The
cost suite passed 25 and ignored six. Held bytes were unchanged
at 154,968 for one row and 81,683,052 for 10,000 rows.

## Calls in bounded actions

K handles length, isEmpty, includes, startsWith, endsWith,
indexOf, floor, ceil and round in the value action path. Includes
and indexOf currently accept text. Rounding accepts finite inputs.
The generic evaluator still handles unsupported cases. A million
calls matched, including UTF-16 indices, 100,000 list operations
and 95,383 negative zero results. Native and wasm32 each passed
387/387. The eleven-group build passed 13/13. Mounted replay
matched 8,554/8,554 with 57 value actions, 92 stores and six
commands. The two component checks and both the kept-order and
allocation checks passed. The full package results immediately
above apply to the source split before these calls.

## Shared interfaces on 335a4d45

At b6a8643bd7 the 34 entries in SEAMS.tsv cover 12 partial source
files and 8,726 distinct lines. The first entry, RootSettings, is
published and adopted by session. It removes the callback-order
dependency from five files containing 4,818 lines. Zero entire rows
freed so far. Admission, PlanRef, host objects, graph, evaluation
and other hooks still account for work in those rows. See EXPORTS,
NEEDS and LEAD-NOTES for the K calls and remaining provider loans.

The first installed version dropped registration and the stock
settings fixture failed with 12 instead of 13. After fixing the
installation order the mounted check matched 8,563 operations.
The focused control passed. All four adapter faults failed in the
original settings test, covering registration, load, replacement
of the K answer and save. Seven of seven targeted session mutations
were refused by the 388-case replay. Native and wasm32 passed the
same 388 cases before two further protocol checks were added.
The shared module refused 90 of 91 faults with zero timeouts. Its
only survivor is equivalent under the caller's checked preconditions.

The dependent component suite passed 2/2. Kept order and allocation
work passed 1/1 each. The adapted package matched all stock outcomes,
457 passing and one failing at tests/census.rs:344. The diagnostic
was `census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
The two outputs both hash to
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
Cost passed 25/25 with six ignored. Held memory was 154,892 bytes
at one row and 81,683,068 at 10,000 rows, 8,153 per added row.
The complete combined check remains red. At this revision the stock census and the
bytecode group's stale seed were open. No rung 3 credit.

The joined build passed all 17 steps, including the two owners,
whole archive link, four shared tests per target and the wasm32
contract checks for invalid phases and bounds. All 463 vendor
modules and three bridge files matched upstream at 21:45 UTC.

## Admission closes the first waiting row

`state/boot.rs` advances from partial to complete at rung 2. This
frees one file and 169 lines of the 4,818 waiting on RootSettings.
The shared admission pairing also serves `state/mount.rs` (1,222
combined lines before the promotion). The original weights in
SEAMS.tsv retain the overlap. The outstanding partial population
is now eleven files and 8,557 lines, including the rung 1 audit.

`shared/admission_types.lsrk` and `shared/admission.lsrk` use the
unchanged CpAdmitted record. The adapter resolves K-selected loans
to provider objects. PlanRef conversion, inspection of a linked
plan, the support checker and the actual mount remain separate
provider work. The cursor requests these operations, handles
refusals and publishes the selected plan, links, counts and store.
It selects the optional arguments on every subsequent launch.

The joined build passed all 20 steps. Session replay passed 393/393
on native and wasm32 with 316 traces, 9,117 operations and 292
portable vectors. All 554 original boot comparisons passed. Seven
live mounted option selections matched the unmodified module. Both
control runs passed. Seven of seven adapter faults failed in the
original settings test. The admission module refused 129/129
mutations and its session conversion refused 108/108. The settings
protocol refused 137/147. All ten remaining changes are equivalent,
with reasons in mutation-survivors.tsv. Mounted replay matched
9,117/9,117. The dependent components passed 2/2 and kept order
and allocation each passed 1/1. The updated package again matched
stock at 457 passes and the same census failure and hash above.
Cost passed 25/25, six ignored. Held memory was 154,892 bytes for
one row and 81,683,068 for 10,000 rows. The last merge at 22:00
UTC was already current. The compiler and vendor pins were unchanged.

## Dependency refresh at 549c1a092f

Eight more targeted admission and settings mutations failed in the
393-case replay. After the merge all 29 bytecode seed targets matched
exactly once. The group now claims code.rs complete. The clocks audit
returned both rows to partial. The 35 seam entries cover all 8,630
distinct partial lines. Boot remains complete.

The first refresh failed with LSR0105 for the u32 arguments to
cd_cell and LSR0102 for base_display. I stopped the obsolete combined
run during index, passed the checked u64 counts to the provider and
included base fields and number in the standalone owner. The new
joined build passed 20/20. The corrected combined run started at
22:14 UTC. No integrated credit is claimed.

## Image source selection and ordered reads

The session overlay adopts CpImageSlot and CpImageReads. Six waiting
files cover 5,282 lines. This removes one source of partial coverage
and advances no whole row. The heterogeneous graph, callback values
and external evaluator read loans remain separate work. The original
Scope::reads interface can replace the whole mutable set.

The 256 new Rust vectors carry all source choices and ordered keys.
The session passed 395/395 on native and wasm32, including 317
traces, 77 private tests and a provider test. The joined check passed
23/23. Both direct shared tests passed on both targets. The native
overlay matched 9,373/9,373 operations with 392 committed and 108
staged reads. All three live controls passed. The ten adapter faults
were caught, including all three in the guard-switch fixture. The
first all-reads skip caused an earlier out-of-bounds panic. The
narrower key-1 skip fails on [0] instead of [0, 1]. Both wrong source
and dropped candidate fail on [0, 1] instead of [0, 2].

The shared image sweep against the reference keys refused 65/72
mutations with five timeouts and two equivalent changes. The session
image sweep refused 50/53 with three equivalent changes. See
mutation-survivors.tsv and research.md. The 22 targeted read mutations
were all caught. The component suite passed 2/2, kept order and
allocation 1/1 each. The plan suite matched all original outcomes,
including the same single census failure and candidate hash. The
repository check passed 22/22, issue format and 2,233 references
in 328 LLP documents across 54,203 files. The 22:22 UTC merge was
already current. No compiler file changed.

Cost passed 25/25 with six ignored. The measured first revision held
154,984 bytes at one row and 81,683,068 at 10,000 rows, 8,153 per
added row. That leaves only 16 bytes below the one-row limit.
The combined snapshot through admission has a matching stock census
failure. I paused its index coordinator while the mounted checks and
the updated group sweeps use the four slots.

## RunLink and marked actions

The session overlay adopts CpRunLink and CpRunCall for six files
covering 5,282 lines. No additional whole row advanced. K decides
whether to call the scalar, value, linked or marked evaluator and
whether to publish the hook extras. Rust resolves the callback and
lends the plan, scope, steps and payloads. The first adapter build
failed E0277 because the default state required a default provider.
The absent provider now derives Default.

Session replay passed 398/398 on native and wasm32. The 11 new
operations include all three marked calls and eight linked and
absent outcomes. The joined check passed 27/27, including all
three RunLink tests per target and the wasm32 contract probe. The
mounted overlay matched 9,384/9,384 operations. It completed 39
scalar, 142 value and 150 linked evaluations. One marked action
trapped and two committed. All four live control runs passed and
all 13 skipped or replaced responses failed the original tests.
Components passed 2/2, kept order and allocation 1/1 each.

Nine targeted mutations failed. The session run module caught
38/38 and the shared cursor initially caught 100/103. Two weaker
preconditions were then caught by the new contract probe. The one
equivalent change is listed in mutation-survivors.tsv. The earlier
intent sweep refused 122/128 with one timeout and the mount sweep
216/229. The new buffer and parent probes refused another three
and five respectively. The two remaining intent and eight remaining
mount mutations are equivalent, with reasons in the ledger. I split
the K transaction tests out of session/oracle/private.lsrk into
transaction_private.lsrk to leave room for these checks.

Plan results again matched stock at 457 passes, one census failure
and the same candidate bytes. Cost passed 25, ignored six and held
154,984 bytes and 81,683,068 bytes for one and 10,000 rows. The
22:31 UTC merge was current. No rung 3 credit.

The repository check on this dispatch passed 22/22, issue format
and 2,233 references in 328 LLP files across 54,213 files. The
standalone regeneration with all boundary probes passed 398/398
for each target and all 292 portable cases. Its wasm32 build has
6,956 approved sites and 2,548 residual sites. The combined run
remains pinned to the earlier admission snapshot.

## Timer table publication

The new shared CpTimerWords and CpTimerEdit leave the existing
CpTimerSlot and CpTimerUpdate layouts intact. The timer storage
seam covers 5,164 lines in five files. It frees no additional
whole file yet. The session arena holds the live and pending
images and packed text. Rust lends the evaluator code and keeps
a projection of armed and next_ms for existing readers. The
session tests use 508 new calls including the launch and compare
every slot around all 32 subsets of five timers.

The first standalone wasm32 build tried to export a helper with
an Arena argument and failed. See BLOCKERS.md. After limiting
visibility in the join, the first 399 tests passed on both targets.
The joined build passed all 30 steps after adding reset and the
private protocol checks. The direct shared tests passed 3/3 on
each target. The ten targeted changes were all detected. The
first mounted kept-order test passed. The full standalone replay,
broader mutation sweep and the remaining mounted checks are pending.

The 22:57 UTC merge was current. The combined admission snapshot's
stock cost run passed 25, ignored six and failed zero. The index
coordinator remains paused during these timer checks to fit the
four-process budget. Earlier in the lane a scheduling overlap
briefly exceeded that budget. I corrected the scheduling.

### Timer adoption

The mounted run matched 9,892/9,892 calls byte for byte with hash
fc70933f6aa2db972125705b9c2c5156286b7fa6b2d08be6b2622fc2d17ff4ea.
K published 21 timer batches with 15 changes. Components passed
2/2, kept order and allocation 1/1 each. Five original control
runs passed. All 15 faults failed as expected, including both
timer faults at the original state.timers[1].armed assertion.
The adapter held back publication for one and replaced the K armed
field with zero for the other. The storage seam is adopted.

The first focused protocol sweep caught 121/131. The ten remaining
changes were all caught on rerun after testing maximum widths,
malformed headers and discarded batches. The owner dispatch check
also exercises the mounted gate and the neighboring opcode. The
shared table sweep is running separately. The repository check
passed 22/22, issue format and 2,233 references in 328 LLP files
across 54,221 files.

The dispatch sweep caught 9/10. Changing the first table opcode
from 129 to 128 had no effect on that version. This dispatch was replaced by the two-owner gate.
The plan run passed 457 tests and failed only the original census.
Every outcome and the candidate bytes matched stock. The 23:08 UTC
merge was current. Additional typed turn, instance and template
loans needed by the next callbacks are in NEEDS.md.

### Computed style interface

Published CpStyleCall and the binder, reply, application and design
edit operations. Four rows with 4,649 lines use this callback. No
new complete file. Both direct shared tests passed on native and
wasm32. The session prototype adds 768 differential calls through
the stock Scan::literal, mount condition and StyleUnit::prepare.
It passed 402/402 on both targets and the join passed 33/33. The
first wasm32 trace failed to prove cp_session_replay. Factoring
the loan dispatch into its own helper restored verification with
7,095/9,720 approved sites. All ten targeted mutations failed.
Mounted adoption and the remaining sweep are pending.

### New timer cost failure

The first timer overlay at ed9663e21f failed the original
exact-core-cost test the_first_revision_holds_what_its_rows_use
at engine/core-cost/tests/phases.rs:158. Output was
`HELD first revision: one row 155844 bytes, 10,000 rows 81684132, 8153 a row`
and `155844 bytes at one row`. Stock passed 25 and ignored six.
The adapter passed 24, ignored six and failed this one. The limit
is 155,000 bytes. A new persistent arena charges an inline block
even when the session has no timers. Both the session and a new
separate CpTimerStore compile. The revised overlay is under test.

The CpTimerStore variant passed the unchanged phases suite 4/4
with one ignored. The first revision held 154,892 bytes for one
row and 81,683,068 for 10,000 rows, 8,153 per added row. CpSession
now checks whether the session is mounted and requests the private
store with reply 137. The native session never allocates a timer
store for a plan without timers. Release follows the last session
loan. The mounted and full cost reruns are in progress.

### Timer cost recovery and dependency refresh

The two-owner path passed all 25 cost tests with six ignored,
the two component tests, kept order and the allocation test. It
matched 9,892/9,892 mounted calls. All five original control runs
passed and 15/15 injected faults failed in their intended tests.
The adapted plan suite and stock had the same 457 passes and the
same census failure, with identical candidate bytes. The two-owner
joined build passed 31/31 steps. The new session/timer_gate.lsrk
sweep caught 16/16 including both endpoints. The old dispatch and
its equivalent mutation are gone.

Native passed 400/400. The first wasm32 run stopped at the
cp_session_replay cutpoint with 6,743 of 9,706 sites certified.
I moved admission, image and evaluator probes into a small loan
dispatcher and ran both targets again. Both passed 400/400 and
wasm32 certified 7,080 of 9,706 sites. The checked-in replay
evidence at this step records the earlier single-owner full
harvest. The two-owner counts here are from the direct replay.
The initial shared table sweep caught 342/406 with three timeouts
and 61 survivors. Follow-up tests are in progress.

The 23:23 UTC merge brought no new group changes. Compiler update
6 remains current. All 488 provider modules and three bridge files
match their owners, including the new core style and plan table
interfaces. The live loan requirements remain in NEEDS.md.

### Style application on the two-owner session

Both native and wasm32 passed 402/402 with the optional timer
store. The join passed 35/35 including the contract that rejects
kind 3. I verified the joined source and owner definitions match
the refreshed checkout byte for byte. The session sweep caught
41/42. The shared sweep caught 85/87, with another caught by
the added contract. The two equivalent changes are listed in
mutation-survivors.tsv. The ten hand-picked faults also failed.

The first mounted run stopped at ModuleNotFoundError for style_inputs
in the package import. I corrected the standalone and package imports.
The live plan registered two ordinary declarations and one paint
declaration. It applied each three times, at mount and on both
toggles. The four waiting files cover 4,649 lines and stay partial.

The style overlay matched all 10,660 calls. Its trace hash was
7adada64193ac3adb31abd9ff6c4396b70e81a84d29a250eadd08fe084124796.
Components passed 2/2, kept order and the allocation test 1/1
each. Six controls passed. All 17 injected faults failed in the
original tests. Both style faults failed at tests.rs:893, one
with "skipped style binding" and the other with
"core boot refused: Refused(Fault(InvalidPlan))". BoundStyle
application is adopted. The package checks are still running.

### Mounted region handles

Published shared/mounted.lsrk over the original CpMountedRegion
and CpRegionChange layouts. Both direct tests passed on native
and wasm32, including whole replacement, patch refusal, duplicate
registration and window selection. The wasm32 contract checks
passed. The first session prototype passed 410/410 on each target
with 580 new operations. The 4,649 waiting lines overlap the style
rows. No additional completion is claimed.

The expanded session replay passed 412/412 on both targets after
adding gate and protocol checks. The joined check passed 39/39
steps. Its generated source and all owner bodies match the refreshed
tree. The style plan suite finished with 457 passes and the same
sole census failure as stock, including identical output bytes.
The new region adapter is pending mounted and fault checks.

### Compiler change during the run

At 23:26:35 UTC the compiler pin moved to 3214567e49a7c269f30b969994aa3e2fde1541a2.
The 23:38 UTC merge brought that commit via e8e8008207. COMPILER.md
still ends at update 6. The 515 vendored K files and three bridge
files matched upstream. No new group changes. The style join began
before the change and finished after it. The timer allocation
sweep also spans the transition. The subsequent 39-step join and
412-case trace started after the change. The previous full combined
run was stopped during index with exit 143 because the compiler
had changed during the pause. It cannot certify the current sources.

### Style destination footprint

The full style run failed the original cost assertion at
engine/core-cost/tests/phases.rs:158. Output was
`HELD first revision: one row 155016 bytes, 10,000 rows 81683100, 8153 a row`
and `155016 bytes at one row`. Stock passed 25, six ignored.
The style adapter passed 24, failed one and ignored six. The token
had increased the inline size of Destination even for unrelated
bindings. The next run allocates the style loan and its token
together only when a binder succeeds. This adds an allocation for
each computed style. The pinned threshold stays 155,000 bytes.

The first shared mounted-region sweep caught 115/122. Six initial
fields and one inactive program selection survived. I added
explicit initial field checks and queried the inactive outer
program with windows disabled. All seven then failed on rerun.
The unmutated shared tests passed 2/2 on both targets and the
contract check passed again.

### Update 7 and mounted probe results

COMPILER.md now includes update 7. The lead scripts each selected
a single root. Their native runs now request report version 2 with
a one-hour native timeout. They verify the path, every test name,
completion, totals, success flag and exit code. The verifier
accepted a 12/12 native report and rejected eight bad reports,
including a missing case, invalidation and an entry error. No
private test had to be dropped or renamed.

The mounted session sweep caught 150/155. The widened tag and
wrong nested-offer input checks now fail. Three equivalent cases
were replayed individually and are in mutation-survivors.tsv.
The first overlay stored only a numeric row id. Its cost phases
passed, but the original state_work_tests.rs:941 and :942 failed
to compile with E0609, "no field fns on type &u64". The restored
row loan includes its typed callback table. K selects the loan.
The corrected version passed the unchanged kept-order test and
4/4 cost phases, one ignored. It measured 154,892 bytes for one
row and 81,683,068 for 10,000, 8,153 per added row. The earlier
154,285-byte result belongs to the rejected numeric-only version.

### Live-time publication

Published CpLiveImage and the keep, lend, size and deadline
operations. Five callers span 4,641 lines. Both shared tests
passed on native and wasm32. The 24 contract calls exercised
exact and minimum lengths. The separate CpLiveStore and session
owners compiled. The new stock reference produced 768 queries
over five slots, including distinct generations of the same
slot. Mounted adoption and full differential checks are pending.
No additional complete row.

The revised timer allocation checks passed all six direct cases
on native and wasm32, plus the count and buffer contracts. Bounded
arenas exercise grow rollback, reset without enough capacity,
key copy failure on carry and the empty candidate. Separate width
helpers check the largest representable count without trying to
allocate billions of slots. The 406-fault sweep was restarted
against this source and the stock timer traces.

### Mounted region adoption

All 11,240 mounted operations matched the stock trace with hash
a3e648d19af3d687f8c76ba5ec79f13f5bbe4d42f38144b25b3eb9238346e05d.
The dependent components passed 2/2 and the allocation and retained
order tests passed 1/1 each. Seven controls passed. All 19 injected
faults failed at the intended original assertions. Skipping region
registration and replacing its result separately both caused
`core boot refused: Refused(Fault(InvalidPlan))` in the original
state/list/work_tests.rs:554 boot assertion. The seam is adopted
across 4,649 overlapping lines. All four callers still have other
work. The wider package run is pending.

### Mounted packages and timer refusal checks

The full mounted-region overlay matched all stock outcomes. Core-plan
passed 457 with the sole census failure, exit 101. Its census bytes
match stock (SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904).
Core-cost passed 25, ignored 6 and failed 0. First revision held
154,379 bytes for one row, 81,683,068 for 10,000 and 8,153 per added row.

The timer table sweep rejected 376/406 initially. Three timeouts
and three survivors failed on focused retries. A bounded two-slot
table exposed rollback and carry offsets before malformed data
could stall replay. A 14-byte key catches rounding for each of the
three divisors, and resetting an existing table catches the
zero-count contract. A private overflow loan catches a false success.
The other 24 changes are explained in mutation-survivors.tsv,
including the difference in work if the early capacity guard is
removed. The final direct suite passed 7/7 native and wasm32 and
all eight wasm contract calls.

### Live-time owner

Native parity and wasm32 passed 414/414 session cases, including
the updated timer checks, 768 live clock observations and malformed
owner requests. The wasm build approved 7,284 of 9,942 sites.
The joined live version passed 45/45 checks, including all four
owners and the native link, before the extra timer tests. The
focused phases passed four with one ignored. Retained order passed
1/1. The clock integration and mutation checks are still running.

### PlanRef and IntoPlan

Published CpPlanAllocation and the shared lifetime operations
for five paths spanning 4,346 lines. Five direct tests passed
on native and wasm32. Six wasm calls checked nonzero payloads
and the last-drop output buffer. The 229-fault sweep started.
The external Arc and Rc holders still bypass the table and
exact-plan owns payload copies. No new complete row.

### Live-time integration

The rebuilt native owner matched 12,008/12,008 stock operations
(SHA-256 e270e34ae99b1e0dbee088f4895a7128ff7a37329f3450f314f9f4fae77cf66c).
Dependent components passed 2/2 and the allocation test passed 1/1.
All seven original controls passed and 19 faults failed their
intended unmodified assertions. The separate public countdown
control passed. Skipping the query returned None and substituting
17 returned the wrong deadline. Both failed against the expected
1,000 ms. This adopts LiveTimes publication across five files
spanning 4,641 lines. Turn, Names and host context still cross
the Rust boundary. No additional complete file.

The PlanRef sweep refused 229/229 mutations, no timeouts.

### ActionIntents

Published CpIntentBatch and CpIntentRow over the frozen
CpActionIntents. This is a private arena with ordered lists,
a singleton queue head and a reset bit. Two direct tests passed
on both targets, with ten more contract calls on wasm32. The
five overlapping paths span 4,317 lines. Consumer adoption,
the sweep and joined verification are pending.

### Joined build after PlanRef and ActionIntents

All 53 checks passed on compiler 3214567e. There were 32 direct
shared tests on each target, including seven timer cases, two
live-image cases, five PlanRef cases and two action batches.
The four native owners and the final link passed. Lean approved
9,311 sites with 6,783 residual checks in the joined source.
An independent combined run started from a9a390fdb9. It includes
PlanRef and the new live-time adapter. The action batches and the
additional live-image refusal tests were written after that freeze.
The combined run has passed the 40 native and 40 wasm32 index
cases so far. Overall success remains unconfirmed.

### Live-image mutations

The initial shared sweep refused 137/170, with 29 survivors
and four timeouts. Additional focused runs rejected 27 survivors
and all four timeouts. Four direct cases passed native and wasm32,
including empty context keys, partially allocated images and loans
of independently wrong sizes. Two changes that try additional
copies before the same rollback are documented.

The store sweep rejected 113/118. Four equivalent changes are
listed in mutation-survivors.tsv. Removing +1 from the lower
bound update timed out. A separate control passed all 768
observations and the three private cases. The mutated wasm still
failed to terminate in five seconds (exit 124). In a one-element
interval with a greater query, lo equals mid and the changed
assignment makes no progress. This timeout is separate from the
113 explicit refusals.

### Settlement writes

Published the callback over the action batch. Three direct tests
passed native and wasm32, plus seven wasm contract calls. The
first wasm verification failed on the inline journal loop.
BLOCKERS.md gives the original loop and the successful split.
The updated session replay passed 416/416 on each target, with
7,354 of 10,059 wasm sites approved. Of the 12,533 operations,
525 come from the pinned write, refresh and queue callbacks.
The stock harness reproduced 12,443 default rows and 90 AppKit
rows. The first AppKit relink failed with rustc E0460 because the
generic top-level contract and link artifacts pointed at the
default configuration. Selecting the matching AppKit artifacts
from the same locked build reproduced all 90 rows. The mounted
checks for these writers and the mutation sweeps are pending.

The action batch sweep refused 132/134 mutations. The other
two omit or repeat reversal of the singleton queue head. The
first insertion records a null next link and every subsequent
insertion into this list fails. Both changes preserve every link.
The combined stock rerun reproduced the census failure, 457 other
passes and 25 cost passes with six ignored.

The writer sweep rejected 152/160 changes. A new check for
the reset flag rejected a further mutation. Seven equivalent
changes are in mutation-survivors.tsv. The three direct tests
passed again on native and wasm32. The interrupted combined
run had reached the overlay package tests after stock. It did
not produce a final combined result.

### CLI loans, mounted state and rows at 03cc742837

The exact-plan CLI request and the corresponding AdmissionSite
request share 1,999 downstream lines. The provider loan passed
1/1 on both targets. The first refusal suite passed 3/3 on each
plus 30 constructor contract calls. Its initial mutation sweep
rejected 168/179, with no timeout. The CLI has the interface and
its consumer still needs to adopt it. The bridge preserves the
existing plan and core-plan layouts. No CLI files changed.

The rows writer contributes 2,697 lines at rung 2, including 95
complete lines. The five partial paths still need provider loans.
The aggregate has 11,232 lines in partial files. All 499 upstream
K files and three bridge files matched at this merge. The ledger
checked all 115 paths.

Mounted state passed 2/2 on both targets plus 12 wasm contract
calls and rejected 124/124 mutations. The stock probe preserved
12,493 default and 90 AppKit records including 50 new state cases.
The session replay passed 417/417 on native and wasm32. Lean
approved 7,378/10,093 wasm sites. State selection remains partial
until mounted adoption and complete nested provider ownership.

### CLI callback comparison

The first Rust probe stopped at `assertion failed: callbacks > 0`.
The original image and iframe examples had keys without callback
rows. Keeping them and adding the pinned scroll overflow refusal
gave 3 encoded plans, 8 nodes, 2 handlers and 12 host results.
Across 11 refused keys the oracle observed four callback rows.
Both native and wasm32 passed all 15 cases. The new session
oracle runs this comparison with the same locked dependencies
and the vendored plan decoder. It leaves the CLI unchanged.

A second pass ran all eleven surviving changes against stronger
capacity, ascending insertion and range tests. Four comparisons
or pivots still preserve the result. The combined result is 175
refused out of 179. See mutation-survivors.tsv. The extended
shared tests passed 4/4 on native and wasm32 with 36 wasm
contract calls.

The 12-group join passed all 69 checks including 43 shared cases
on each target before the fourth refusal test. Lean approved
9,705/16,893 joined sites. The new rows owner and the other four
owners compiled and linked. This check covers neither stock
package outcomes nor interactions through the complete adapter.

The focused session writer sweep refused 84/88 initially. An empty
deferred action must be rejected before local dispatch. This case
rejected both changed producer guards. Both remaining changes
substitute a different nonzero private loan id. The original and
changed ids have the same lifetime and no callback consumes them.

### Step tables and exceptional values

The dense and sparse step tables passed 3/3 tests on both targets.
The first evaluator client returned false on all three native arms
because the fixture declared one slot and loaded slot seven. With
eight declared slots the lowered program suspended at slot seven
and returned the reply on both targets, 1/1. The value loan suite
passed 2/2 on both targets with the upstream compound store. Both
tables are published. Rust still retains linked function pointers,
the host graph and the borrowed views returned by public slot reads.
These publications do not promote whole files.

The immutable step table rejected 145/148 mutations, with zero
timeouts. Replacing the direct action lookup with an ordered
search preserves the result for dense action rows. The other
two survivors change the pivot or include the equality case
after the equality branch has returned. See mutation-survivors.tsv.
The current stock package rerun passed 457 cases and failed only
app_and_declared_fixture_plans with the same census checksum.

## Index handoff and session callbacks on 3214567e

Commit 9c3f6d223f releases index and changes GROUPS.tsv alone.
The root checks retain the index oracle and accept a separate
writer ledger after all three rows arrive. A scratch replacement
gave identical totals. Dropping work.rs correctly failed validation.
The index loans and capacity tests passed 3/3 on native and wasm32,
destination payloads 2/2 and guard banks and scanning 3/3. These
are published modules. They add no complete file claims.

The session replay now covers 12,496 default and 90 AppKit records
including three independent settlement notices from the same
ActionHook. Native parity and wasm32 passed 418/418 each. The wasm
build certified 7,405/10,124 sites. Stock rerun in a previously
shared target failed before tests at build.rs:117 with
`called Result::unwrap() on an Err value: NotPresent`. This was a
cached build script from the adapter. The isolated stock retry
reached the original census failure. Stock exact-core-cost passed
25 cases with six ignored. The native adapter run is in progress.
The next session change preserves the full resource id in the
action demand map.

## Full-width resource demand and shared read loans

The isolated stock retry passed 457 cases and failed only the
pinned census. It generated SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The first native overlay failed to compile both packages with
`couldn't find file engine/core-plan/src/state_bridge.rs`. Commit
3b47be2a68 fixes the include location. All 12 bridge includes resolve.
The following build found `error[E0425]: cannot find function unpack
in this scope` at state/port.rs:80. Modal reads now use cp_view_copy.
The package rerun remains pending. No new rung 3 credit.

The 8c9ede7859 snapshot passed 96/96 combined checks covering 12
groups, five native owners, final link and 65 shared tests on each
target. The joined source certified 9,727/16,930 sites. See
joined-evidence.json. The demand map passed two tests per target
and the native session owner matched one million generated batches
per resource width including 2,795,084 narrow duplicates. All 25 tag
pairs also ran on the wide-boundary fixture. The session replay
reached 12,521 default and 90 AppKit records and passed 419/419 on
native and wasm32. After the snapshot, saved pane, queue cursor and
kept payload tests each passed 2/2 on both targets. Session replay
with the queue views passed 419/419 each, with 7,465/10,220 wasm
sites certified. The provider still owns typed host projections,
lazy calls and the actual rendered instances. The next session
work is pre-settlement dispatch and prepared candidate storage.

## Before settlement, preparation and live context

The stock harness adds 90 callback and dialog replies for 12,701
session vectors including AppKit. At ac91bb8efc the native three-arm
and wasm32 replays each passed 420/420. The original core-plan tests
against that overlay passed 457 cases and failed only the census.
Both census files have SHA256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The pinned ledger was left unchanged.

At 78527cbbdc the replay exercised all 256 install masks. The context
change retains 421/421 passes on each target with wasm32 LEAN
7,509/10,285. Both adapters passed separate rustc metadata checks.
Direct before, prepared, changes and context tests each passed 2/2 on
each target. These later changes still need package execution.
No coverage claim changes.

## Action send checks

The context sweep initially refused 80/94. Adding distinct number
fields, a delimiter at the end and asymmetric invalid views raised
it to 94/94 with no timeout. The expanded file passed 3/3 tests on
native and wasm32. The ac91bb8efc dependent overlay passed 25 cases
with six ignored, matching stock.

The send stage adds 180 Rust cases. Its 12,881 vectors include the 90
AppKit cases. Native three-arm and wasm32 each passed 423/423 tests.
Wasm32 LEAN certified 7,580/10,369 sites. The first metadata check
mixed different Cargo builds of exact_plan and failed with E0053.
Using the same dependency set as the clock check passed. The action
row retains partial status for the scope, fallback and callbacks.

The ac91bb8efc overlay matched all 12,701 vectors byte for byte,
including AppKit. All 29 fault variants were refused, including
the two pre-settlement faults. The integration gate exited with
`RuntimeError: 2 integration runs failed or diverged. See rung 3.`
Both nonzero entries are the census reported above. The send probe
now takes its DATA branch explicitly from the pin even when invoked
from an overlay. A fixture comparison verified identical Rust source.

## Action invocation

All six seeded send changes were rejected by native session replay.
The invocation stage passed 425/425 tests on native three-arm and
wasm32. Wasm32 LEAN certified 7,634/10,425 sites. The generated owner
also passed the metadata check with the typed action adapter. An
initial test used the reserved word fail as the index and produced
`LSR0002 expected loop index variable`. Renaming the index fixed it.

## Joined check at a32f3a05c1

The twelve-group build passed all 117 commands. Shared tests passed
80/80 on native three-arm and wasm32. The library, regions and five
native owners linked together. The joined verifier certified 9,823
of 17,055 sites. The remaining 7,232 sites retain checks. See
joined-evidence.json. This run includes the action send reader and
precedes the new invocation cursor.

## Clock effects and value failures

The core boundary stage passed 427/427 tests on both native three-arm
and wasm32, including 32 new Rust cases for 12,913 vectors. Wasm32
LEAN certified 7,717/10,523 sites. The adapter passed rustc metadata
checking. The separate presentation tests passed 3/3 on both targets
with all 48 sites certified on wasm32. The first build reported
`K line 9: index a named slice` on a byte literal. Naming each slice
fixed it. The initial mutation pass refused 211/244. Expanded tests
exercise short cursors, invalid replies and terminal states.

## Regions and repeated fields

Direct tests passed 3/3 per target including every u16 table id and
128 combinations of callback flags. Session passed 428/428 on native
three-arm and wasm32. Wasm32 LEAN certified 7,730/10,539 sites.
The disposable adapter passed metadata checking. The second presentation
sweep refused 243/244 with no timeout. The remaining edit zeros the
turn word immediately before its unconditional assignment. See
mutation-survivors.tsv. Repository checks passed 22/22 and validated
2,308 references in 337 LLP documents across 60,960 files.

## Timer startup

The 112 diagnostic cases bring the pinned replay to 13,025 vectors.
Native three-arm and wasm32 passed 429/429, with 7,827/10,669 LEAN
sites on wasm32. The complete timer adapter type-checked with rustc.
This publishes the last outstanding SEAMS.tsv row. Group coverage
remains with each directory's writer. The session still owns the
only lead group and six of its seven rows are partial.

## Action output

Native three-arm and wasm32 passed 430/430 cases on the 13,806-vector
suite. The 781 new cases use the pinned ActionIntents initializer.
Wasm32 LEAN certified 7,848/10,722 sites. The updated adapter passed
the separate metadata check. All seven writer mutations failed their
native tests. The original package results follow below.

## Integration at 12d59dd924 and join at 176a9e0db2

The invocation overlay matched 12,881 vectors byte for byte and
rejected all 30 fault variants, including skipping installation.
Both configurations passed 457 plan tests and failed only the
pinned census with the same hash and diagnostic reported above.
The cost suite passed 25 and ignored six on each side. The one-row
and 10,000-row measurements were 149,038 and 81,677,684 bytes on
stock Rust, 154,984 and 81,683,068 bytes with the adapter. The
integration command still reports
`RuntimeError: 2 integration runs failed or diverged. See rung 3.`

The twelve-group check passed 123/123 commands including all 86
shared cases per target. The five owners, regions and joined
library linked. LEAN certified 10,025/17,316 sites.
See joined-evidence.json. This includes the action output writer
and precedes the separate marked output loans.

## Marked action output

The stock harness returned 13,862 vectors including 90 AppKit
cases and 56 new observations. The new cases cover 40 calls over
one to eight roots. Native three-arm and wasm32 passed 431/431
tests. Wasm32 LEAN certified 7,863/10,754 sites. The adapter
type-checked with rustc. All six seeded mutations failed their
native tests. Full mounted verification is pending. The typed scope and general linked
evaluator still use Rust. The action row remains partial.

## Reply preflight

Native three-arm and wasm32 passed 433/433 on 14,834 vectors.
Wasm32 LEAN certified 7,920/10,824 sites. The disposable adapter
type-checked with rustc. The first fixture build missed the new
door.rs copy and failed with `couldn't find file`. Adding the file
to the fixture list fixed the build. The new 972 traces use the
pin's control flow with recording providers. The data book, turn
and settlement staging remain partial. All seven new mutations failed
their native tests. Integration is pending.

## Integration at 176a9e0db2

The overlay matched all 13,806 vectors byte for byte and caught
32/32 fault variants. Dropping the full writer response and removing
its final entry both failed the original settings assertions. Both
configurations passed 457 plan tests and failed only the census with
the same hash. Each passed 25 cost tests and ignored six. One row
and 10,000 rows held 154,313 and 81,683,068 bytes in the overlay.
The pinned baseline was 149,038 and 81,677,684 bytes. Integration
still reports `RuntimeError: 2 integration runs failed or diverged. See rung 3.`

## Turn conclusion

All 4,096 flag combinations were replayed in the session suite.
Native three-arm and wasm32 passed 442/442 on 18,930 vectors.
Wasm32 LEAN certified 7,959/10,869 sites. The updated adapter
type-checked with rustc. All seven new mutations were refused.
Full integration is running. No coverage promotion.

## Scope callbacks

The 224 new observations cover 32 marked calls. Stock Rust
preserves the full usize pc in the packed site. The previous
adapter attempted a u32 conversion and could panic. The corrected
adapter passed the metadata check. Native three-arm and wasm32
passed 444/444 on 19,154 vectors. Wasm32 LEAN certified
7,990/10,925 sites. The initial build found a duplicate
`cp_session_argument` declaration (LSR0102) and the first test
used the reserved binding `out` (LSR0002). Distinct names fixed
both errors. All five new mutations were refused. The mounted
comparison is pending.

## Group intake at aa4e82d684

The 29 partial rows represent 18,970 lines, including five test
files. The 32 completed source files total 10,350 lines and two
fully replayed test files total 595. The first ledger pass rejected
`clocks/session/live_store.lsrk` and the next rejected the window
probe's `../lists/oracle/traces.lsrk`. Resolution now accepts
provider paths from the crate root and relative references from the
writer. Every resolved file stays under core-plan. All 115 paths
validate. The initial joined check reported `K line 24840: mixed
indentation` at admission/direct.lsrk. The join now converts
two-space levels to tabs in the generated source only. The new
combined check is pending.

## Image data callbacks

The four pinned methods added 3,328 observations for 22,482 in all.
Before the intake, native three-arm and wasm32 passed 458/458 each.
Wasm32 LEAN certified 8,053/10,995 sites. The new intake passes
the full adapter metadata check and portable verification of
28,928 joined lines. The merged replay, mutation checks and
integrated run are pending. The book, graph, typed values and
external evaluator still come from Rust. No rung change.

## Integrated turn conclusion at a4cc938c40

The native overlay matched all 18,930 stock observations and
refused 38/38 injected faults. The stock and overlay package runs
each passed 457 plan tests and failed only the pinned census.
Both dependent runs passed 25 with six ignored. The integration
driver returned `RuntimeError: 2 integration runs failed or diverged. See rung 3.`
The driver reused the two unchanged stock logs. The next comparison
includes the wide hook sites and data callbacks. No rung 3 credit.

## Clock key storage

All six seeded data query mutations were refused in the merged
session. The new clock page tests passed 3/3 in native three-arm
parity and 3/3 in wasm32 with 126/164 LEAN sites. The standalone
CpLiveStore library built. The combined overlay probe and full
replay are pending.

The isolated clock comparison passed 3/3 tests in both builds,
matching 29/29 observations including two-page UTF-8 and changes
after replacing the public context. The combined Rust metadata
check passed with 12 warnings. The new integration harness
repeats the comparison using Cargo's dependency manifest.

## Component callers

The clock pages build passed 461/461 on native three-arm and
wasm32, with 8,146/11,105 sites LEAN certified. Six focused
mutations of the page code were refused. The new curried call
probe adds 1,053 cases to 22,482. Stock Rust supplied 23,445
ordinary and 90 AppKit observations. Both focused native tests
passed and six seeded changes failed as intended. The adapter
type-checked with 12 warnings before adding fault injection.
Full replay and integrated probes are pending.

## Joined check through the data callbacks

The frozen 20-group source at c28e4556cf passed 126/126 commands,
including 86 shared tests and the whole-archive link of all eight
owners. LEAN certified 10,569/18,181 sites. The evidence in
joined-evidence.json predates the clock bank and curried calls.
The repeatable live probe also matched 29/29 observations with
the stock dependency paths. The curried calls suite passed
465/465 native three-arm checks.

## Settled guard resources

Curried calls passed 465/465 on wasm32, with 8,208/11,201
sites LEAN certified. The standalone clocks adapter builds and
type-checks with the new session helpers. Its first scratch
metadata build lacked the sibling modules directory required by
clipboard_identity. Providing the same pinned modules fixed it.
The repository gate passed 22/22 tests, issue formatting and
2,371 references in 337 LLP documents across 66,380 files.

The guard set adds 1,576 reference operations across sixteen
three-turn traces. Stock Rust supplied 25,021 default observations
and 90 AppKit observations. A persistent nested CpGuardSet
failed native owner compilation. BLOCKERS.md records the reduced
case. Persisting two flags and two arenas in K passes the native
owner build and adapter metadata check. The first focused check
passed 4/5 and native parity 481/482. test_cp_guard_arena_refusal
provided counts of elements to a byte capacity. Its first u64
could not fit. The corrected capacities are 16 and 8 bytes.
The diagnostic and five focused checks then passed. The full
rerun is pending. No row promoted.

The corrected guard run passed 482/482 native three-arm checks.
All six seeded guard mutations were caught. The wasm32 compiler
reported a Lean cutpoint failure in cp_session_replay. Splitting
the two input loops and the result comparison into bounded helpers
passed 482/482 on wasm32 with 8,302/11,312 LEAN sites. The initial
focused mutation harness also emitted an invalid empty operand
for a zero-input message. It now emits no assignments for that case.

## Mounted derive table

The K owner now stores the optional derive rows, classifies aliases
and supplies graph retention order. A cfg(test) projection remains
for two private field readers. Stock Rust supplied 25,293 default
and 90 AppKit observations, including 272 new table operations.
Three focused checks passed and all six seeded changes failed their
tests. The native owner and Rust metadata build passed with 15
warnings. Native three-arm and wasm32 each passed 491/491 checks.
LEAN certified 8,342/11,362 sites on wasm32. No rung change.

## Integrated data callbacks through c28e4556cf

Reusing unchanged stock logs at the pin, overlay exact-core-plan
matched all 457 passes and the same census failure at census.rs:344.
The repeated integration ended with "RuntimeError: 2 integration runs
failed or diverged. See rung 3." Both failures were the pinned
app_and_declared_fixture_plans mismatch. Both exact-core-cost runs
passed 25 with six ignored. The overlay measured 154,357 bytes for
one row and 81,683,068 for ten thousand, 8,153 per added row.
The mounted adapter matched 22,482/22,482 operations byte for byte
and refused all 38 injected faults. This run predates the new live
pages, argument ordering, guard sets and derived rows.

## Binding publication

K now selects the deriving scope, resource question, evaluator
refusal, read site and property or style operation. The three
original paths still loan typed fields, values and providers.
The first adapter build reported "unexpected closing delimiter"
in the generated mount. Matching a complete line fixed the edit.
The first stock probe failed E0507 on its non-Copy theme loan.
Deriving Copy on the fixture matches the original callback.
The corrected owner and metadata build passed with 15 warnings.
Stock supplied 25,963 ordinary observations and 90 AppKit rows,
including 670 binding observations. Native three-arm and wasm32
each passed 494/494 tests. LEAN certified 8,353/11,384 on wasm32.
A subsequent private protocol test and all three binding traces
passed 4/4 in the focused native run. All seven seeded faults
were caught. No row promoted. The 03:38 UTC local merge check
found no changes to the integration branch or compiler notes.

## Joined check through the derive table

The frozen 20-group join at 5b90e7a268 passed 126/126 commands,
including 86 shared tests and the whole-archive link of all eight
owners. LEAN certified 10,705/18,357 sites. The updated
joined-evidence.json predates the binding publication work.

## Action write declarations

The K owner now holds the action ranges and writes table. The
adapter dropped its per-invocation declaration vector. The first
stock fixture had no actions. Using the scalar swap fixture gives
two real ranges alongside the deliberately overlapping cases.
The new stock harvest contains 27,405 default observations and 90
AppKit observations, 1,442 more than before. Four focused checks
passed and all eight seeded table changes failed their tests.
The native owner and Rust metadata build passed with 15 warnings.
Native three-arm and wasm32 each passed 499/499 checks. LEAN
certified 8,429/11,481 wasm32 sites. No rung change.

## Derived rows under the original cost check

The mounted run through 5b90e7a268 matched 25,383/25,383 operations
and 29 live observations. It rejected 40/40 injected faults. The
pinned and adapted core-plan suites each passed 457 with the same
census failure at census.rs:344. Stock core-cost passed 25 with six
ignored. The adapter passed 24, failed one and ignored six. At
phases.rs:158 the failure read "158064 bytes at one row" against
155,000 allowed. Ten thousand rows held 81,686,148 bytes, 8,153
per added row. Integration reported "3 integration runs failed or
diverged." The later binding mutation sweep caught 91/91 generated
faults without a timeout.

## Additional action calls and compact session storage

The upstream text and list functions now handle 111 more successful
action calls. A generator build failed E0382 on a moved join string.
After the clone fix, 1,050,000 further comparisons with the original
evaluator produced 1,024,308 values comprising 18,758,849 bytes and
25,692 invalid path rejections. Native and wasm32 passed 610/610
before packing the tables. The harvest now contains 28,028 default
and 90 AppKit observations. The live and candidate guard banks,
derive rows and action declarations now share the traversal arena.
The first owner build reported LSR1003 on a loan of s.guard_live.
Reading lengths before the edit fixed it. The metadata build passed
with 15 warnings. The original phases suite passed four and ignored
one. One row held 154,848 bytes and ten thousand held 81,682,932
bytes, 8,153 per added row.

A scratch selector dropped part of a helper and reported LSR0105.
Keeping the whole helper fixed the selector. The focused run passed
31/31. It caught 24/25 table faults. Reading declarations while an
attachment is present caught the remaining bank_derive_base change
and the revised test still passed 31/31. The leaf test passed and
caught six seeded changes. After this addition native three-arm
and wasm32 each passed 611/611. LEAN certified 8,985/12,405 wasm32
sites. No row promoted. A fresh combined run is pending.

## Mounted compact tables at 745a6a6521

The overlay matched all 28,118 stock observations, 29 live checks
and 40/40 injected faults. The cost suite passed 25 with six ignored
on both sides and repeated the measurements above. The plan suite
passed 457 with the sole failure app_and_declared_fixture_plans at
census.rs:344 in both trees. The two generated census files have
SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The integration exit is still "2 integration runs failed or diverged."
The two runs are stock and overlay core-plan.

## Mounted executable and action bodies

K owns the two body tables. Typed lowerer and evaluator calls,
the flat callback registry and the requested Rust step projection
remain in the adapter. The stock harvest added 57 observations
for 28,085 default plus 90 AppKit. A new marked hook check first
failed with syntax-unexpected-char in a source string containing
a doubled backslash. Correcting it allowed the hook to compare
both kinds of body and two missing derive ids. Three-arm and
wasm32 passed 613/613 before and after aligning the internal span
offset with the shared word convention. LEAN certified 9,080 of
12,579 sites in the final wasm32 run. Two focused tests passed
and refused ten seeded changes. The native owner and Rust metadata
check passed with 15 warnings. The integrated run is pending.

## Whole library through 745a6a6521

The combined run over the frozen twenty groups passed 126/126
commands including 86 shared tests and a whole-archive link of
all eight owners. LEAN certified 11,109 of 19,151 sites. The
joined-evidence.json snapshot predates the new step tables.

## Custom action providers

Four stock products exercise all combinations of standard and
custom lowering and evaluation. Both replacement providers can
refuse what the bounded evaluator would accept. K now selects the
linked evaluator for either override and retains marker priority.
Stock yielded 28,089 default and 90 AppKit observations. The owner
and metadata build passed with 15 warnings. Two focused tests
caught six seeded changes. Three-arm and wasm32 passed 615/615.
LEAN certified 9,093/12,595 sites. No rung change. The 04:12 UTC
fetch found the local integration branch and compiler notes unchanged.

## Resize staging

The stock harvest added 1,216 resize observations for 29,305 default
and 90 AppKit rows. The first replay reported LSR0010 on ungrouped
right shifts. Parenthesizing the two shifts fixed it. The adapter
build first reported E0599 on MountedState.is_some. Borrowing its
optional projection corrected the call. The owner and Rust metadata
check passed with 15 warnings. Ten focused tests refused all twelve
seeded changes. Native three-arm and wasm32 passed 625/625. LEAN
certified 9,138/12,664 sites. The initial local join inspection
unpacked two outputs instead of three. The corrected inspection
found eight owners and 405 spans. The ledger rejected a group-local
vendor path. Only the session caller gets credit for the integration.
The shared route provider remains listed in research. No rung change.

## Integrated instruction tables through af4d6e281a

The native session matched all 28,175 operations byte for byte,
including the expanded marked action probe. It matched 29 live
observations and rejected all 40 injected faults. The stock and
adapted core-plan suites each passed 457 with the same census
failure at census.rs:344. Their census outputs were byte-identical.
Both core-cost runs passed 25 with six ignored. The new one-row
measurement was 154,640 bytes and ten thousand held 81,682,724,
8,153 per added row. Integration still exited with "2 integration
runs failed or diverged." The executable and action step table
interface is now adopted. The remaining typed callback loans and
on-demand projections keep these rows partial.

## Resize mutations

The full resize.lsrk sweep rejected 144 of 160 generated changes
with no timeouts. Sixteen survived. A new private test checks
exact rollback masks and ignores stale payloads of absent fields.
On wasm32 the revised control passed 11/11. Rerunning each of
the sixteen surviving changes rejected fourteen. The remaining
two have identical results for every input and are documented
in mutation-survivors.tsv.

## Whole library through the resize transaction

The frozen join at 2009442b5b passed 126/126 commands including
86 shared tests and a whole-archive link across eight owners.
LEAN certified 11,177 of 19,300 sites. This joined-evidence.json
snapshot includes custom provider dispatch and resize staging.

## Host book requests

K controls surface, host, page and explicit resource changes and
clock fallback or rollback. The first private test used the
reserved binding fail and reported LSR0002. Its corrected replay
initially reported 4701 on the page probe. The requested page
bit did not change a subscribed field. Selecting the focus bit
produced both successful and refused exchanges. The new harvest
has 30,585 ordinary observations plus 90 AppKit. A separate public
probe exercised the real host book on change, repetition and
restoration. Six focused tests rejected all ten seeded changes.
Native three-arm and wasm32 passed 632/632 including the new
protocol refusal cases. LEAN certified 9,165/12,716 sites.
The metadata build passed with 16 warnings initially and 15 after
dropping the unused Demand import. No coverage row promoted.

## Native integration through resize and linked evaluator selection

The stock and overlay core-plan runs each passed 457 cases and
failed app_and_declared_fixture_plans at census.rs:344 with
"census differs at line 1". Both ledgers had the same SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
Both core-cost runs passed 25 and ignored six. The overlay held
154,086 bytes at one row and 81,682,732 at ten thousand, 8,153 per
added row. All 29,395 recorded observations matched, including
the original method probes. All 29 live observations matched and
40 injected failures were detected. Integration exited with
"2 integration runs failed or diverged." Rung 3 remains open.

## Modal bounds through the saved pane table

The four new sequences record 80 edits and replies, including
the pre-projection map and restoration on refusal. One of seven
targeted changes initially survived (bound_map_reserve, 5/5).
The malformed rows masked the missing slot check. A full valid
partition now detects that change. The focused run passed 5/5
and rejected all seven seeded changes. Both native and wasm32
passed 637/637 across 30,755 observations. LEAN certified
9,242/12,840 sites. The overlay metadata check passed with 15
warnings. The persistent pane styles are still provider loans.

## Time context and tick publication

The initial 144 additional observations exercise missing state,
missing clocks and live updates, including refusal after staging,
signed zero, NaN and unchanged text. Default and AppKit stock runs
yielded 30,809 and 90 observations. Four focused tests rejected
all eight seeded changes. Native three-arm and wasm32 passed
641/641 with 9,280/12,900 LEAN approvals on wasm32. The overlay
metadata build passed with 15 warnings. Core and host publication
callbacks remain in Rust and no row advanced.

## Router admission before staging

The gate adds 1,792 observations from 256 combinations of slot,
write, route, link, verdict, reset and decoder availability.
Stock yielded 32,601 default and 90 AppKit observations. The
focused replay passed 9/9 and detected all nine gate mutations.
The new branch also matched the old host_clock mutation. Adding
the original following line to that replacement restored unique
matching for 808/808 seeds. Native and wasm32 passed 650/650,
with 9,296/12,924 LEAN approvals on wasm32. The overlay metadata
build passed with 15 warnings. These two source rows remain partial.

## Reproducible turn checks and joined owners

The new session/check.sh turns command ran the five independent
entries for ops 182–186 from 23deb5aecb. It passed 35/35 native
and 35/35 wasm32 checks across 4,512 observations and detected
46/46 seeded changes. Results are in session/turns-evidence.json.
The separate 20-group build through 14c7864ee2 passed 126/126
commands with 86 shared tests, 11,217/19,367 LEAN approvals and
a whole-archive link across eight owners. See joined-evidence.json.

## Native integration through saved modal maps

All 30,755 observations matched. The comparison includes extracted
method probes as well as public calls. All 29 live observations
matched and 40 injected faults were detected. Both core-plan runs
passed 457 tests and failed only app_and_declared_fixture_plans
at census.rs:344. The diagnostic was "census differs at line 1"
and the two census files had the same SHA-256 as the resize run.
Both cost runs passed 25 and ignored six. The overlay held 154,556
bytes for one row and 81,682,732 for ten thousand, 8,153 per added
row. The final error was "2 integration runs failed or diverged."

## Mutation effects and validation

The 960 added observations cover both DATA settings, missing books,
refusal, replacement demands, missing and present values and failure
before a duplicate write. The initial focused run passed 15/17
and returned 204 on traces 7 and 15. The scratch output needed
room for all inputs before duplicate collapse. The first correction
used reserved name out (LSR0002). With the corrected scratch buffer
17/17 passed and all eleven seeded changes failed. The complete
session passed 667/667 native and wasm32 with 33,561 default and
90 AppKit observations. LEAN certified 9,391/13,054 sites on wasm32.
The overlay metadata check passed with 15 warnings.
The six focused suites passed 52/52 on both targets and caught
57/57 seeded changes across 5,472 observations. The new results
are in session/turns-evidence.json.

## Full stock replay through router admission

On the frozen 4420e27d03 tree session/check.sh replay completed
8 build or verification commands and 20 differential commands.
The CLI passed 15/15 native and wasm32. The owner passed 650/650
native and wasm32 over 32,691 observations. Both verifications
approved 9,296 sites with 3,628 remaining. The generated differential
run passed, including 1,000,000 call bodies, 1,024,308 fresh results,
25,692 invalid path cases and 3,179,046 agenda calls. The portable
Node check also passed. See session/replay-evidence.json. This
snapshot predates mutation effects and the numerical call expansion.

## Deterministic math and ranges

The first added Rust fixture had two adjacent blocks and failed
with "include macro expected single expression in source".
Combining them fixed the fixture. The first dependency selector
had an overescaped boundary and returned "not enough values to
unpack". The corrected selection builds on both targets.
The 33 additional actions raised the harvest to 33,706 ordinary
and 90 AppKit observations. Both native and wasm32 passed 700/700
with 9,479/13,194 LEAN approvals. The focused case detected all
six numerical changes. The overlay metadata check passed with
15 warnings. The native generated call comparison passed 800,000
numerical cases, 175,000 constructed ranges and 25,000 invalid
range cases, plus the prior 2,050,000 text, list and scalar cases.
The general evaluator and identity-bearing list operations remain
provider loans.

## Number and Boolean formatting

The original probe used boolean and the compiler reported
"type-unknown". Changing the fixture to bool yielded 33,864
default and 90 AppKit observations. Both targets passed 741/741.
LEAN approved 9,540/13,271 sites on wasm32. The two focused tests
caught seven seeded changes. The metadata build passed with 15
warnings. The native generated call comparison passed 540,000
formatting results and 60,000 invalid precision checks alongside
the previous 3,050,000 numerical, text, list and scalar calls.
The expanded adapter now requires 241 public value calls and
443 stores, preserving the six command checks. Integration of
the expanded evaluator is still pending.

## Integrated mutation checks through 9a214aacbd

The native comparison matched 33,651 session operations and 29
live observations. All 40 injected faults were detected. Both
core-plan runs passed 457 cases and failed only
app_and_declared_fixture_plans at tests/census.rs:344. Both
reported "census differs at line 1" and produced identical bytes
(SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904).
Both cost runs passed 25 and ignored six. The overlay held
154,648 bytes at one row and 81,682,732 at 10,000 rows, 8,153
per added row. The harness ended with "2 integration runs failed
or diverged." The stock baseline runs were reused at the same pin.

## Turn boundary audit and formatting integration

Independent kmutate sweeps ran on focused wasm32 suites with the
committed stock observations. The first clock, host, modal and
mutation runs left 1/65, 10/236, 12/111 and 40/247 changes alive.
Router admission rejected 79/79. After new boundary checks, the
clock rejected 65/65 and host exchange 236/236. Modal edits went
from 99/111 to 108/111 to 110/111. The sole equivalent change is
documented in session/mutation-survivors.tsv. No timeout occurred.
The new mutation tests passed the full 747/747 session replay on
both targets together with the staged packing work.

The formatting overlay through 59a8a7a1b3 passed 457 core-plan
tests and failed the pinned census again, with 25 cost tests
passing and six ignored. The first revision held 154,648 bytes
at one row and 81,682,732 at 10,000 rows. The adapter stopped
before fault injection with "missing write, send, command or
demand Counter({('0', '0'): 307, ('3', '0'): 10, ('1', '0'): 2})".
The route /i/7 now ran wholly in the K action interpreter. The
new probe exercises the missing generic command callback separately.

## Plan value loans

A first focused compile reported LSR0010 on mixed comparison and
shift expressions. Parenthesizing the shifts fixed it. The stock
probe added 255 values and ran two public calls beyond the compact
trace format. One uses 40 reads and returns 120. The other passes
2,700 UTF-8 bytes to showModal. The full trace matched 34,119
default and 90 AppKit observations with 747/747 tests on native
and wasm32. LEAN approved 9,659/13,416 wasm32 sites. The seven
focused suites passed 58/58 on both targets and rejected 66/66
seeded changes over 5,727 observations. Metadata passed with
15 warnings. Adapter integration is still running.

## Integration through 95783a7e11

The integrated run matched 34,209 stock session observations
and 29 live observations and caught all 40 injected faults. The
40-read result was exactly 120 and the oversized command called
the access guard once. The 241 compact actions, 443 stores and
six commands matched. Both cost runs passed 25 and ignored six.
The overlay held 154,556 bytes at one row and 81,682,732 at
10,000 rows, 8,153 per added row. Both core-plan runs passed
457 tests and failed only app_and_declared_fixture_plans at
tests/census.rs:344 with "census differs at line 1" and identical
SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The final error remained "2 integration runs failed or diverged."

## Host publication

The real session wrappers supplied 256 new stock observations.
All 752 tests passed on native and wasm32 with 34,375 default
and 90 AppKit observations. LEAN approved 9,743/13,510 wasm32
sites and 46/46 in the standalone host ABI. The eight focused
suites passed 63/63 on each target and caught 74/74 changes over
5,983 observations. Core-plan metadata passed with the previous
dependency libraries and 15 warnings. The new core dependency
adapter still needs the integrated run.

## Sorted candidate staging

The second mutation sweep caught 246/247 changes. Adding each
absent-provider case in phase three brought it to 247/247 with
no timeout. The candidate probe initially selected a stale scratch
baseline and failed "assert old.startswith(base.read_text())".
It now checks every prior row against the receipt baseline. A
private trace used reserved name fail (LSR0002). With the renamed
local the 1,600 new observations passed 17/17 and caught 6/6
targeted changes. In total 35,975 default and 90 AppKit observations
passed 769/769 on native and wasm32. LEAN approved 9,807/13,592
wasm32 sites. Metadata compiled with 15 warnings.
The nine focused suites passed 80/80 on both targets and
rejected 80/80 changes over 7,583 observations.

## Joining evaluator math with native tables

The first join through 3bebd782ca stopped with "ValueError:
base_m_abs defined in both vendor/engine/core-eval and
native/vendor/native0.lsrk". All 16 overlapping declarations
matched after removing the public visibility marker. The join
now keeps the native version for those exact matches. A changed
base_sin was rejected with "different evaluator dependency
base_sin". The projection through 47b3fd05c1 assembled 416 spans
and eight owners with a single sine declaration.

## Font edits and window admission

With 1,152 additional observations from the pinned precommit
block the focused run passed 9/9 and detected 6/6 seeded changes.
The full trace passed 778/778 on native and wasm32 with 37,127
default and 90 AppKit observations. LEAN approved 9,854/13,660
wasm32 sites. Metadata compiled with 15 warnings.

## Integrated host and candidate checks through 47b3fd05c1

The overlay matched all 36,065 operations and 29 live observations.
It caught all 40 injected faults. Both cost runs passed 25 and
ignored six. The overlay held 154,556 bytes at one row, 81,682,732
at 10,000 rows and 8,153 per added row. Both core-plan runs passed
457 tests and failed only app_and_declared_fixture_plans at
tests/census.rs:344. The diagnostic remained "census differs at
line 1" and both files had the same SHA-256 as the previous run.
The final error remained "2 integration runs failed or diverged."

## Provider refresh through 9103dc16d5

The local merge updated nine group directories. The two compiler
notes copies were identical and laser still reports 3214567e49.
The core-route order now uses vendor/base/007/text. The scratch
copy script first failed with FileNotFoundError for base/007/text.lsrk.
It now compares against base/snapshot/007/text.lsrk. All 517
vendored K files and four provider adapter files match upstream.
The aggregate has 30,297 physical lines in 46 partial files.
The first new join hit duplicate CORE_OK. The join now requires
identical declarations in the core projections. The first verification
then reported LSR0102, unknown K function ce_site_debug at line 3574.
The updated evaluator uses this extracted formatter. The selection
now includes it. A fresh verification and replay are running.

## Guard read precedence before the provider refresh

The focused guard suite matched 2,304 additional observations in
10/10 tests and rejected 6/6 seeded faults. The full session trace
passed 788/788 on both targets with 39,431 default and 90 AppKit
observations. The wasm32 compiler approved 9,892/13,710 sites.
Core-plan metadata compiled with 15 warnings. These results used
the pre-merge provider projections.

## Design replacement

The eight-owner build before the provider refresh passed 126/126
commands including 86 shared tests on both targets and the native
link. LEAN approved 11,386/19,573 sites in that joined source.

The new session probe covers 80 site combinations and 648 edit
sequences. The focused native tests passed 2/2 and 13/13 and caught
4/4 and 7/7 mutations. The full trace passed 803/803 on native and
wasm32 against 40,159 default and 90 AppKit observations. LEAN
approved 9,964/13,817 wasm32 sites. The first metadata build
reported E0599, no method named is_some on MountedState. The
adapter now reuses the mounted flag read before the turn. The
metadata build then succeeded with 15 warnings.

## Replay through 86861a2a49 and turns through fe1d11c41c

The provider refresh passed 8/8 build and verification steps and
20/20 replay commands. Both native and wasm32 passed 15/15 CLI
checks and 788/788 session checks over 39,521 observations. The
generated comparisons included 800,000 numeric inputs, 200,000
range attempts, 600,000 formatting attempts and 1,000,000 command
steps. The portable check passed 512 vectors. The repository
check passed in 24.88 seconds before the design files landed.

With design replacement included, the focused turn suite passed
114/114 on each target across 13 units and 11,767 observations.
It refused 103/103 seeded changes.

## Whole library through 86861a2a49

The combined check passed 128/128 steps over 20 groups including
86 shared tests on each target and ten native owners linked in
one binary. LEAN approved 12,534 of 21,500 sites and retained
8,966 checks. The independent wasm32 design_turn sweep also
refused 60/60 mutations without timeouts.

## Occurrence lookup mutations

The independent wasm32 sweep refused 26/28 edits with no timeout.
The two equivalent changes are listed in session/mutation-survivors.tsv.
The sweep prints two identical 0 to 1 edits on line 11. Replaying
each explicitly showed that changing the repeated predicate failed,
while reading the original repeated word passed.

## Boot initializer and carried root slots

The stock mount branch supplied 480 additional observations. The
first focused fixture failed LSR1013 on rebinding a byte view,
LSR0105 on an immutable slice and LSR1003 on the short cursor.
See BLOCKERS.md for the two replacements. The focused run then
passed 9/9 and refused 8/8 seeded faults. Both full traces passed
812/812 over 40,639 default and 90 AppKit observations. LEAN
approved 10,017/13,936 wasm32 sites. The native session adapter
using the data group's two checks compiled with 15 warnings.
Integrated reload checks are still pending.

## Carry cursor audit and local merge

All 14 focused turn units through 636a33d566 passed 123/123 tests
on both targets with 12,247 observations and 111/111 faults refused.
The first independent carry_slot sweep refused 111/115 edits. A
completed carry request with an in-bounds index must also refuse a
second reply. Adding that case raised the count to 114/115 with
one equivalent lower bound, recorded in the survivor ledger.
The local merge through 31a620780c left group claims and the
compiler notes unchanged. All 517 K files and four adapter copies
still match upstream.

## Root boot execution

The new boot probe adds 2,112 observations. The focused run passed
17/17 and refused all ten seeds. Native and wasm32 passed 829/829
over 42,751 default and 90 AppKit observations. LEAN approved
10,085/14,020 wasm32 sites. Rust metadata compiled with 15 warnings.
The new adapter replaces the plain loop and guarded macro with one
K cursor. Mount remains partial while typed graph installation and
evaluation have Rust providers.

## Design replacement under the native adapter

Through fe1d11c41c, stock and overlay each passed 457 tests and
failed only app_and_declared_fixture_plans at tests/census.rs:344.
The diagnostic remained "census differs at line 1" and both
census files had SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
Both cost runs passed 25 and ignored six. The overlay retained
154,648 bytes at one row, 81,682,732 at 10,000 rows and 8,153
per added row. All 40,249 adapted observations matched, along
with 29 live observations. The suite caught 40/40 injected faults.
The integration exit remained "2 integration runs failed or diverged."

## Terminal source batch and boot checks

The 15 focused units through d2f8e46f1f passed 140/140 tests on
both targets over 14,359 observations and refused 121/121 edits.
Batch refresh adds 512 observations. The focused run passed 9/9
and refused 8/8 faults. The seed audit initially found two
matches for lines_utf8. Including the original return code
disambiguated the journal seed. The full trace passed 838/838
on each target with 43,263 default and 90 AppKit observations.
LEAN approved 10,119/14,075 wasm32 sites. Rust metadata compiled
with 15 warnings.

## Modal bounds retained in CpSession

The first probe build failed E0382 on the moved current vector.
It now borrows the vector. A stale scratch copy then tripped the
prefix assertion. A new copy from the refresh build reproduced
the previous 43,263 default observations and added 668. AppKit
retained 90. The focused run passed 5/5 and refused 11/11 faults.
Native and wasm32 passed 843/843 over 44,021 observations. LEAN
approved 10,179/14,188 wasm32 sites. The adapter compiled with
15 warnings. The independent sweep and integrated memory check
are pending.

## Focused turn checks through 1d83360ec9

The complete set of 17 focused units passed 154/154 tests on each
target with 15,539 observations and 140/140 refused mutations.
This includes the four persistent map streams and a private
storage test with guard work and an agenda after the bank. The
local fetch still resolves to 31a620780c. The compiler note
and provider byte comparisons remain unchanged.

## Native integration through 85bbe276ea

Stock and overlay each passed 457 and failed the census at
tests/census.rs:344 with "census differs at line 1". Both census
files had SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
Both cost runs passed 25 and ignored six. The overlay retained
154,556 bytes at one row, 81,682,732 at 10,000 rows and 8,153 per
added row. All 43,353 adapted observations matched, plus 29 live
observations. The suite caught 40/40 injected faults. The exit
remained "2 integration runs failed or diverged."

## Root font persistence and command selection

The host and preference fixture added 920 observations. It passed
6/6 and caught 8/8 faults. Full replay passed 849/849 on each
target. The adapter compiled with 15 warnings. The command fixture
added 1,922 observations, passed 17/17 and caught 8/8 faults.
The combined stock harvest contains 46,773 default and 90 AppKit
observations.
Combined native and wasm32 replay passed 866/866 each. LEAN
approved 10,391/14,508 wasm32 sites. The integrated run is pending.

## Modal storage checks and focused replay through 3cd1fbd4c8

The first pane_bank sweep refused 238/271 mutations. The new
private checks cover six and seven word messages, unready reads,
suffix compaction with two retained groups, saturated group ids,
and truncated storage. The next sweep refused 257/271 with no
timeouts. Fourteen survivors are under review. The nineteen
focused units passed 179/179 tests on each target over 18,381
observations and refused 156/156 selected edits. The upstream
merge check still resolves to 31a620780c. Compiler notes and
the provider byte comparisons remain unchanged.

## Geometry publication and resize failure mapping

The stock probe added 1,762 geometry observations and 576 outer
resize observations, for 49,111 default and 90 AppKit. An initial
K build failed LSR0010 on the shift before the presence comparison.
Parentheses resolved it. Focused geometry tests passed 17/17 and
caught 14/14 faults. Resize tests passed 5/5 and caught 4/4 faults.
The adapter compiled with 15 warnings. The native three-arm trace
passed 890/890.
Wasm32 also passed 890/890. LEAN approved 10,520/14,642 wasm32
sites. The integration check for the new geometry owner is pending.

## Modal storage capacity and native font integration

The reservation helper allows a private check at 0xfffffffe words
without a giant arena. A second check tries to publish an absent
trial. The third pane sweep rejected 268/277 edits and had zero
timeouts. All nine equivalent changes have individual explanations
in session/mutation-survivors.tsv. Repository checks passed with
2,475 references across 74,472 files and zero unchecked references.

Through 3cd1fbd4c8 the adapter matched all 46,863 stock observations
and 29 live observations and caught 40/40 injected faults. Stock
and overlay each passed 457 and failed app_and_declared_fixture_plans
at tests/census.rs:344. Both report "census differs at line 1" and
SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
Both cost runs passed 25 and ignored six. The overlay retained
154,656 bytes at one row, 81,682,740 at 10,000 rows and 8,153 per
added row. The harness exited with "2 integration runs failed or
diverged."

## Layout edit batches

The pinned Rust fixture added 308 cases, bringing the harvest to
49,419 default and 90 AppKit observations. Focused native tests
passed 15/15 and rejected 9/9 edits. The adapter compiled with 15
warnings. The trace passed 905/905 on each target. LEAN approved
10,576/14,714 wasm32 sites. Native integration is pending.

## Joined check and layout cursor mutation coverage

The twenty group graph through 8a87126459 passed 128/128 steps.
Shared tests passed 86/86 on each target. LEAN approved 12,665
of 21,702 joined sites and left 9,037 residual. Ten native owners
built and linked. The focused run through 8440e24294 passed
216/216 tests on each target across 22 units with 21,027
observations and 183/183 refused mutations.

## Dispatch controller

The default probe added 1,260 observations and reproduced all
prior vectors, giving 50,679 default and 90 AppKit. Focused native
tests passed 10/10 and caught 9/9 edits. The adapter compiled with
15 warnings. The native and wasm32 traces passed 915/915 each.
LEAN approved 10,620/14,780 wasm32 sites. Integration is pending.

## Integrated geometry and layout batches

Through 8440e24294 the adapter matched all 49,509 stock observations
and 29 live observations and caught 40/40 injected faults. Stock
and overlay each passed 457 and failed app_and_declared_fixture_plans
at tests/census.rs:344. Both report "census differs at line 1" and
SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
Both cost runs passed 25 and ignored six. The overlay retained
154,672 bytes at one row, 81,682,756 at 10,000 rows and 8,153 per
added row. The harness exited with "2 integration runs failed or
diverged."

## Mounted parent and cut

The stock probe added 975 observations, for 51,654 default and
90 AppKit. Focused native tests passed 76/76 and caught 8/8 faults.
Rust metadata initially failed E0502 on the window program loan.
The disjoint field borrow compiled with 15 warnings. The first
full trace passed 990/991. All arms failed test_cp_mounted_gate
when registration required a ready flag as well as a mounted
session. Registration again requires only the original mount gate.
The position reader checks readiness independently.
After correction the full trace passed 991/991 on each target.
LEAN approved 10,726/14,886 wasm32 sites. The upstream merge is
current through 31a620780c. Compiler notes and all 517 vendored
K files and four adapters were unchanged.

## Layout iterator sweep

The initial independent sweep rejected 142/151 edits. After checking
the terminal cursor and the request type for both providers, the
second sweep rejected 151/151 edits, with zero timeouts.

## MountedRegion size regression

Through e9fe3e4b7d the overlay failed the unmodified layout test
at state_work_tests.rs:509, "assertion left == right failed",
left 328 and right 344. The adapter now keeps the typed position
returned by K at registration for placement and feedback. The
corrected bridge compiled with 15 warnings. Rerun pending.

## Replay through op 217 and pane provider

The replay command passed 15/15 CLI checks and 991/991 trace
tests on native and wasm32, with 51,744 observations and 612
portable vectors. The pre-correction integration above matched
all 51,744 observations and 29 live keys, and caught 40/40 faults.
Stock passed 457 plan tests and failed census. The overlay passed
456 and failed census and layout. Both passed 25 cost tests and
ignored six. The harness exited with "2 integration runs failed
or diverged."

Op 218 added 1,728 stock observations, reaching 53,382 default
and 90 AppKit. Focused tests passed 13/13 and caught 8/8 faults.
Both full traces passed 1,004/1,004. The native three-arm run
took 49,795 ms. The wasm32 build took 38,129 ms with LEAN
10,788/14,961. Rust metadata compiled with 15 warnings.

## Turn checks through op 218

All 25 focused units passed 315/315 tests on each target over
24,990 observations. All 208 seeded changes failed their tests.
The unchanged MountedRegion size test passed on the rerun.
The overlay still failed the pinned census at line 1.

## Snapshot cursor

The initial probe failed with E0505 moving the plan while borrowing
its name. The fixture now exposes its static literal lifetime.
The stock harness added 10,240 cases, reaching 63,622 default and
90 AppKit. Focused native passed 33/33 and rejected 10/10 mutations.
Full traces passed 1,037/1,037 on both targets. Three-arm native
took 78,546 ms. The wasm32 build took 56,963 ms, LEAN 10,871/15,077.
The native bridge compiled with 15 warnings. Coverage stays partial.

## Pane and layout integration through 5e3173bac3

The original size test passed. Both builds passed 457 plan tests
and failed only app_and_declared_fixture_plans at tests/census.rs:344.
Both reported "census differs at line 1" and SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
Both cost runs passed 25 and ignored six. Overlay memory was 154,688
bytes at one row, 81,682,772 at 10,000 rows and 8,153 per added row.
All 53,472 observations and 29 live keys matched stock. The suite
caught 40/40 faults and exited "2 integration runs failed or diverged."

## Failure views

Op 220 added 3,200 cases for 66,822 default and 90 AppKit.
Focused tests passed 17/17 and caught 9/9 faults. A duplicate
boot_step_carry mutation anchor now includes the next line so it
still modifies only the boot function. All anchors are unique.
Both targets passed 1,054/1,054 full trace tests. Three-arm native
took 93,745 ms. The wasm32 build took 78,070 ms with LEAN
10,932/15,163. The adapter compiled with 15 warnings. The local
merge remains current through 31a620780c with 517 unchanged
vendored K files, four adapters and the same compiler notes.

## Book reads and account mode

Op 221 added 2,048 stock cases, reaching 68,870 default and
90 AppKit. Focused native passed 17/17 and rejected 8/8 faults.
Both full traces passed 1,071/1,071. Native three-arm took
104,991 ms. The wasm32 build took 76,867 ms with LEAN
10,972/15,227. The initial Rust bridge failed E0599 because
MountedState has no is_some. Calling as_ref first fixed it and
the adapter compiled with 15 warnings.

## Joined graph through 6d93378f93

The joined run passed 128/128 steps across 20 group directories.
All 86 shared tests passed on native and wasm32. LEAN approved
12,732 of 21,774 sites. Ten native owners linked successfully.

## Visible failure reads

The first graph fixture panicked at read_step.rs:68 with "index
out of bounds: the len is 12 but the index is 12". The fixture
now reserves the final out-of-range mutation's sentinel cell.
The stock probe added 5,120 observations, reaching 73,990 default
and 90 AppKit. Focused native passed 21/21 and refused 8/8 faults.
Both full traces passed 1,092/1,092. Three-arm native took 113,206
ms. The wasm32 build took 72,965 ms with LEAN 11,038/15,318.
Rust metadata compiled with 15 warnings.

## Nested failure observation

Op 223 added 6,144 stock cases, reaching 80,134 default and
90 AppKit. Focused native passed 25/25 and rejected 9/9 faults.
Both full traces passed 1,117/1,117. Three-arm native took
103,122 ms. The wasm32 build took 70,119 ms with LEAN
11,115/15,417. The adapter compiled with 15 warnings.

## Canonical sections and event faults

The initial op 224 replay reported LSR0105, "binary operands have
different integer types: u64 and u32". Explicitly sizing the shift
count and putting the typed operand first fixed the probe. It added
1,728 cases for 81,862 default and 90 AppKit. Focused native passed
13/13 and rejected 9/9 seeded faults. Both full traces passed
1,130/1,130. Three-arm native took 102,844 ms. The wasm32 build
took 65,722 ms with LEAN 11,197/15,533. The adapter compiled with
15 warnings.

The first independent event run exited 127 before seeding because
the runner's shell did not understand source. Using the portable dot
command loaded the same environment. The sample rejected 38/40
changes. After adding checks for kind 255, invalid continuations and
terminal state, the full sweep rejected 166/167 with no timeouts.
One equivalent larger scratch array is in mutation-survivors.tsv.

## Integration through 91d4beeba1

Stock and overlay each passed 457 plan tests and failed only the
pinned census with identical SHA-256 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
Both cost runs passed 25 and ignored six. Overlay bytes were
154,688 at one row, 81,682,568 at 10,000 rows and 8,153 per added
row. The adapted trace stopped at integrate.py:350, "resource
lookups or settlement decisions differ". It had 55 of 56 decisions.
The missing op 51 was the failed nonpending head in resources.
The later fault checks did not run. No rung increase.

## Action hook registration and visibility

The failed resource query now uses the visibility provider without
fetching the pending cell, value or stand-in. Its focused replay
passed 17/17 and caught 8/8 faults. Op 225 added 1,664 observations,
for 83,526 default and 90 AppKit. Focused native passed 129/129
and caught 7/7 faults. The full run passed 1,259/1,259 on each
target before strengthening a private test. Native three-arm took
100,497 ms. The wasm32 build took 71,319 ms with LEAN 11,350/15,686.
The Rust adapter compiled with 15 warnings. The independent sweep
rejected 32/35 initially, then 35/35 after reusing a nonempty reply
buffer on inspection. There were no timeouts. Integration pending.

### Mounted design scans

Op 226 added 2,048 default observations. The harvest has 85,574 default
and 90 AppKit rows. Focused replay passed 17/17 and rejected 9/9 seeds.
Native three-arm passed 1,276/1,276 in 111,065 ms. Wasm32 replay passed
1,276/1,276 after an 84,690 ms build with LEAN 11,413/15,781.
The adapter compiled with 15 warnings. Integrated tests pending.
The hooks row remains partial on rung 2.

### Action hook and book integration

The turn suite through op 225 passed 570/570 on native and wasm32
across 32 units and 55,134 observations. It rejected 268/268 seeds.
Integration through the hook change before its final private test
matched all 83,616 observations including failed resource visibility
and caught 40/40 faults. Both core-plan runs passed 457 with the
one existing failure app_and_declared_fixture_plans at census.rs:344.
Both census hashes still start 7158f7fd. Final output was
“RuntimeError: 2 integration runs failed or diverged. See rung 3.”
Both cost runs passed 25 with 6 ignored. Adapted first revision
memory was 154,596 bytes for one row and 81,682,772 for ten thousand,
8,153 per row. The stock figures were 149,038 and 81,677,684.

### Large direct slot values

Op 227 added 9 cases for 85,583 default and 90 AppKit rows. Focused
replay passed 10/10 and caught 6/6 seeds. Native three-arm passed
1,286/1,286 in 110,416 ms. The first wasm32 build failed with
“stack frame size (132544) exceeds limit (65536)” in the loan trace.
The 256 KiB test stack build passed in 56,344 ms with LEAN
11,444/15,831 and Node passed 1,286/1,286. The adapter compiled with
15 warnings. Integration pending. No rung change.

### Runtime slot pool

Op 228 added 30 live trees with up to 133 enclosing options for
85,613 default and 90 AppKit rows. The first focused run passed
17/32 with “Trap(Overflow ... outside Scalar(U64))” in the test
digest. Explicit wrapping matches the Rust checksum. The next
run passed 32/32 but the seeded zero child count looped. I stopped
that mutant and added rejection of inconsistent stack sizes.
Focused replay then passed 32/32 and rejected 9/9 seeds. Native
three-arm passed 1,318/1,318 in 91,990 ms. Wasm32 replay passed
1,318/1,318 after a 59,882 ms build with LEAN 11,543/15,951.
Adapter metadata passed with 15 warnings before routing op 228
through the region dispatcher. Integrated retest pending.

### Integration through direct value depth

The adapter matched 85,673 stock observations, including eight
larger pooled reads, and rejected 40/40 seeds. Both core-plan
runs passed 457 with the sole failure app_and_declared_fixture_plans
at census.rs:344. Census bytes still match. The harness ended with
“RuntimeError: 2 integration runs failed or diverged. See rung 3.”
Both cost runs passed 25 with 6 ignored. Adapted first revision
memory was 154,688 and 81,682,772 bytes for one and ten thousand
rows, or 8,153 per added row.

### Direct batch positions and resource reply validation

Op 229 added 1,024 cases for 86,637 default and 90 AppKit rows.
The initial probe used u64::from(SlotsId) and failed E0277.
Reading its inner u32 fixed it. The scratch seed filter initially
matched an unrelated batch_step edit. Matching the committed
batch_step_ prefix fixed that. A replacement literal inferred u32
and failed LSR0105. The corrected u64 seed is rejected by a test.
Focused replay passed 17/17 and caught 8/8 seeds. Native three-arm
passed 1,335/1,335 in 95,340 ms. Wasm32 replay passed 1,335/1,335
after a 62,345 ms build with LEAN 11,609/16,044. Adapter metadata
passed with 15 warnings. Integration pending.

The independent book sweep rejected 216/249 with no timeouts. New
tests exercise reused replies and out-of-phase requests. The focused
book replay passed 17/17 and caught 8/8 seeds again. Repeat sweep
pending. No status changes.

### Live command lists

Op 230 added 18 cases for 86,655 default and 90 AppKit rows. The
first test build rejected the local name out with LSR0002. Renaming
it decoded fixed the build. Focused replay passed 19/19 and caught
7/7 seeds. Native three-arm passed 1,354/1,354 in 89,902 ms. Wasm32
replay passed 1,354/1,354 after a 65,908 ms build with LEAN
11,657/16,108.
Adapter metadata passed with 15 warnings. Integration pending.

### Resource query mutation sweep

The rerun refused 248/249 with no timeouts. Its one survivor sets
next to 4 unconditionally for a found name. Mode 0 already does so.
Modes 1 and 2 replace it with 5 or 2 before any read. The new
mutation-survivors.tsv row records that equivalence.

### Value transfer across the session adapter

Op 231 added 771 cases for 87,426 default and 90 AppKit rows.
Focused replay passed 7/7 and rejected 6/6 seeds. Native three-arm
passed 1,361/1,361 in 93,651 ms. Wasm32 replay passed 1,361/1,361
after a 64,982 ms build with LEAN 11,682/16,143. The adapter
compiled with 15 warnings. Integration pending. No rung change.

### Canonical graph prefix

Op 232 added 960 cases for 88,386 default and 90 AppKit rows.
A scratch probe initially ran from the parent directory and failed
with “No module named inputs”. Running from session fixed it.
Focused replay passed 16/16 and rejected 6/6 seeds. Native three-arm
passed 1,377/1,377 in 93,534 ms. Wasm32 replay passed 1,377/1,377
after a 63,910 ms build with LEAN 11,720/16,206. The adapter compiled
with 15 warnings. Integration pending. No rung change.

### Integrated checks through the live command queue

All 86,745 observations matched stock. The run covered 39 additional
pooled direct reads, 81 queued commands, zero exceptional command
loans and a 70,010-byte argument list. It rejected 40/40 faults.
Both core-plan runs passed 457 with the sole failure
app_and_declared_fixture_plans at census.rs:344. Both census files
have the original SHA256 beginning 7158f7fd. Final output was
“RuntimeError: 2 integration runs failed or diverged. See rung 3.”
Both cost runs passed 25 with 6 ignored. Adapted first revision
memory was 154,588 and 81,682,764 bytes, 8,153 per added row.
The repository check passed across 74,509 files.

### Wide action projections

Op 233 added 8 mounted actions for 88,394 default and 90 AppKit
rows. Focused replay passed 9/9 and caught 6/6 faults. Native
three-arm passed 1,386/1,386 in 88,977 ms. Wasm32 replay passed
1,386/1,386 after a 59,032 ms build with LEAN 11,766/16,262.
Adapter metadata passed with 15 warnings. Integration pending.

### Initializer installation

Op 234 raised the default set to 96,586 rows with 90 AppKit rows.
The first scratch probe had an escaped newline in the extraction
anchor (ValueError: substring not found), then E0597 for the mock
questions lifetime. Corrected both before harvesting. Focused replay
passed 33/33 and caught 10/10 faults. Native three-arm passed
1,419/1,419 in 73,466 ms. Wasm32 passed 1,419/1,419 after a 50,803 ms
build with LEAN 11,816/16,341. Adapter metadata passed with 15 warnings.

The preceding wide integration failed drawn_turn_work_counts_index_entries_and_allocated_bytes
at work_tests.rs:356. For 100 rows the output was
“100 one-cell: [1, 1, 3, 131, 40732] exceeds [4, 1, 8, 512, 32768]”.
10,000 and one million rows used 40,764 and 40,748 bytes.
Moved the common adapter scratch buffers back to the stack and retained
growth for deep or wide inputs. The unchanged test awaits a rerun.

The wide overlay passed 456/458 versus stock 457/458. Both cost runs
passed 25 with 6 ignored. The adapted check stopped at “RuntimeError:
unexpected K write-site reads 567”. The checker omitted the eight new
op 233 last_write_pc calls. Decoding the destination of each wide store
from the stock vectors reproduced all 567 reads in order. The updated
check requires those eight calls as well.

### Derive, guard and action programs

Op 235 added 1,192 cases, bringing the harvest to 97,778 default
and 90 AppKit rows. Focused replay passed 10/10 and caught 8/8
faults after fixing an invalid assignment target in the test at
program_step.lsrk:151. Native three-arm passed 1,429/1,429 in
85,062 ms. Wasm32 replay passed 1,429/1,429 after a 57,109 ms
build with LEAN 11,918/16,470. Adapter metadata passed with 15 warnings.
The preceding initializer overlay passed the unchanged allocation test.

### Design scan mutation sweep

The first independent run rejected 199/227, with 28 survivors and zero
timeouts. Added cursor reuse, invalid phase, site and binding boundaries
and maximum count tests. The rerun rejected 223/227, with no timeouts.
One equivalent advance and three masks hidden by literal precedence
are documented in session/mutation-survivors.tsv.

### Integrated checks through initializer installation

All 96,676 observations matched stock, including 567 write-site
reads and eight wide actions. All 40 faults were rejected. Both
core-plan runs passed 457/458. Both cost runs passed 25 with 6
ignored. First revision memory was 154,680 and 81,682,764 bytes
for the overlay, 8,153 bytes per added row. The single failure in
both core-plan runs was app_and_declared_fixture_plans at census.rs:344.
The census SHA256 remains 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The final diagnostic remains “RuntimeError: 2 integration runs failed
or diverged. See rung 3.”

### Region selection

Op 236 added 8,320 stock traces, bringing the harvest to 106,098
default and 90 AppKit rows. Focused replay passed 17/17 and caught
10/10 faults. Native three-arm passed 1,446/1,446 in 95,061 ms.
Wasm32 replay passed 1,446/1,446 after a 57,094 ms build with LEAN
11,956/16,535. Adapter metadata passed with 15 warnings. Integration
is running. The independent program cursor sweep rejected 202/211
with no timeouts. Additional count and cursor reuse assertions passed
10/10 focused tests after this full replay. The sweep is rerunning.

### Initial binding setup

The program cursor rerun rejected 211/211 independent faults, no
timeouts. Op 237 added 8,192 cases, reaching 114,290 default and
90 AppKit rows. Focused replay passed 33/33 and caught 11/11 faults.
Native three-arm passed 1,479/1,479 in 101,737 ms. Wasm32 replay
passed 1,479/1,479 after a 61,930 ms build with LEAN 12,012/16,608.
Adapter metadata passed with 15 warnings. The region overlay has
passed 457/458 in core-plan with only the stock census failure.

### Publication during layout

Op 238 added 768 cases, reaching 115,058 default and 90 AppKit rows.
Focused replay passed 7/7 and caught 8/8 faults. Native three-arm
passed 1,486/1,486 in 109,844 ms. Wasm32 replay passed 1,486/1,486
after a 76,601 ms build with LEAN 12,026/16,634. Adapter metadata
passed with 15 warnings. Integration pending.

### Region attachment

Op 239 added 1,920 cases for 116,978 default and 90 AppKit rows.
Focused replay passed 9/9 and caught 7/7 faults. Native three-arm
passed 1,495/1,495 in 106,014 ms. Wasm32 replay passed 1,495/1,495
after a 67,418 ms build with LEAN 12,056/16,673. Adapter metadata
passed with 15 warnings. Integration pending.

### Integrated checks through region selection

All 106,188 observations matched stock and all 40 faults were rejected.
Core-plan passed 457/458 on both runs. The only failure was the same
census at census.rs:344, still with SHA256 beginning 7158f7fd.
Both cost runs passed 25 with 6 ignored. Overlay first revision memory
was 154,680 and 81,682,764 bytes, 8,153 per added row. Final output
was “RuntimeError: 2 integration runs failed or diverged. See rung 3.”

### Staging and installation

Op 240 added 384 cases, reaching 117,362 default and 90 AppKit rows.
Focused replay passed 7/7 and caught 8/8 faults. Native three-arm
passed 1,502/1,502 in 108,298 ms. Wasm32 replay passed 1,502/1,502
after a 71,170 ms build with LEAN 12,071/16,710. Adapter metadata
passed with 15 warnings. Integration is running.

### Launch router

Op 241 added 256 cases, reaching 117,618 default and 90 AppKit rows.
Focused replay passed 9/9 and caught 7/7 faults. Native three-arm
passed 1,511/1,511 in 104,374 ms. Wasm32 replay passed 1,511/1,511
after a 73,351 ms build with LEAN 12,087/16,742. Adapter metadata
passed with 16 warnings. Integration pending.

### Provider selection

Op 242 added 3,840 cases for 121,458 default and 90 AppKit rows.
Focused replay passed 33/33 and caught 6/6 faults. Native three-arm
passed 1,544/1,544 in 109,338 ms. Wasm32 replay passed 1,544/1,544
after a 59,467 ms build with LEAN 12,137/16,801. Adapter metadata
passed with 16 warnings. Integration pending.

### Integrated checks through the final mount callbacks

All 117,452 observations matched stock. The run rejected 40/40
faults. Both core-plan runs passed 457/458. The sole failure was
the same census at census.rs:344. SHA256 starts with 7158f7fd.
Both cost runs passed 25 with 6 ignored. Overlay first revision memory
was 154,680 and 81,682,764 bytes, 8,153 per added row. Final output
was “RuntimeError: 2 integration runs failed or diverged. See rung 3.”

### Candidate setup

Op 243 added 2,048 cases for 123,506 default and 90 AppKit rows.
The first adapter build failed E0308 at mount.rs:266, expected (),
found Option<HostFacts>. The bridge now discards the replaced facts
as the original does. Metadata passed with 16 warnings. Focused
replay passed 17/17 and caught 10/10 faults. Native three-arm
passed 1,561/1,561 in 103,597 ms. Wasm32 replay passed 1,561/1,561
after a 63,187 ms build with LEAN 12,162/16,836. Integration pending.

### Combined build through f1e44fab6c

The combined run passed 128/128 steps across 20 group directories.
The 86 shared tests passed on native and Wasm. LEAN approved 12,956
of 22,060 sites and left 9,104 residual. All ten owner archives linked
in one executable. The updated joined-evidence.json covers the router
change. Provider selection and carry follow that snapshot.

### Carried dialog selection

Op 244 added 5,488 cases for 128,994 default and 90 AppKit rows.
Focused replay passed 29/29 and caught 8/8 faults. Native three-arm
passed 1,590/1,590 in 127,773 ms. Wasm32 replay passed 1,590/1,590
after a 68,678 ms build with LEAN 12,245/16,939. Adapter metadata
passed with 17 warnings. Integration is running.

### Root derive selection

Op 245 added 4,128 rows for 133,122 default and 90 AppKit cases.
Focused parity passed 17/17 and killed 10/10 seeded faults. Native
three-arm replay passed 1,607/1,607 in 175,694 ms. Wasm32 replay
passed 1,607/1,607 after a 104,046 ms build with LEAN 12,293/17,017.
Adapter metadata passed with 18 warnings. The preceding npm run check
passed 22/22 over 74,544 files, 337 LLP documents and 2,475 references
in 20.97 seconds. No coverage promotion.

### Provider refresh through 6af607bf61

521 K files and four adapter files verified byte for byte. The first
ledger check failed with AssertionError on clocks/vendor/engine/core-eval/traps.lsrk.
The shared vendor path now resolves with precedence for any private
copy. The aggregate contains 115 unique paths and the same rung totals
after retiring the index fallback. Compiler and compiler notes unchanged.

### Launch setup

Op 246 added 2,304 cases for 135,426 default and 90 AppKit rows.
Focused parity passed 17/17 and killed 7/7 seeded faults. Native
three-arm passed 1,624/1,624 in 198,186 ms. Wasm32 replay passed
1,624/1,624 after a 93,991 ms build with LEAN 12,324/17,066.
The adapter metadata check passed with 18 warnings on the original
and refreshed providers. The refreshed replay runs separately.

### Index limits

The new loan and address tests passed 4/4 in native three-arm parity
and 4/4 in Node on wasm32, LEAN 14/20. These are interface tests.
The index writer still needs to connect segmented storage and the
ordered undo stream. The caught-overflow difference in rollback_limit.rs
remains open. The ledger stays unchanged.

### Integrated through 01d6887d45 and refreshed setup

Stock and overlay passed 457/458 core-plan tests. Both failed only
app_and_declared_fixture_plans at tests/census.rs:344 with
"census differs at line 1" and identical 7158f7fd9ec1 census hashes.
Both passed 25/25 cost tests with six ignored and 8,153 bytes per row.
The overlay matched all 129,084 stock observations and caught 40/40
faults. The driver returned "2 integration runs failed or diverged"
for the two census exits. Rung 3 remains blocked.

The provider refresh through 6af607bf61 passed 1,624/1,624 on native
three-arm in 161,077 ms and 1,624/1,624 on wasm32 after a 107,592 ms
build, LEAN 12,327/17,077. The new clocks formatter duplicated the
writer_timer seed literal. Scoping that edit to the original ce_put
argument restored 1,210 unique seed locations. The focused timer trace
passed 1/1 and caught the original case change, 0/1 on the mutant.

### Joined map signature correction

The first joined build through 6af607bf61 failed LSR0106 on six
arguments to seven-argument cp_rows_change and LSR0105 on CoreColumnRead
where windows expected u64. The parent now passes presence on insert
and removal and reads presence for membership. The 28 original zero
set operations and initial store checks passed 2/2 on native three-arm
and 2/2 on wasm32, LEAN 149/263. The complete join is being rerun.

### Page projection at launch

The page test passed 1/1 and caught all five faults. Native three-arm
passed 1,625/1,625 in 212,044 ms. Wasm32 replay passed 1,625/1,625
after a 135,383 ms build with LEAN 12,442/17,259. Metadata passed with
19 warnings including the unused Rust lengths function. The adapter
still allocates projections. The integrated comparison is running.

### CLI handoff

The existing AdmissionSite and refusal interface covers the 1,999
requested CLI lines. Added the vendor index to EXPORTS.md. Rechecked
4/4 native three-arm and 4/4 wasm32 tests, LEAN 55/102. The earlier
joined and integrated checks were interrupted before completion.
The integrated retry now includes resource matching.

### Product binding

Published the Apple (1,646 lines) and Android (1,194 lines) product
interface with the existing IntoPlan and selection providers. Native
three-arm passed 3/3 and Node on wasm32 passed 3/3, LEAN 177/257.
This covers 36 column combinations, refusal, stale identity and shared
plan release. CLI Handler IDs refer to the plan handler table, verified
at check_admit.rs. Downstream adoption has not been measured.

### Engine-scoped settings

Native three-arm and wasm32 each passed 1/1 engine/store lifetime
scenario, LEAN 183/267. This publishes the requested 1,424-line
Apple settings interface. Host callbacks and reference destruction
remain provider operations.

### Carried resource selection

Op 247 added 4,128 rows for 139,554 default and 90 AppKit observations.
Focused tests passed 18/18 and killed 8/8 seeded faults. Native
three-arm passed 1,643/1,643 in 200,755 ms and wasm32 passed
1,643/1,643 after a 125,120 ms build, LEAN 12,520/17,354.
Adapter metadata passed with 20 warnings. Integration is running.
