# Contract lowering parameters

All five assigned Rust files have partial replacements. No complete file
or standalone test file is claimed. The group covers 3,721 physical
source lines by the assignment's count. The counts below include all
lines in each affected file, including inline tests. They do not measure
the number of lines already replaced.

## Highest rung with passing tests

| Rung | Files | Physical lines | Operations reached by the passing dependent |
|---|---:|---:|---|
| 3 | 5 | 3,721 | Parameter identities and tokens, source and class ownership, variable cache and carried selection, motion row classification and base scale values |
| 0, 1, 2 and 4 | 0 | 0 | None |

Motion and scale rose from rung 2 to rung 3. The other three rows
were already at rung 3. These are the highest passing operations
per file. No file is complete.

The clean Update 7 check exited 1. The three suites used for coverage passed. The
extra contract CLI returned 101. Both it and a matched stock Rust
control aborted on stack overflow. Their reported statuses agree.
No test or instruction budget was changed.

## Shared lower services

I updated four rows in descending source size, each in its own commit.
All four use the published modules. None can be raised to complete.
The remaining Rust work includes payload access, callbacks and
publication. The requests for the lead are in NOTES.md.

| File | New work performed by K | Commit |
|---|---|---|
| params.rs | Choose the synthetic dial namespace, probe table handles and replacement ordinals | 1e96d8c08e |
| var_tokens.rs | Maintain the noted design cache, index original spans and select carried rows and fallback spans | a76c9570c6 |
| params/rewrite.rs | Resolve original class spans, raw attributes and sole owners, propagate context and validate scoped edits | b9f91c5ec6 |
| motion.rs | Request and complete a design fold, decide reuse and order sites from nested occurrences | b78ff7e76b |

The exact sources and limitations of the synchronous projections are
in research.md. The parent adapter can now call the group installer.

## Evidence

* The clean clone at 0c3d2aa819 used compiler 3214567e, Exact3
  fa6a2bcc and rustc 1.100.1 with LANE and LANE_ROOT unset. The
  separate library and replay modes passed with the Rust tree
  variables also unset. The initial check was stopped at exit 143
  after a compiler switch. No result from it is counted here.
  At ae66e24efe I reran the final integration step from that clean
  clone to add exact-engine-origin. This reused the verified native
  library and existing lower, evaluator and CLI logs. I checked the
  source, compiler, replay, import and vector hashes again.
* Lean certified 1,545 of 2,586 production sites and retained 1,041
  checks. The Wasm suite certified 3,072 of 4,240 and retained 1,168.
  The lead's import of the frozen records into the group module
  verified and built with the same production counts.
* All 13 direct sibling tests passed on three engines. All 780 fixed
  records in 29 families matched. All 159 combined tests passed on
  optimized native, ASan/UBSan, Pilot and Wasm. All 58 targeted
  changes produced test failures with complete reports.
* All 57 generated groups matched over a million iterations each,
  plus 858,537 invalid UTF-8 probes and 1,112,064 whitespace cases.
  The negative controls rejected 58 early successes, 61 call removals
  and nine altered answers. Only the generated driver exercises every
  entry. Runtime receipts below are from unmodified Rust tests.
* The additional private Rust comparisons matched 10,000 expression
  edits, 3,970 ordered sites in 10,000 motion expressions, 2,500
  expanded views and 5,000 override designs before layout. Resolver,
  scale and depth probes matched 840,000, 100,000 and ten cases.
* The contract-lower suite passed 205 tests with 3 ignored. It
  traced 37 K entries. All 25 exact-core-eval tests passed with 8
  entries traced. These include the new styles, cache and carried
  calls. Each receipt follows a successful generated ABI call.
* The unfiltered exact-engine-origin suite passed 177 with 2 ignored
  and traced 15 entries. Both lower and origin reached cl_motion_is_row
  and cl_scale_values. Origin also called cl_motion_design. The
  motion site order was exercised separately in the differential
  comparison and in the failing CLI. The main check now requires
  motion row and scale receipts from both passing suites.
* Token-name medians over nine batches of 20,000 were 3.503 ms for
  Rust and 2.958 ms for K. Every checksum was 58,760,000. Peak
  combined RSS was 72,480 KiB. One-shot display at 100,000 names
  took 27.06 ms for Rust and 99.42 ms for K. All 236,770 bytes matched.
  See baseline.txt for load-sensitive timings.
* The first repository run hit `spawnSync python3 ETIMEDOUT` during LLP
  validation. An unchanged retry passed seven budget categories,
  22 regression tests, issue format and all 2,288 references.

### Mutation sweep

Only the six edited K files were sampled again, with 40 changes each
on Update 6. There were 228 refusals, zero timeouts and 12 survivors.
The tool returned nonzero. The unchanged 18 modules retain their
Update 4 results of 693 refusals, 16 timeouts and 11 survivors.
See oracle/kmutate.tsv and mutation-survivors.tsv. The arguments
assume successful allocation on bounded inputs. No allocation fault
was injected. The historical timeouts are inconclusive.

### Crate join

At be6944e574 the unmodified lead assembler reported
`ValueError: unreviewed vendor difference` for
controls/vendor/color/common.lsrk and vendor/color/common.lsrk.
Both are outside the group. The previous 237-file build in NOTES.md
is historical. The standalone and sibling results above cover params.

Resolution includes empty tokens. At an unmatched param. marker,
an empty display key can make the Rust scanner loop. K skips such
a match. The display comparison excludes this nonterminating case.

## Additional CLI failure

Both runs reported 1,793 passes, 83 failures and 1 ignored case.
The stack overflow left some results unreported. Both reported the
same six failing targets. The adapter reached 55 K entries. See
oracle/cli-current.json for the paired failures. The adapter measured
34,551,635 Notes instructions and the matched control measured
33,903,785. Both exceeded the 33,762,858 ceiling. The control tree
matched the pinned Rust sources and emitted no K receipt. The log
comparison checked every completed target against its Cargo summary.
The abort prevents a complete comparison of the remaining cases.

```
fatal runtime error: stack overflow, aborting
error: 6 targets failed:
    `-p contract --test compile_cost`
    `-p contract --test it`
    `-p contract --test llp1248_wave1`
    `-p contract --test pages`
    `-p contract --test ported`
    `-p contract --test vnext`
integration exit 101, 0 failed mutation checks
```

## Additional collection and focused tests

The focused CLI subset passed 126 and failed three. The failures were
the missing variable-token diagnostic in forma_var.rs at line 149
and the motion preference and reduced-motion cases in motion_feel.rs
at lines 153 and 121. All 129 statuses match the full stock control.
The partition writer passed 216 top-level tests with 20 ignored and
15 entries traced. Its raw count includes two repeated subprocess
passes. The first origin run passed 175, failed two device graph
tests and ignored two. Cargo reported the following failure.

```
error: failed to download `miow v0.6.1`
attempting to make an HTTP request, but --offline was specified
```

I copied 29 missing, checksum-verified Cargo.lock packages from the
existing local cache into scratch. The complete offline origin rerun
passed, including both tests. See oracle/collections.json for the
first runs and evidence.json for the passing origin result.

The earlier supplemental focus and explore-engine results remain in
research.md and oracle/supplement.json. They are historical and do
not support the current coverage claims.

## Historical supplemental exact-session failure

A separate exact-session run through the adapter returned 101.
It observed 24 generated K entry points. It reported 427 unique passes,
16 failures and 76 ignores by target and name. The tally kept
in oracle/session.json counts a nested pass and failure twice. The
library portion matched the separate pinned Rust library control on
all 290 outcomes, including 8 failures. Five of those failures report
a missing playwright-core module. The full pinned Rust control also
returned 101 and matched all 519 distinct outcomes and six failed
targets. See oracle/session-lib-comparison.json and
oracle/session-comparison.json. Neither control emitted K receipts.

```
error: 6 targets failed:
    `-p exact-session --lib`
    `-p exact-session --test fixtures`
    `-p exact-session --test hosts_cli`
    `-p exact-session --test notes_cli`
    `-p exact-session --test origin_module`
    `-p exact-session --test record_cli`
```

## Remaining dependencies

BLOCKERS.md gives the inclusive ranges used to estimate the affected
share of each file. Its five K reproducers passed together on all three
engines. Each describes the limit of the data available at that point
in the pipeline. None is a compiler failure.

| Rust file | Capability needed to finish | Share affected |
|---|---|---:|
| params.rs | Checked Forma alias and override folds | 39.2% |
| params/rewrite.rs | Mutable component view with checked expansion ownership | 68.2% |
| motion.rs | Merged and checked timing tokens applied to the view | 51.8% |
| scale.rs | Per-column kernel expression evaluation and shadow codec | 41.1% |
| var_tokens.rs | Original and expanded file walks, token payloads and row publication | 51.3% |

The lead removed its duplicate rows. Across Exact3 each of the five
assigned files now appears once. The shared foundation matches
snapshot 007 and all six numeric copies match the shared sources.
