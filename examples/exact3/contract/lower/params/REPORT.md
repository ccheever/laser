# Contract lowering parameters

All five assigned source files remain partial at rung 3. No row
advanced to complete. These are the highest passing operations per
file. The 3,721 physical lines include inline tests and Rust that the
adapter still needs.

| Rung | Files | Physical lines | Examples reached in a passing dependent |
|---|---:|---:|---|
| 3 | 5 | 3,721 | Parameter order and identity, style ownership and publication, checked literal scan, motion row membership, scale values |
| 0, 1, 2 and 4 | 0 | 0 | None |

The full check exited 1 on the additional contract CLI. The adapter
and the same-pin Rust control both returned 101 there. Both reported
the same six failing targets, including a stack overflow and a cost
overrun. The instruction counts differ. See Additional CLI failure.

## Shared File, Expr, Attr and Checked services

The following commits use the published records and services in
descending order of file size. See NOTES.md for the remaining
requests to the lead and research.md for projection boundaries.

| File | New work in K | Commit |
|---|---|---|
| params.rs | Read component headers, preserve empty identities, return parameter and design order | a82eb667f1 |
| var_tokens.rs | Match authored and expanded loans, index literal and template uses, stage carried edits and republish | b84f72880a |
| params/rewrite.rs | Distinguish data, symbol and URL subtrees and commit style changes as a batch | 5a90b02452 |
| motion.rs | Select repeated attribute names by parent and ordinal and commit all proposed row changes together | 170bdc323c |

Rust still projects syntax, supplies metadata, callbacks, candidate
values and token payloads, and writes returned edits into caller
objects. The File loans are synchronous projections of the fields
used by each operation. A checked type handle cannot supply a
missing inference result. The direct controls show the tested consumers depend
on K. The remaining host work prevents whole-file completion.

## Evidence

* The clean clone at fae5278236 used compiler 3214567e, Exact3
  fa6a2bcc and rustc 1.100.1 with LANE and LANE_ROOT unset. The
  library and replay modes passed separately with the Rust tree
  variables also unset.
* Lean certified 2,063 of 3,593 production sites and retained 1,530
  checks. The lead's frozen-record import verified and built with
  the same counts. The Wasm suite certified 4,012 of 5,865 sites and
  retained 1,853 checks.
* All 21 sibling tests passed on three engines. All 780 fixed
  records in 29 families matched. All 167 combined tests passed on
  optimized native, ASan/UBSan and Pilot. The Wasm runner also passed
  all 167 tests. Every one of the 63 targeted mutations produced a
  failed test in a complete three-engine report.
* All 57 generated groups matched over a million iterations each,
  plus 858,537 invalid UTF-8 probes and 1,112,064 whitespace cases.
  The negative controls rejected 63 bypasses, 66 removed calls and
  14 altered answers. The new document controls use fixed witnesses.
* The private comparisons matched 10,000 expression edits, 3,970
  ordered sites in 10,000 motion expressions, 2,500 expanded views
  and 5,000 override designs before layout. Resolver, scale and
  depth probes matched 840,000, 100,000 and ten cases.
* The contract-lower suite passed 205 tests with 3 ignored and
  traced 40 K entries. All 25 exact-core-eval tests passed and
  traced 11. Both reached cl_params_file, cl_var_tokens_scan and
  cl_params_publish. Neither reached cl_params_parts or cl_motion_rows.
  The failing CLI exercised all five. Only passing overlaps count.
* The complete exact-engine-origin suite passed 177 tests with
  2 ignored and traced 18 K entries. It reached the same three new
  operations as the evaluator. It also shared cl_motion_is_row and
  cl_scale_values with the lowerer and called cl_motion_design.
* Token-name medians over nine batches of 20,000 were 8.369 ms for
  Rust and 3.613 ms for K. Every checksum was 58,760,000. Peak
  combined RSS was 70,592 KiB. Display at 100,000 names took
  38.48 ms for Rust and 147.37 ms for K. All 236,770 bytes matched.
  See baseline.txt for the load-sensitive timings.
* Two repository checks hit the 60-second limit in reference
  validation. The unchanged retry passed in 51.43 seconds with
  seven budget categories, 22 regression tests, issue format and
  2,305 references checked. The first clean group check stopped when
  Node read a detached Wasm buffer. BLOCKERS.md describes the fix.

### Mutation sweep

Only file, scan, publish, parts and motion_rows were sampled with
40 changes each. The tests rejected 187 changes. Thirteen survived
and none timed out. The tool exited nonzero. The 24 unchanged production
files retain their earlier 921 refusals, 16 timeouts and 23 survivors. The timeouts
are inconclusive. See oracle/kmutate.tsv and mutation-survivors.tsv.
The reasoning assumes successful allocation on bounded inputs.
No allocation failure was injected.

### Crate join

The lead's unmodified aggregate resolved the previous vendor
conflict. All 29 params sources were present in the 558 input files.
Both Lean verification and the release archive with ABI succeeded.
Lean certified 31,848 of 50,178 sites. This checks assembly and
compilation. It gives no extra behavioral coverage.

Resolution includes empty tokens. At an unmatched param. marker,
an empty display key can make the Rust scanner loop. K skips such
a match. The display comparison excludes this nonterminating case.

## Additional CLI failure

Both runs reported 1,793 passes, 83 failures and 1 ignored case.
The stack overflow left some results unreported. Both reported the
same six failing targets. The adapter reached 59 K entries. See
oracle/cli-current.json for the paired failures. The adapter measured
36,977,685 Notes instructions and the matched control measured
33,903,785. Both exceeded the 33,762,858 ceiling. The control tree
matched the pinned Rust sources and emitted no K receipt. The log
comparison checked every completed target against its Cargo summary.
All 1,877 reported statuses match. The abort prevents a complete
comparison of the remaining cases. The additional 3,073,900
instructions over the stock measurement remain a cost concern.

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

## Earlier collection and focused tests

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
| var_tokens.rs | Role and kind providers, FileTokens storage and checked row publication | 51.3% |

The lead removed its duplicate rows. Across Exact3 each of the five
assigned files now appears once. The shared foundation matches
snapshot 007 and all six numeric copies match the shared sources.
