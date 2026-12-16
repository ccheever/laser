# Balance audit response

The stock and adapter tests run in separate offline workspaces. See
[evidence.json](evidence.json) for the observed toolchain and results.

| Finding | Change and retained check |
|---|---|
| B1, eight surviving mutations | The native comparator now tests one-short constructor words and costs, one-short step costs and output, a step after invalid input, exact prefix and table bounds with retry, and an asymmetric table with a unique optimum. Mutations 19–26 in oracle/mutate.py exercise each audited edit. All eight built and failed at runtime. |
| B2, synchronous helpers | The mapping in README now names the callback driver. Rust invokes the supplied callback and polls until publication. K owns the search and result. The additional integration test synchronous calls balance_poll and balance_select directly with both width representations. The original crate and layout tests use balance_step. |
| B3, wide opportunity counts | The old adapter panicked on conversion. The wide.rs cases use 2^32 and 2^32 + 1 opportunities with limit zero. balance_wide validates and publishes the u64 endpoints without measuring. The comparator also checks both against stock select. For active searches K refuses out-of-range storage before allocation. The try_new test covers both count and parent limits. Rust can represent larger active tables given enough memory. |
| B4, stale publication | Before repair the native probe got constructor status 4 followed by Ready and [7, 7]. An incomplete constructor now returns 5. Stepping it preserves 5 and both output sentinels. Short score storage has the same check. A valid step needing more space still returns 4 and can resume. |
| B5, ignored layout tests | Reran both implementations with the dependent command below. bounded_runs_and_cancelled_restart passed twice. insertion_reuse_without_origin_and_incremental_equals_fresh failed twice at line 146 with “uncached seed 1”. The 100,190-character assertion bodies matched exactly. Neither test contributes to the default pass count. The dependent is outside this port. |
| B6, fixed counts | The recorder increments a counter at each actual construction and writes counts.txt. Evidence checks the complete sequence of rejected mutation IDs against the run's plan. It takes integration commands from the run log. |

```bash
cargo test --offline --locked --release -p exact-layout-block --test end_to_end_reuse_and_receipts -- --ignored
```

The default check passed 30 mutation trials, 46 recorded searches and
254,808 native polls. The three original tests, three active dependent
tests and three supplemental tests passed over the adapter. The separate
K-only build uses committed vectors without a Rust checkout. Coverage
uses newline counts from wc -l.

## Round 2

**N3.** The earlier repeated pair also had a wrong final endpoint.
The new K and native probes use two equal endpoints at 2^32 for
2^32 + 1 opportunities. The order check alone rejects them. The K
test also checks decreasing endpoints, valid increasing ones and a
sentinel that must survive refusal.

**B1 and B2.** The integrated callback driver uses balance_step.
balance_poll and balance_select are explicitly rung 2 in the coverage
notes and README. K replay now covers the eight B1 faults itself.
The check builds and executes each of mutations 19–26 and 30 a second
time in the Wasm replay, independently of the native comparator. The
evidence lists the IDs that failed there.

**N4.** K_PIN supplies the declared compiler revision. The fit, selection,
wide skip and schedule counters advance when their comparisons run.
The totals are 50, 74, 2 and 555 respectively.

**Additional mutations.** I ran kmutate on each implementation file with
its default sample and the following command from the crate directory.
This command used the pre-publication filenames. The [current recipe](README.md#repeating-the-mutation-checks)
uses shared/balance.lsrk.

```bash
kmutate "$PWD/search.lsrk" --root "$PWD" --run 'bash oracle/probe.sh'
```

Of 8 layout and 40 search edits, 7 initially survived. The added tests
cover the largest finite f64, empty and skipped jobs, the first missing
parent slot, successful prefix measurements and the exact u32 boundary
of the wide interface. All seven failed when reapplied to K replay.
No equivalent mutations remain in balance.

## Round 3 on aa4e82d684

**R1, using the public result.** A call trace alone let a poll invoke
balance_step and return the stock implementation's answer. The revised
reach.py tests the adapter sources used by the integrated suites. In a
test copy of the bindings it changes the first published endpoint from
2 to 1 after a successful balance_step. The public result must become
[1, 4] instead of the stock [2, 4]. Separate probes change the successful
constructor to a skipped job and change the wide result by one.

The harness enumerates the public paths, including both poll signatures.
It builds six control binaries. Each still calls K and substitutes the
matching stock observation for just one path. All six must fail for
that path. A separate whole skip must fail the trace. evidence.py checks
the 12 measured calls per selection and callback search, the wide skip,
the changed response for each public path and the exact list of refused
controls. I also tested a scratch adapter that called K and returned the
Rust selection. Its normal results matched and its changed result failed.

The audit confirmed the coverage row. The callback path stays at rung 3.
balance_poll and balance_select remain at rung 2. Supplemental tests of
those helpers are listed separately from the unmodified suites.

The extra constructor tests reject M1, M2, M3, M6 and M8 in the K replay.
M3 can be checked without allocating giant rows. With one endpoint,
2^31 − 1 columns need more supplied costs, while 2^31 columns exceed
the ABI. The constructor distinguishes those statuses before any write.
The other new cases cover equal first endpoints, a short last endpoint,
an infeasible final row, and every opportunity being an endpoint.
The fit tests exercise both zero signs, signed subnormals, infinities
and NaN. The 35 retained edits failed at runtime, 34 in K replay and
one in the native comparison. All 48 kmutate edits were refused,
including 28 by the vectors-only stage. There were no survivors.
