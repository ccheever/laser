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

```bash
kmutate "$PWD/search.lsrk" --root "$PWD" --run 'bash oracle/probe.sh'
```

Of 8 layout and 40 search edits, 7 initially survived. The added tests
cover the largest finite f64, empty and skipped jobs, the first missing
parent slot, successful prefix measurements and the exact u32 boundary
of the wide interface. All seven failed when reapplied to K replay.
No equivalent mutations remain in balance.
