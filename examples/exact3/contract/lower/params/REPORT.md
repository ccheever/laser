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

## Design, Folding and linked kernel style

Four assigned files use newly published services, in descending
size order. They account for 2,771 physical lines. All four remain
partial. Mutation and direct comparison evidence covers the new
operations. Only calls traced in the passing suites count toward
rung 3. The 950-line params/rewrite.rs row keeps its earlier result.

| File | Additional work in K | Commit |
|---|---|---|
| params.rs | Materialize overrides and dial readers, seal checked replies, index first token and icon by name | 7fe9747bdb |
| var_tokens.rs | Apply app precedence, map package lines, project first-tuple token kinds | ec89636a87 |
| motion.rs | Share package materialization and select first-tuple timing ranges | 078b3101c9 |
| scale.rs | Read column names, evaluate lengths and validate shadow paints and platform references | eb426f3105, 635445f337 |

The first mixed scale comparison failed on an unfinished nested
`CaLc(radius.full`. Rust closes an open CSS function at EOF. K now
retries rejected syntax with the missing closing parentheses up to
the kernel's depth limit. All 100,000 scale probes then agreed.
The first additional CLI run found one added failure for a
platform color with asset name `space.md`. K now validates the
reference and checks its fallback without changing the published
spelling. The first Wasm build also rejected a public Forma arena
parameter. Keeping both arena helpers private in the flat module
fixed that build. See BLOCKERS.md and research.md for details.

## Evidence

* Clean checkout 6963758193 used compiler 3214567e, Exact3 fa6a2bcc
  and rustc 1.100.1 with LANE and LANE_ROOT unset. The Rust-free
  library and replay modes passed separately.
* Lean certified 4,155 of 7,112 sites with 2,957 residual checks.
  The Wasm build certified 6,238 of 9,600 sites with 3,362 retained.
* All 25 sibling tests passed on three engines. The 780 records
  in 29 families matched. All 171 tests passed on optimized native,
  ASan/UBSan and Pilot. All 171 also passed under Node on Wasm.
  Each of the 72 targeted mutations failed a test in a complete
  three-engine report.
* All 57 generated groups matched over a million iterations each,
  plus 858,537 invalid UTF-8 probes and 1,112,064 whitespace cases.
  Negative controls caught 72 bypasses, 75 removed forwarding sites,
  and 23 changed answers including the token name.
* The private comparisons matched 10,000 expression edits, 3,970
  ordered sites in 10,000 motion expressions, 2,500 expanded views
  and 5,000 override designs before layout. Resolver, scale and
  depth probes matched 840,000, 100,000 and ten cases.
* The lowerer passed 205 tests with 3 ignored and traced 44 K
  entries. It reached cl_params_material, cl_params_checked,
  cl_params_pick and cl_var_tokens_kinds. All 25 exact-core-eval tests
  passed with 11 traced K entries. The exact-engine-origin suite
  passed 177 with 2 ignored and traced 18. The additional CLI
  exercised all nine new K entries. Neither passing dependent
  reached those nine. Their existing shared calls support rung 3
  for the earlier subsets only. The failed CLI adds no rung credit.
* Median time over nine batches of 20,000 token names was 6.927 ms
  for Rust and 5.376 ms for K. Every checksum was 58,760,000.
  Combined peak RSS was 71,792 KiB. Display at 100,000 names took
  37.45 ms for Rust and 116.58 ms for K. All 236,770 bytes agreed.
  See baseline.txt for individual load-sensitive measurements.
* Two unchanged npm run check attempts exceeded the 60-second
  budget at 60.32 and 60.22 seconds. A retry passed in 44.89
  seconds, covering seven budget categories, all 22 caps tests,
  issue format, and 2,377 references in 337 LLP documents.

### Mutation sweep

Only material, checked_values, packages, timing and kernel were
sampled, with 40 mutations each. The tests rejected 184, while 16
survived and none timed out. Each file's tool run exited nonzero.
The 29 unchanged implementations retain 1,108 refusals, 36 survivors
and 16 timeouts. Those timeouts remain inconclusive. The combined
archive has 1,292 refusals, 52 survivors and 16 timeouts across
1,360 trials. See oracle/kmutate.tsv and
mutation-survivors.tsv. Five follow-up tests passed on all three
engines, including short-header and short-scratch loans. They do
not change the recorded mutation outcomes. The reasoning assumes
successful allocation on bounded inputs.

### Crate join

All 35 params inputs are present in the lead's 598-file join,
including the isolated kernel projection. Lean certified 34,440 of
54,734 sites. The release archive and ABI built.

Resolution includes empty tokens. At an unmatched param. marker,
an empty display key can make the Rust scanner loop. K skips such
a match. The display comparison excludes this nonterminating case.

## Additional CLI failure

The control and adapter each reported 1,793 passes, 83 failures
and 1 ignored test. The comparison matched all 1,877 reported
statuses, 25 completed summaries and the same six failing targets.
Both aborted on a stack overflow. The unreported tests remain
unverified. The adapter reached 68 K entries. See
oracle/cli-current.json for the paired results.

The Notes measurement was 36,971,151 instructions for the adapter
and 33,903,785 for the same-pin Rust control. Both exceed the
33,762,858 ceiling. The extra 3,067,366 instructions in the adapter
remain a performance concern. The control used the pinned Rust
sources and produced no K receipts.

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
| scale.rs | LowerCx declarations and typed by_column projection | 15.8% |
| var_tokens.rs | Checked Forma producer, role validation, FileTokens storage and row publication | 51.3% |

The lead removed its duplicate rows. Across Exact3 each of the five
assigned files now appears once. The shared foundation matches
snapshot 007 and all six numeric copies match the shared sources.
