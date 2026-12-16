# Admission results

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Rust 1.100.1 and Laser 3214567e. The compiler and host in the evidence are captured from the tools. This is the admission group of the Apple tool port.

## Where the work moved

The nine handwritten files contain 1,110 lines of production K. A further 180 lines in providers.lsrk are intact projections verified against the copies under vendor. The parent graph supplies the other declarations. No Rust is read to generate the standalone archive. The validated plan format and service operations are described in the README.

* rows.lsrk implements the ordered diagnostic store, length-prefixed text, per-key node chains and insertion of unique sorted sites. A row owns a chain even when its key or message matches another provider's row. Grouping is only applied where the Rust implementation grouped by key.
* plan.lsrk, menu.lsrk and header.lsrk walk the plan, compare scoped targets and decoded expressions, classify actions and compute the menu set. The schema header check gets a preorder projection and three temporary arrays. controls.lsrk checks role presentation, control catalogue membership, clock precision and popovers.
* job.lsrk orders requests, aggregates link choices and controls publication. diagnostics.lsrk, guidance.lsrk and product.lsrk build ordered advice, errors and product refusals. A lookup with two keys uses the first match in table order.
* The local equivalents of Rust collections here are a sorted u32 arena, a byte membership table and an indexed list of node chains. A local decimal writer emits style site numbers. Shared text search and UTF-8 validation come from base 007. Extra schema, scene, native-word and clock functions are projected from the corresponding provider snapshots. Selection supplies the core-plan presentation predicate, the instruction reader and other common declarations. See oracle/project.py. No platform math is used.

The K job issues a request only when it reaches that stage. Some read-only predicates in one stage are batched even if Rust might short circuit. Completed replies are retained in the log. A retry reconstructs the arenas and consumes the prefix, so it can repeat CPU work without repeating provider I/O. The native bridge pays for copying plan tables, decoding return values and allocating workspaces. The input and provider sides of this protocol are trusted typed loans. It is unsuitable as a decoder for arbitrary binary input. In particular the 32-bit model has no representation for an unbounded plan.

## Correctness and limits

All 14 original admission unit cases run in the Rust reference and in the linked tool. The harness also includes the unit source in a recorder module. Calls go through wrappers to the original functions and the test assertions stay intact. One test only queries the form control row, so the recorder compiles that exact literal separately for admission. The scene supplement uses 33 plans, including the original source authoring helpers and routed and retained variants. This yields 45 rows including menu calls. It does not exercise mounting, geometry or scene changes on a device.

The reference produced 119 admit, 41 check, 39 menu, 15 product, 12 site and 15 guidance cases. The 241 comparisons include seeded clock boundaries. Nine more checks exercise private state, capacity, malformed text, request identity, scope, grouping and suspension. The presentation result from the Rust provider is compared separately on each of 199 non-product plans. The replay passes 250 checks on each of native O3, native ASan/UBSan, Pilot and Wasm. Lean reports 764 approved and 560 residual sites on the standalone archive, 1,562 and 561 on the Wasm test module and 7,360 and 4,821 on the 222-file join. Residual sites remain checked at runtime.

The test copies still use other crates and unported Apple tool providers. The linked build delegates the corresponding dependencies to the selection and haptics overlays where available. It replaces the entire admission implementation, leaving the public result struct and original unit test include. The per-entry bypass harness is compiled separately after the host suites. The reference module exists only for that experiment. No claim here covers all of exact-apple-tool or the ignored cases.

## Findings during development

* A synthetic boundary case first failed in the Rust compiler with `lower-control-unnamed` and “this slider has no name”. The first harvest reported 15 passed and 1 failed. The synthetic fixture now labels the slider. All original assertions are unchanged. The final harvest reports 18 passed.
* A preliminary linked checkout without Git metadata had 422 passed, two failures, 43 ignored and one filtered. The second failure was `build::prebuilt::tests::recording_rows_do_not_change_the_image_source_stamp` with `fatal: not a git repository (or any of the parent directories): .git`. The normal check creates an initialized disposable checkout for both builds.
* The initial mutation sample refused 35 of 45. Private guards now cover equal-length keys, disjoint arms, missing targets, short and invalid buffers and preserving suspension. The expanded sample refused 41. Three survivors in control refusal and failing role storage prompted a test with an open role, missing control type and a failed text arena. The other change is recorded in mutation-survivors.tsv.
* The linked provider originally reduced the presentation binding predicate in Rust. The current check runs this scan in K over the actual binding columns and independently tests the aggregate. Reharvesting preserved the 212 admission, product and menu answers.
* See BLOCKERS.md for compiler friction, the Swift ratchet and host constraints. The driver records the stock failure output and refuses a divergence in host counts, names or exit status.

* The manifest loan initially carried the count for a preselected key. The adapter now enumerates the whole root without looking for a particular key. K selects worlds and distinguishes objects with entries from missing keys, empty objects, arrays and scalars. Two additional synthetic manifests cover the empty and array cases. All previous 212 answers were unchanged.
* An earlier linked run of exact-macos returned 127 passed, 1 failed and 77 ignored. In appkit_navigation_scroll_keeps_native_range_and_indicator_clearance the Swift process reported `main/main.swift:2895: Precondition failed: only the resting offset is due`. That case assembles Swift sources and checks a callback after a 0.2 second run loop. It never calls the admission entry points.

## Workload

The guidance benchmark uses the original Rust function at rustc -O and the release K archive, including ABI conversion to the same two optional owned strings. It first compares 1,000,000 seeded ASCII prefixes and complete or truncated keys with embedded NUL and Unicode candidates. It then alternates the arm order for nine pairs, each containing 2,000 passes over the same 15 inputs. The counting allocator measures calls and requested bytes in the Rust process, including allocation of both returned strings. It cannot measure peak RSS, stack or allocations outside that allocator. K uses a fixed 256-byte result buffer in this benchmark. The measurements apply only to the lookup workload.

Median elapsed time across nine pairs of 30,000 lookups was 1.263 ms in Rust and 4.668 ms through K. The median within-pair K to Rust ratio was 3.70. Each arm requested 2,956,000 bytes in 48,000 allocations per sample. The host was shared and timings varied. See baseline.json for the pairs and evidence.json for the separate measurement in the verification run.

## Mutation and host evidence

The final bounded sample used kmutate on all nine authored implementation files. Each unchanged copy first had to compile and pass all 250 Wasm checks. The runner then recompiled each changed copy and compared outputs. Of 45 seeded faults, 44 were refused. diagnostics.lsrk line 26 changes unique from false to true. The caller has just allocated a new row with no nodes. Checking the tail for equality can only run when there is an existing node, so it cannot affect that call. This is a sample of five faults per file. It does not establish that every possible mutation is caught. The snapshots and intact provider projections are checked as dependencies, outside the authored sample.

The full check returns a failure if the baseline fails or if the linked pass diverges. For the recorded run the checks were executed in phases on the same lane, using separate disposable trees for stock and linked tests. A fresh harvest matched all committed vectors. Neither the oracle tree nor the original tests were changed. The root command reproduces the phases serially. The 14 focused tests also occur in the library totals. Of 28 active tests in the scene binary, three are in this group and 25 come from the pool module. The 19 ignored cases require a live session. Other Apple tool integration targets are outside this group check.

The initial repository check reported `LLP references and metadata: spawnSync python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.` A second invocation also timed out in the cap tests, issue check and reference check with 60.50 seconds elapsed. The separate reference run passed 337 documents and 2,371 references across 66,386 files with zero errors or unchecked references.

The final standalone budget scan passed seven categories, all 22 cap tests passed and issue format passed. These separate checks do not satisfy the repository command's 60-second gate.

## Dependent isolation

With the same initialized scratch checkout and the single test filter, stock passed and linked failed with the AppKit precondition above. The Rust test itself assembles Scroll.swift, SectionHeaders.swift, Reveal.swift and ScrollInsets.swift, substitutes the recording scroll view superclass and invokes the Swift interpreter. All four files matched the pin byte for byte in both trees. Running the same assembled source with xcrun swift outside either Rust binary also produced “main/main.swift:2895: Precondition failed: only the resting offset is due”. This reproduces the failure independently of admission. The cause of the differing observations is unresolved. The full driver records the isolated pair and the independent input hash as supplementary checks.

## Final integration comparison

The linked library passed 423, failed the same Swift ceiling test as stock, ignored 43 and filtered the one PID 1 test. Both focused binaries passed 14 and 28 respectively. The final exact-macos run passed 127 and ignored 77. Its one failure was the same AppKit scroll assertion. The comparison ended with `AssertionError: ('stock_mac', 'passed', 128, 127)`. All eight runtime probes passed before the comparison. The normal trace saw all seven entry points. Each independent bypass preserved the answer and missed exactly the corresponding generated binding. These probes cover one witness per entry and do not turn a failed integration run into a pass.

A third unchanged npm run check completed the budget scan, 22 cap tests and the issue check before reporting `LLP references and metadata: spawnSync python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.` Total time was 60.02 seconds.
