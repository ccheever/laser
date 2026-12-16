# Entity store lane report

This is a **partial port** on `lane/game-store-lead`. The full crate has no rung 3 claim. Shipping Rust stays. The original public interface, plan and shared record file were frozen together at `18252870`. SHA-256 of types.lsrk remains `8a9160f1a510f9ceae8e9122d3e47420f81f94a370dc2a1fe5a4514c03180131`. All 61 paths and physical line counts match BRIEF.md.

## History and retained schemas at 6af607bf61

The build dispatch for the original failure at `9103dc16d5` has landed. Two later group updates at `2eb275736a` exposed a new failure. At 01:21 Pacific on December 16 a fresh checkout of the published integration branch at `6af607bf61` still failed before invoking Laser, in 0.281 seconds.

```text
ValueError: store/history_owner.lsrk: unresolved column.lsrk import gs_column_turn
```

The [driver](oracle/build.py) in `2dd887e83f` resolves a public declaration in the importing file's directory first, then in shared modules. It requires GsHistory alongside the six earlier owners. Omitting any owner, omitting both store owners from the earlier gate together or trying to supply a missing local declaration from an unrelated group all failed.

| Clean integration checkout with local changes | Native64 bytes | Wasm32 bytes | Lean approvals per target | Runtime checks per target | Elapsed |
|---|---:|---:|---:|---:|---:|
| `2eb275736a` plus only the driver | 78,160 | 57,755 | 1,058 / 1,690 | 632 | 2.331 s |
| `6af607bf61` plus only the driver | 78,160 | 57,755 | 1,058 / 1,690 | 632 | 3.875 s |
| `6af607bf61` fast-forwarded to the lead at `406cfba1b7` | 78,496 | 58,047 | 1,061 / 1,693 | 632 | 3.756 s |

All three compiled 81 production K files and seven owners. The last run started with an empty cache and executed only two Lean release builds. Forcing either build to fail stopped the command. The checkout stayed clean. The coordinator still needs to merge the driver into the published branch.

I verified a single-commit Git bundle, `game-store-build-2eb275736a.bundle`, in the lane root. It contains only `2dd887e83f` and requires its parent `2eb275736a`. Merging it into the failing checkout changed only `oracle/build.py` and both builds passed in 7.971 seconds. Merging the lead branch afterwards produced the exact tree of `82c71b2fbe`. A new clone of that tree passed in 9.238 seconds, with the same sizes and proof counts as the full lead build above. Each injected target failure still returned a failing exit status. The checkpoint check verified all 2,548 inputs and reproduced all 12 reports.

The first full check then failed at `store/src/holds.rs:84:42` with `error[E0615]: attempted to take value of method fallback on type &column::Column`. The [combined adapter](oracle/adapter/overlay.py) now reads the retained schema through the column accessor. Each group can still apply its own adapter to stock Rust. The next release check passed for store and core without the two earlier warnings.

The full [combined check](evidence.json) passed in 11 minutes 48 seconds on compiler `3214567e`. It exercised all eight groups, including 350 individually traced cases and 700 detected omissions. The Rust suites passed 370 store and 887 core tests with 24 ignored. All 2,548 inputs to the saved check matched the lead tree after updating the fault record. The six group-owned directories stayed byte-for-byte identical. The [current totals](#current-integrated-checkpoint) cover only the operations named in the [group ledgers](#results-by-group).

The [component sweep](base/component-audit.json) detected 39 of 40 changes after a new maximum-base case caught a missed overflow boundary. The remaining change repeats the identical failing read. The [experiment](research.md#direct-list-slots-and-page-history) records both attempts and the deferred vendor refresh.

The separate `./check.sh groups` run finished in 4 minutes 19 seconds. The aggregate, all eight group reports, the tools and client evidence and the fault record matched the first run byte for byte. All eight groups passed again.

The first repository gate reported `LLP references and metadata: spawnSync python3 ETIMEDOUT` and `2 check(s) failed in 60.02s.` All seven budget checks, 22 regression tests and issue formatting passed. An independent `python3 ref-check` took 119.69 seconds and passed with 337 LLP documents, 2,549 references in 83,005 files and zero unchecked references. The unmodified `npm run check` subsequently passed in 32.78 seconds with the same reference counts.

## Joined owner check at abb2834c40

I omitted both store owners from a scratch copy of `e7b2565e3f`. The old build accepted 78 files with only four owners. Lean approved 981 of 1,538 checks on each target. Both output sizes matched those of the complete program, so size alone could not expose the omission.

The [driver](oracle/build.py) now requires GsSchema and GsByteColumn alongside GsWork, GsSlots, GsSlab and GsHolds. I repeated the two omissions together and then omitted each of the six owners in turn. All seven commands failed before invoking Laser and named the missing owners.

I applied only the `check.sh` dispatch from `fe1e465743` and the `oracle/build.py` driver from `abb2834c40` to a clean checkout of the reported failure at `9103dc16d5`. Both targets built 77 production files and six owners in 2.830 seconds. Lean approved 928 of 1,492 checks per target.

A fresh local clone of `31a620780c` fast-forwarded to `abb2834c40`. With an empty cache, `./check.sh build` joined 80 K files and six owners in 2.950 seconds. Lean approved 1,020 of 1,620 sites per target. The other 600 retain runtime checks. The only commands recorded by the tool guard were the native64 and wasm32 Lean builds. Forcing either target to fail stopped the command. The checkout stayed clean.

## Borrowed column checks at 0915bae255

The [full combined check](evidence.json) passed in 9 minutes 17 seconds. Store passed 370 tests and ignored 5. Core passed 887 and ignored 19. No test failed. All eight groups passed with 350 cases and 700 omission checks. The group-owned reports were unchanged. The two existing store adapter warnings remain in the release check.

A fresh local integration checkout with the lead changes built 80 production K files and six owners in 3.888 seconds. The only compiler commands were Lean release builds for native64 and wasm32. Each target approved 1,020 of 1,620 checks. Each forced target failure stopped the build. The checkout stayed clean.

The [new client](oracle/identity/hold_client.rs) runs beside the [holds slot check](holds/oracle/slot_check.py). It uses the generated K owner and original Rust tables with 64 and 512 rows per page. The caller retained a typed store borrow and resolved the correct via, primary and fallback references. A second store with identical public IDs could not supply a via reference. The [escape control](oracle/identity/escape.rs) failed as expected with E0515. See [the lifetime limit](BLOCKERS.md#lifetime-of-a-column-lookup). No K source or K vectors changed. The 349 prior seeded refusals were verified by input hash. No coverage claim changed.

## Integration build fix for 9103dc16d5

I reproduced the coordinator's failure on a clean checkout of `9103dc16d5`. The old dispatcher passed `build` to the Rust harness. It stopped at `oracle/run.py:280` on `assert sys.argv[1:] in ([], ['bench'])` with `AssertionError`. The unchanged integration tip at `31a620780c` had the same store files.

The standalone commit `fe1e465743` has parent `9103dc16d5` and changes only [check.sh](check.sh) and [oracle/build.py](oracle/build.py). It runs the two Lean builds before any Rust workspace setup. The lead branch includes this commit through `a21610a5c2`. The first attempt to merge the separate fix and the full lead changes conflicted in check.sh where both inserted dispatch branches. The merge keeps the standalone build command and the lead's group and consumer checks. I verified that merging the standalone commit first and the full lead branch second now gives exactly the same Git tree as merging the lead directly.

| Clean checkout with empty cache | Production K files | Owners | Lean approvals on each target | Elapsed |
|---|---:|---:|---:|---:|
| 9103dc16d5 with the standalone fix | 77 | 6 | 928 / 1,492 | 3.518 s |
| 31a620780c with the standalone fix | 77 | 6 | 928 / 1,492 | 2.988 s |
| 31a620780c with the fix and then the full lead branch | 80 | 6 | 1,020 / 1,620 | 3.284 s |

These runs used local clones with only game/store and the base snapshots selected. I unset the lane and Rust checkout variables. A command guard allowed exactly two compiler invocations, one release build for native64 and one for wasm32, both with Lean. Extra arguments failed before compilation. Forcing either build to fail returned a nonzero status. The checkouts stayed clean. No K source or test vector changed during this integration check.

## Shared operations at 312292ba53

The [combined check](evidence.json) with the witness and sweep checks at `8c80995371` passed in 24 minutes 9 seconds. This includes Rust compilation, integration and all omission probes. The separate K-only build took 92.62 seconds. All 2,520 checkpoint inputs matched the lead tree. The eight groups replayed 350 cases and caught all 700 individual omissions. All 33 shared tests passed on native, the sanitizer build, Pilot and Wasm. The independent group files stayed intact.

I fetched the lead changes into a local clean clone of the integration branch at `31a620780c`. The build at `7701040cde` took 18.740 seconds. I fast-forwarded the same clean checkout to `b83a31c9c3` and ran with another empty cache. The build took 49.865 seconds under load. It joined 80 production files and six owners. Native64 produced 78,160 bytes and wasm32 produced 57,755 bytes. Lean approved 1,020 of 1,620 checks for each target and the other 600 remained checked at runtime. The guard recorded exactly the two Lean builds. A forced failure of either target stopped the command. The checkout stayed clean.

[The shared operations](EXPORTS.md#component-identity-locations-and-watch-events) now bind a concrete type key to its declaration, intern and resolve source locations, select repeated watches and publish retained event bytes. The final change at `312292ba53` checks registry capacity before allocating a key. A cold clean build of this revision took 92.62 seconds with identical counts and sizes. Both forced target failures were detected again. The [native client](oracle/identity/client.rs) recovered two distinct declarations with matching public IDs and the two original static Location references. A direct import into the persistent owner failed. The [minimal pair](BLOCKERS.md#owner-imports-on-3214567e) shows why that client joins the functions. The host still owns concrete witnesses, typed references and arbitrary codecs. No file changes rung on this evidence.

The initial repository check stopped at `caps tests: spawnSync /opt/homebrew/Cellar/node/26.9.0/bin/node ETIMEDOUT`. Issue and reference checks then also timed out and the gate reported `4 check(s) failed in 60.30s.` Two retries reached the same timeout in 60.46 and 60.31 seconds. Running the four component commands separately passed all seven budgets, 22 regression tests, the issue check and the reference check over 337 LLP documents and 2,475 references in 74,445 files. The regression tests alone took 153.12 seconds. With the regenerated evidence staged, the unmodified `npm run check` then passed in 45.31 seconds with all 22 tests and the same reference counts. See [the four individual sweep results](research.md#type-and-location-witnesses-on-3214567e). The [current sweep](shared/groups/operations-audit.json) detected 39 of 40 changes at the fast stage. The remaining comparison is equivalent on an empty suffix, as recorded in [the survivor ledger](mutation-survivors.tsv).

## Integration at 31a620780c

The lead merged `9103dc16d5` and then `31a620780c`. The second merge brought no changes under game/store or the base snapshots. I fetched the lead branch at `3ff621ee2b` into a fresh local clone of `31a620780c` and merged it into the disposable integration branch. Git reported no conflicts. With an empty cache the resulting checkout built in 5.044 seconds and stayed clean. A wrapper recorded exactly two Lean builds, with no Rust or test invocations.

The merge takes the published versions of all six conflicted files. The notes, ledgers and independent evidence in holds and store match the integration parent byte for byte. The full combined check passed in a scratch copy in 16 minutes 15 seconds. It verified all eight groups and regenerated their combined evidence without altering any independent group files. The release check reported two unnecessary-parentheses warnings in the generated store adapter. The lead keeps the [eight joined reports](oracle/joined) outside the group directories.

The first K-only build stopped with `K line 4322: imports require a native K project or a script entry`. The driver now resolves the schema owner's imports against `shared/listed.lsrk` and excludes the three intentionally invalid examples under `holds/repro`. It builds all six owners, including GsSchema and GsByteColumn. In a clean copy of the integration parent with only the build driver and dispatch added, both targets passed on 77 production files with 928 of 1,492 checks proved per target. The merged lead branch built 80 files in 2.224 seconds with 1,000 of 1,590 proved on each target. The remaining 590 sites retain runtime checks.

The [holds delivery replay](holds/oracle/delivery/evidence.json) covers both obsolete sentence inputs in fallback.rs. The [store Miri run](store/miri.json) detects the current-copy alias on both the original and adapted paths in sound.rs. Those results come from the group reports. The combined native check excludes the Miri-only case and still treats the Rust-only assertion helper as a negative control.

## Joined K build on Update 7

The following build measurements apply to the earlier integration snapshot at `aa4e82d684f`.

The coordinator's clean checkout at `aa4e82d684f` rejected `./check.sh build` at the argument check for `bench`. I applied only the new dispatch and [driver](oracle/build.py) from `8e2e37b9b0` to a local clone of that revision. I also built a clean clone of the lead branch. Both started with empty Laser caches and used the same source for both targets. Times cover the entire command.

| Clean checkout | K files | Owners | Native64 bytes | Wasm32 bytes | Lean approvals per target | Runtime checks per target | Elapsed |
|---|---:|---:|---:|---:|---:|---:|---:|
| Integration plus build fix | 69 | 4 | 66,824 | 50,708 | 832 / 1,316 | 484 | 2.251 s |
| Lead at `8e2e37b9b0` | 72 | 4 | 69,376 | 51,728 | 904 / 1,414 | 510 | 2.358 s |
| Local integration merge, fresh clone | 72 | 4 | 69,376 | 51,728 | 904 / 1,414 | 510 | 2.356 s |

I also merged the entire lead branch at `58bddebb69` into a disposable copy of `port/exact3` at `aa4e82d684f`. The merge applied cleanly. A fresh clone of the merged branch passed `./check.sh build` with the lane and Rust workspace variables unset. Its working tree stayed clean. An independent inventory accounted for every production K source across all eight groups and found no test entries in the join.

A command guard recorded exactly two `laser build` calls with `--lean` per successful run. The first attempt to generate separate owner bindings triggered `rustc` and failed the guard. The final build includes the four owners directly in K. Binding generation stays in the full suite. A copy without Rust sources, Cargo files or K test clients also built successfully. Forcing either target to fail made the command exit nonzero. Invalid owner code, a missing provider symbol and a bad index type each failed separately. The build changes no coverage claims.

A separate [source comparison](research.md#comparing-the-compiler-inputs) found the same 625 top-level definitions on both targets for the integration snapshot with the build fix, and 646 on both targets after the full local merge. The script also rejected ten simulated bad compiler results, five per target, even with a zero process exit code.

After the 21:06 Pacific sync at `aa4e82d684f`, I ran the full `./check.sh` separately on lead commit `17e361f061` to refresh the local checkpoint after the script change. All eight groups passed in 5 minutes 58 seconds. The 350 individual cases detected 700 omissions. All 11 evidence files matched their earlier SHA-256 hashes, and the new checkpoint matched the inputs, compiler, log and test binaries.

## Coverage

| Highest rung | Files | Physical Rust lines in those files |
|---|---:|---:|
| 0 | 6 | 1,185 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 55 | 17,400 |
| 4 | 0 | 0 |
| Total | 61 | 18,585 |

The ledgers report 3 complete sources, 27 partial sources, 25 replayed test files and 6 untouched files. Each file contributes its full input length. Only the operations in a partial ledger row have integrated evidence.

## Staffing and case replay

The lead retains base and index. The six other directories are available to team lanes. The case results below come from the combined run. The independent group reports can cover more cases.

| Group | Cases traced individually | Omissions detected |
|---|---:|---:|
| [base](oracle/joined/base.json) | 16 | 36 |
| [index](oracle/joined/index.json) | 10 | 38 |
| [holds](oracle/joined/holds.json) | 181 | 355 |
| [store](oracle/joined/store.json) | 71 | 140 |
| [save](oracle/joined/save.json) | 16 | 31 |
| [marks](oracle/joined/marks.json) | 11 | 17 |
| [query](oracle/joined/query.json) | 19 | 38 |
| [paged](oracle/joined/paged.json) | 26 | 45 |
| Total | 350 | 700 |

Case counts overlap the workspace tests. Their probes are independent reruns, with separate calls for each test. A Rust-only case earns no K credit. An omission must fail a test, change a checked verdict histogram or change the site or message of a caught panic. Files with unreplayed Miri-only cases remain at rung 0 even where every native case passed.

The base group still needs typed registration, aligned row storage, panic-safe generic callbacks, borrowed reduction results, shared work handles and caller locations. The prepared index now uses K to decide compaction. The [index replay](oracle/joined/index.json) includes both hourly arrival laws and compares the counts they print. The addition of 540 stock observations checks both sides of the shrink threshold. The [index audits](shared/mutations.json) detected 94 of 95 changes. At line 37 of index/prepared.lsrk, `>` becoming `>=` reassigns the same peak at equality.

K now supplies the unbounded PagedVec sequence cap and the exact zero-width refusal when shape assertions are active. Both omitting the call and substituting a successful result failed the original Rust test. All 14 paged schema mutations were detected. Together with the index this gives 108 detections in 109 sampled edits to the four changed K files. The [one equivalent edit](mutation-survivors.tsv) is separate from the targeted mutations below.

An initial omission in the wide shape test produced `AssertionError: ('wide', 'store.gs_through_text', ...)` because the verdict counts did not change. Omitting gs_acquire instead caused one unexpected failure at seed 1,000,000. Six other cases catch panics and therefore needed the additional comparison described in [research](research.md#catching-errors-hidden-by-rust-test-harnesses).

## Shared callback publication

[The 18 new operations](EXPORTS.md#remaining-store-callbacks) cover the remaining entries in the shared inventory. The source-level limits on generic calls, destructive cleanup and Rust loans still apply. The [provider](shared/groups/callbacks.lsrk) and its [client](shared/groups/callbacks_test.lsrk) use frozen record layouts. All 39 eligible original records and the 17 extensions crossed modules. The [remaining sum field](BLOCKERS.md#importing-the-complete-record-set-on-3214567e) still prevents importing GsProgress. All 16 tests of the two operation clients passed on the three native and Pilot arms and in Wasm. The combined client passed the K check both joined and imported. Lean approved 96 of 101 sites in the new callback client on each target. The remaining checks stay enabled. They overlap the 33 shared entries below.

The first callback sweep reported `40 seeded, 38 refused, 0 timed out, 2 SURVIVED`. Separate lengths for generations and reference counts and an empty span at the capacity limit exposed the two mistakes. The revised test includes the [stock Rust observation](oracle/callbacks.rs). The [new sweep](shared/groups/callbacks-audit.json) rejected 40 of 40 changes in its fast stage. Before the index update the main check verified 304 targeted rejection results by regenerating each program and checking its hash, compiler pin, test runner and vendors. It ran the native and Wasm suites and the Rust comparison again.

## Indexed batch state

The lead-owned index now uses K to start edit epochs, count reserved and removed slots, gate arrivals and settlement, compute reserve space and close the phase after band publication. It retains the original fields for Rust tests that observe the pending epoch. Rust still owns typed storage, comparisons, user callbacks and panic delivery. The 36 new observations include missed removals and abandonment. All ten index cases passed, including the two ignored hourly cases, with 38 detected omissions. A substituted successful ABI response carrying an invalid verdict also failed the abandoned-band test.

The first integration attempts found `AssertionError: Group vectors differ from the original Rust execution`, `E0063: missing fields free and values` and `E0609: no field epoch`. The [research notes](research.md#state-of-an-indexed-batch) give the output and fixes. The corrected runs preserve all original test bodies and the exact expected panic payload. Nine additional targeted mutations were detected. The [separate sweep](index/oracle/edits-audit.json) reported `40 seeded, 37 refused, 0 timed out, 3 SURVIVED`. All three equality cases give identical results, with the calculations in [the ledger](mutation-survivors.tsv). The final run verified the isolated inputs from the completed mutation stage by hash and repeated the full positive and Rust comparisons.

## Current integrated checkpoint

The integrated check used Update 7, `3214567e`. The [consumer check](oracle/adapter/consumers.py) verified 169 bindings at 208 Rust call sites. It rejected all 30 individual file restorations and four in-memory edits to direct slot lookup, schema lookup, history publication and fallback access. See the [comparison](research.md#direct-list-slots-and-page-history).

All 169 linked entries have runtime omission controls. The suite also replaced 15 runtime results with deliberately wrong answers. For other substitutions the check compares the complete emitted Rust files against the reviewed source. The [negative control](BLOCKERS.md#fallback-negative-control) still passes without a K call. The [separate group report](store/miri.json) covers the alias witness in sound.rs.

The index edit transitions added 22 Lean approvals each on joined native, portable native and portable Wasm. No previously measured approval count decreased.

On compiler `3214567e` the [inventory](SEAMS.tsv) ranks outstanding shared work by Rust lines at the start of this pass. Waiting sets overlap. [Exports](EXPORTS.md) gives the contracts. [Requests to game/data](NEEDS.md) cover types that belong to the dependency. The three completed sources are present_work.rs, column_stats.rs and paged_cursor.rs. K owns the counter arena and the [K page loan](shared/loan.lsrk). This includes the cursor's lazy write, span validation and marks. The underlying PagedVec still uses Rust for generic leaf storage, allocation and the typed borrow at the ABI.

| Check | Result |
|---|---|
| Portable replay | 9,806 vectors across 66 families with 66 isolated positive controls |
| Optimized native, sanitizers and Pilot | 98 main, 39 bounded and 33 shared client entries |
| Native owner sessions | Slab, directory, holds, work and the typed witness client passed |
| Wasm in Node | 137 exports including 32 dynamic owner tests, plus 56 record round trips and 33 shared client tests |
| Generated comparisons | 7,000,000 inputs including refusals |
| Deliberate faults | 305 portable faults and 49 owner faults detected. One control and nine portable faults reused prior executions with matching input hashes. Detected 169 skipped calls and 15 result replacements. |
| Rust store and core | Release checks passed. 370 and 887 tests passed, 5 and 19 ignored, none failed. |

The joined native build compiled 559 declarations with 33 imports. Lean approved 595 of 816 sites in that entry and 535 of 721 on both portable targets. Unproved sites retain runtime checks. The published modules have separate tests and proof counts in [evidence.json](evidence.json).

The [earlier rounded-key sample](bench.json) recorded a median paired K time change of -19.08% and a Rust repeat change of +0.36%. Peak RSS was 1,998,848 bytes for Rust and 1,998,848 bytes for K. The [initial sample](bench-initial.json) gave +20.47%. These figures cover only one million rounded numeric keys. Shared-host timing varies.

At the earlier reproducibility checkpoint, `npm run check` passed in 20.47 seconds. All seven budget categories, 22 cap tests, issue format and 2,371 references in 337 LLP documents passed with no unchecked references.

On Update 6 the first repository-wide rerun alongside the integrated check ended with `Gate exceeded its 60-second budget. 4 check(s) failed in 60.12s.` The budget scan passed. The cap tests, issue scan and reference scan reported `ETIMEDOUT`. The retry after the Rust suite passed in 25.14 seconds. All 22 cap tests, issue format and 2,169 references passed with zero unchecked references.

A follow-up group run reproduced all outcomes but added eight command entries from the root to each group report. The driver now passes the same pre-group command log to the groups in both modes and keeps the complete command list in the root evidence. On 09a3277c55 a full `./check.sh` and a subsequent `./check.sh groups` produced identical SHA-256 hashes for all 11 evidence files, including the tools and game/core clients.

## Consumer publication

The six requests cover 25 distinct game/core paths. Their line counts come from the requesting lead's inventory and overlap. All six interfaces are published. Adoption and the status of those files belong to game/core. See the [contracts and required imports](EXPORTS.md) and [combined client](oracle/clients.lsrk).

| Interface requested by game/core | Vendor file | Waiting lines |
|---|---|---:|
| `PreparedMap<K,V>` | [shared/core/banks.lsrk](shared/core/banks.lsrk) | 4,197 |
| `Capture / Column` | [shared/core/versions.lsrk](shared/core/versions.lsrk) | 3,489 |
| `Staged / Kind` | [shared/core/detached.lsrk](shared/core/detached.lsrk) | 3,359 |
| `Fetch / Query / Holds` | [shared/core/fetch.lsrk](shared/core/fetch.lsrk) | 2,799 |
| `Marks / ChangedPages` | [shared/core/effective.lsrk](shared/core/effective.lsrk) | 2,222 |
| `Work / PresentWork` | [shared/core/meter.lsrk](shared/core/meter.lsrk) | 2,162 |

The [consumer graph](shared/core/evidence.json) passed all 24 tests on each of optimized native, ASan/UBSan, Pilot and freestanding Wasm. It includes a single restore, lookup, mark scan, query and work-accounting scenario using all six modules. The graph also compares bank epochs, restore charges, canonical row hashes, sparse stamps, dense runs, all 77 fault controls and the presentation snapshot against the existing store entry points. The [stock Rust oracle](oracle/clients.rs) supplied order-sensitive results for 204 edits and 1,128 planned or committed reads across 12 epochs, plus 3,840 typed decodes. The map uses projected ordered keys, immutable key bytes and versioned value handles. Registered compound payloads require their owner’s decoder. A host visitor that can unwind can use the detached read path. A live mutable foreign callback still needs a host scope guard.

The [provider mutation audit](shared/core/mutations.json) seeded 40 changes per implementation. The initial clients rejected 198 of 240. Additional boundary tests rejected 39 more on isolated reruns of surviving changes. The [three remaining cases](mutation-survivors.tsv) cover two equivalent bounds and a redundant break in a failed read batch. The last can change temporary work before rollback. No store coverage row was promoted by the consumer graph.

The store itself now uses the shared registration in page.rs. K selects byte copy or the registered clone and checks the page's numeric layout. The native boundary still invokes the concrete component and owns aligned storage. K directs the clone and destructor order, with 1,800 Rust event observations. Among the 60 store interfaces in SEAMS.tsv, 6 are adopted and 54 are published, including the last 18 callbacks. The seven external requests have published interfaces. The three completed sources contain 250 lines.

The [case map](base/oracle/tools.tsv) covers every named test in tools.rs. All 16 passed on original Rust and against the K-backed workspace, with identical test source. The [separate reruns](base/tools-evidence.json) detected 36 omissions across those cases. These overlap the binding probes. They demonstrate that every case exercises the named K operations. The original tests still invoke Rust closures and registered codecs.

The [five lifecycle, statistics and shared operation audits](shared/mutations.json) refused 140 of 140 seeded changes after adding page boundary cases. The first run of shared/groups/operations.lsrk reported `40 seeded, 38 refused, 0 timed out, 2 SURVIVED`. Lines 87 and 88 accepted a changed length check and a changed end test. [Research notes](research.md#group-handoff-on-3214567e) describe both fixes. The first nested page audit raised `AssertionError: base/page/lifecycle`. The corrected harness refused all 16. One early probe ended with `test result: ok. 1 passed` without reaching gs_page_next. The rehash case reaches it and detects omission.

### Component::LISTED for game/render-core

[shared/listed.lsrk](shared/listed.lsrk) supplies the registered witness and listed query requested for the 16 lines of game/render-core/src/looks.rs. The [import instructions](EXPORTS.md#componentlisted-for-gamerender-core) identify the single file to vendor. The Rust observer matched the list, id, class and index of Place to the test declaration. The store ABI now delegates its list lookup to this provider. An omitted call and an incorrect returned answer each failed the existing tools test. The store retains Rust TypeId and the typed marker. The render crate owns downstream adoption.

All three new K tests passed on optimized native, ASan/UBSan, Pilot and Wasm. The [seeded checks](shared/mutations.json) caught 40/40 edits to the provider. The initial component sweep caught 37/40. Two stronger replay checks raised that to 39/40 with no timeouts. The remaining repeated read preserves the observed values after an early failure. See [mutation-survivors.tsv](mutation-survivors.tsv). The [proof comparison](BLOCKERS.md#fewer-proofs-in-the-root-after-moving-list-lookup) accounts for the five approvals and two residual checks that moved into the provider.

## Results by group

The original eight group directories contain their own checks, ledgers and evidence. The test detail above covers individual cases. Only files with complete input coverage are marked replayed. See [the ownership notes](BLOCKERS.md#remaining-ownership-by-file).

| Group ledger | Files reaching rung 3 | Portable families | Portable rows | Detected call skips |
|---|---:|---:|---:|---:|
| [base](base/coverage.csv) | 7 of 7 | 25 | 4,393 | 74 |
| [index](index/coverage.csv) | 7 of 7 | 7 | 807 | 10 |
| [holds](holds/coverage.csv) | 9 of 9 | 3 | 288 | 17 |
| [store](store/coverage.csv) | 7 of 7 | 9 | 715 | 31 |
| [save](save/coverage.csv) | 9 of 10 | 6 | 1,432 | 7 |
| [marks](marks/coverage.csv) | 6 of 7 | 5 | 204 | 11 |
| [query](query/coverage.csv) | 4 of 6 | 5 | 281 | 8 |
| [paged](paged/coverage.csv) | 6 of 8 | 7 | 2,002 | 11 |

Store and save both exercise the same 316 allocator vectors. The integrated totals count that family once. The group tables count portable families separately from native owner checks. The three vendored files from snapshot 006 also match the latest base snapshot, 007, byte for byte.

## Earlier coordinated port

The eight groups in GROUPS.tsv cover each path once. The lead handled all eight groups. Base includes the page pool. The notes below preserve previous checkpoints. At the first sync all existing operations passed the combined check. Of 40 shared records, 16 are importable and 24 require local declarations. All 16 constructor and field tests passed, and eleven of those records are now imported into the two native builds. The shared declaration hash has not changed.

A full run with 192 new presence observations and 314 table decodes passed 370 store and 887 core tests. It recorded 3,847 portable rows, 35 main and 13 bounded tests, 36 executed Wasm entries and 116 rejected mutations. Two further changes added 48 layout cases and 40 queued ties with six drains. Their individual three-arm and bounded Wasm tests passed. The five layout and eight queue mutations all failed as intended. The updated library passed all 16 unmodified tests in tests/tools.rs. The bounded queue initially failed gs_tie_header with status 4. After passing the capacity header as a scalar, the identical sequence and an additional rollback test passed. The dynamic queue build for Wasm reports the same LaserArena error as the other owners. The current integrated checkpoint includes both changes.

The compiler switched during a check. The slab capacity mutant survived with `"ok":true,"passed":7,"failed":0` because the fixed byte ceiling independently refused the extra slot. A new growable-arena test isolates the logical ceiling and kills this mutation. A generated bounded truncation reported `[LSR0102] unknown K function \`invariant\``. Moving the byte-buffer end directly, as with hold terms, removes the indexed loop. All three dynamic owner checks and their 19 bounded cases passed on 378c10b8. The work session now owns the counters and mode. The first rerun exposed a harness error with `[LSR0102] unknown K function gs_replay_masks`. Two helpers with a replay prefix had been filtered out along with unrelated entries, so I withdraw the original 13 isolated page mutation results from the 116 above. The complete replay always included those helpers. All 13 mutations failed independently in the complete page suite on 378c10b8. The combined rerun now also checks a positive control for each isolated replay family.

## Reproduction and initial results

Source the lane's lane-env.sh and run `./check.sh` from laser/examples/exact3/game/store. The pinned Rust tree is `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. The initial compiler was `dc92ac9bdf9c69cb80b57c2959c232341494323a`. All Cargo runs used the lockfile and offline mode.

* The oracle regenerated 3,341 portable vector rows, four capture traces with 360 operations and 288 nested hold pairs. The committed answers matched. The main three-arm suite passed 21 portable, seven page and five hold tests under optimized native, ASan/UBSan and Pilot. The separate bounded-storage replay passed seven page and six hold tests. These share cases with the native owners. All 103 seeded mutations compiled and failed replay.
* Lean approved 296 sites with 90 residual in each portable target, 19 with six residual in the native slab owner, and 27 with ten residual in the native hold owner. A separate joined transition check approved 331/437. These approvals overlap. Residual checks remain in the code.
* Node ran 34 Wasm exports successfully. The two arena-backed builds failed. Both bounded-storage variants executed with caller buffers.
* The stock and adapted development runs each passed 370 exact-game-store tests with five ignored and 887 exact-game-core tests with 19 ignored. No failures. The driver checks the Rust test trees against the reference. Generic host bodies remain linked. No end-to-end release, Miri or Wasm game workspace claim.
* `npm run check` passed the repository budgets, 22/22 cap tests, issue format and reference checks.

## Costs and failures

The first paged integration at c500252e2 stopped with `AssertionError` on `assert len({name for name, _ in cases}) == len(cases)`. Two different edits shared a filename. The rerun uses separate names for the identity length and byte length cases. See [the paged notes](research.md#paged-storage).

The initial `./check.sh bench` result at `c4feb280` records 11 optimized pairs after two warmups for a million rounded keys. The median paired K time was 20.47% higher and the Rust repeat changed by −0.53%. Each process peaked at 1,998,848 bytes RSS. This measures the scalar boundary and common process image, with no whole-store speed or memory conclusion.

Both dynamic Wasm attempts report `wasm32 clang failed (exit status: 1)` and `error: unknown type name 'LaserArena'`. The first dependent run failed with `header mutation 26 allocated 132 times, past the fixed bound of 128` and `test result: FAILED. 20 passed; 1 failed`. Lazy creation of K sessions and storing addresses only for cached blocks brought the unchanged check to `most allocations made by one header mutation: 125`.

The first adapter for fallback refusals removed the table that the judge reads from src/refusal.rs. It reported ``272  FAILS: uncoded: names `Transform` alone`` and `test result: FAILED. 0 passed; 2 failed; 1 ignored`. The adapter now preserves the six unmodified templates as source data. K still renders the messages. The Rust formatter is absent.

Earlier failed probes and their resolutions are in BLOCKERS.md and research.md. The native archiver reported `illegal option -- D`, the first replay reported `wasm32 Lean certify gate failed (0/7 sites Lean-certified)`, and a checked product failed to link with `undefined symbol: __multi3`. The first page budget check reported `FAIL test_gs_reserve: pilot=Ok(1) arm1=test_gs_reserve 0 0 arm2=test_gs_reserve 0 0`. A slice invariant gave `K_ALLOC_UNKNOWN gs_holds_release → gs_truncate → unknown provider`. Two early mutations survived with `"ok":true,"passed":1,"failed":0`. Extra high-half products and a private scan-start assertion now catch both. No tests or thresholds were relaxed.

## Blockers and next ownership boundaries

* K cannot retain or return the typed references required by guards, page readers, dense callbacks or sparse entries. Update 6 accepts named K operations with fixed scalar or scalar-slice inputs. A stored foreign closure or generic Rust trait implementation cannot cross that boundary. The host owns registered native values, Clone, Drop, arbitrary comparisons, callbacks, lifetimes, panic unwinding and poison cleanup. A panicking destructor can leave a quarantined allocation unreclaimed.
* The adjacent game/data port is partial. The store now uses five unchanged modules from the merged game/data tree and three supporting files from base snapshot 006. General Data codecs, typed maps and arbitrary shape rendering remain in Rust.
* The generated native owner binding limits a single debug key loan to i32::MAX bytes. The queue also uses u32 text offsets. Static source locations, panic delivery and refusal hooks remain host responsibilities.
* Dynamic owners now work inside a Wasm invocation. A typed Rust page still needs stable addresses across calls. A host loan cannot be stored in a K record.
* Update 6 supports nested records and restricted preconditions. GsProgress remains private because its status is a sum. The driver checks for duplicate declarations. Update 2 fixes native arena byte budgets. K enforces logical capacity separately.

Use PLAN.md for writer boundaries, README.md for the public interface, the eight group ledgers for individual ownership and evidence.json for commands, counts and the dynamic Wasm diagnostics. BLOCKERS.md maps the open files to the missing capabilities. The scripts and reproduction files stay under the lane. No review rung was assigned.

## Fourth merge and isolated rebuild

The 02:00 Pacific merge was already up to date. The joined native library built 398 declarations. The 4,376 portable inputs passed 28 replay entries. The first adapted Rust run failed seven core doctests with `error[E0463]: can't find crate for exact_game_drift` and `test result: FAILED. 67 passed; 7 failed`. A concurrent scratch run had used the same Cargo target directory. That is a possible cause. The driver now isolates the adapted workspace's build products in scratch/store-integrated-target. My first separate retry omitted the generated binding path and stopped with `environment variable STORE_BINDINGS not defined at compile time`. The integrated phase now sets it explicitly. A full retry on the same K libraries in the isolated target passed all 74 core doctests and nine store doctests, with 370 store and 887 core passes in total. The command, first failure and resolved status are recorded in evidence.json.

## Fifth and sixth merges

The fifth check added 528 wire header and backing window cases, 90 row address cases, 90 width cases and 60 equality cases. It picked up three extra hold tests during the run. The production operations were unchanged during the run. A separate fresh check began on the sixth merge with the extended portable and paged replays. The [base mutation audit](base/mutations.json) refused 534 of 545 sampled changes with eleven equivalent changes and zero timeouts. These counts include compile failures. They are separate from the manual changes and probes on shared operations. All file statuses and the frozen interface stayed unchanged.

## Additional probes of inherited operations

The separate audit of twelve original group files sampled 421 changes. Including follow-ups, 403 were refused, twelve preserve behavior for valid callers and six timed out after 90 seconds. The timeouts involve two dense scans, three column hash loops and one hold scan. [Integration notes](LEAD-NOTES.md) list the exact edits and requested changes. Unmodified controls passed. Only selected changes were rerun for marks, the page directory, the hold scan and the column codec. This tally excludes the lead's base audit and the manual mutations.

## Table retain follow-up

A new K operation acquires all page references for a snapshot together and rolls back on refusal. Its isolated check passed ten native tests, eleven bounded tests, eleven Wasm exports, twelve manual changes and 69 sampled changes. The new owner binding passed its native session check. Nine unmodified store test binaries passed 101 cases with one ignored. The seventh check includes this change.

## Clean checkout

The same-host clean run of d59b79bac via EXACT3_BASE, with fresh targets and no lane identity, reproduced the fifth evidence.json byte for byte. It finished at 03:05 Pacific. The seventh sync at 03:00 brought no group checks, ledgers or requests. The updated snapshot owner compiled in the 408-declaration combined library. Store and core passed a separate release compile check and both release-enabled hash tests passed.

## Directory owner

GsSlots now stores the page ids. Four native and five bounded entries passed all arms on 130 observations from the Rust table and additional refusal cases. The bounded module ran five exports in Node. The dynamic module failed with `unknown type name 'LaserArena'`. The new bindings and the three existing native sessions passed direct tests. The joined library now has 415 declarations. All 11 manual directory changes and 62 sampled changes were refused after strengthening the rollback and capacity tests. The first rollback mutation had passed all four entries. The adapted release check first failed on paged.rs lines 49 and 264 with E0599 and E0608. It passed after both calls were forwarded. See research.md for the failure details. The base audit now covers 18 files, with 596 of 607 sampled changes refused and eleven equivalent changes. An isolated full integration on the new directory, linked with the existing slab, holds, ties and portable libraries, passed 370 store and 887 core tests with five and 19 ignored. This run finished at 03:15 Pacific. The table remains partial because Rust maps ids to allocated addresses and owns payload callbacks.

## Eighth merge and new checks

Compiler 2f0700f0 supports shared record calls and explicit Wasm targets. All 16 eligible records passed a cross-module round trip under the three test arms and Node. The new three-module replay passed 32 entries under all four. The static library still exposes the 11 referenced records through the sibling provider. Contracts and nested types still force joins. No writer requests had landed at 03:20 Pacific.

Two separate seeded comparisons matched the original Rust for one million entity decodes and one million table decodes. In separate debug replays, all 94 deliberately skipped binding calls failed their tests. Two original selections caught and suppressed the panic. The committed case map uses tests that fail on those two skips. Neither comparison contributes additional file coverage. The combined check now includes both sets of probes.

The generated comparison also matched one million normal row hashes and one million calls each to the message and receipt encoders. Of these, 216,922 messages and 422,222 receipts accepted all supplied text. The other loans failed the UTF-8 test in both Rust and K. The counts cover five million calls in total including the two decoders. The ninth combined run reproduced these standalone results.

## Ninth merge and renewed audit

The 03:40 Pacific sync was already up to date. No additional writer checks or requests arrived. The repeated [base audit](base/mutations.json) on 2f0700f0 matched each of the 18 prior files by hash, sample count and refusal count. There were 596 refusals including compile failures, eleven known equivalent changes and no timeouts.

## Entity schema trial

The new K descriptor covers the Entity name, two field names, tags, kinds and default and retired metadata. The Rust adapter still interns names for static references. List lookup now crosses the ABI in batches without a second allocation for large registration lists. A separate run with this change passed 33 portable entries on all three arms and Node, the seven additional targeted mutations, 39 of 40 sampled changes with one equivalent, and the release compile and full development tests of both packages. The boundary executable compared the complete record, multi-batch lookups and missing and overflowing registration panics with stock Rust. All 95 deliberate call skips were detected. This change leaves the partial component.rs status unchanged.

## Diagnostic text trial

GsWork now checks key bytes before appending them. An additional million generated inputs matched the UTF-8 status in Rust and the accepted keys round-tripped through the native session. The owner binding refuses individual loans longer than i32::MAX and the text arena uses u32 offsets. This limits the work.rs claim on 64-bit hosts. See the short reproducer in BLOCKERS.md. Dynamic Wasm still failed with `unknown type name 'LaserArena'`.
