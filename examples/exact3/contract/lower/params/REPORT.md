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

## ParamToken metadata and written ranges

No rows raised. The requested row is params.rs, 1,043 lines.
Commit 58d372aebe imports ClParamToken, CLI resolver and fold
operations, and the range records and services. K rewrites defaults,
checks attribute spelling, constructs token metadata, follows dependencies
through conditionals and cycles, schedules probes, retries unsuccessful
batches and orders range and unit errors. The host projects the syntax
and runs the actual typed checks at each selected batch. Commit
05cf40870b adds independent comparisons and documents the missing
producer. The published range cursor accepts a reply but supplies
neither a checked design nor the per-override tuple values.

The earlier materialization, variable, motion and scale work remains
described in research.md. The other four files retain their earlier
coverage. The suite table counts calls in passing suites only.
The extra CLI failure earns no coverage.

## Evidence

* A clean checkout of 58d372aebe ran check.sh under compiler 3214567e,
  Exact3 fa6a2bcc and rustc 1.100.1 with LANE and LANE_ROOT unset.
  The Rust-free library and replay modes passed separately. The final
  joined source and import hashes match the tested checkout.
* Lean certified 4,344 of 7,483 sites and kept 3,139 runtime checks.
  The Wasm build certified 6,538 of 10,102 sites and kept 3,564 checks.
* All 30 sibling tests passed. The 780 vectors in 29 families
  matched. All 176 tests passed on optimized native, ASan/UBSan,
  Pilot and Node Wasm. Each of the 83 targeted mutations failed
  a test in a complete three-engine report.
* All 57 generated groups matched over a million iterations each,
  plus 858,537 invalid UTF-8 probes and 1,112,064 whitespace cases.
  Controls caught 75 bypasses, 78 removed forwarding sites and 26
  changed answers including the token name. Three calls moved
  inside K and lost their Rust ABI receipts in the lowerer suite.
  Their bypass and altered-return controls remain, plus internal
  mutations and required receipts for both written operations.
* Additional comparisons matched 1,000 written designs with 334
  diagnostics and 1,000 metadata inputs with 2,000 tokens and 818
  diagnostics. The existing probes matched 10,000 expression edits,
  3,970 ordered sites in 10,000 motion expressions, 2,500 carried
  views and 5,000 overrides before layout. Resolver, scale and depth
  comparisons matched 840,000, 100,000 and ten cases respectively.

| Suite | Passed | Ignored | Distinct K entries |
|---|---:|---:|---:|
| contract-lower | 205 | 3 | 43 |
| exact-core-eval | 25 | 0 | 11 |
| exact-engine-origin | 177 | 2 | 18 |

The lowerer reached cl_params_written and cl_params_findings. The
additional CLI reached those two and cl_params_metadata. Metadata
is covered by direct comparisons and negative controls.

### Mutation sweep

Only written and metadata were sampled. Of 80 mutations, 79 were
refused, one was equivalent and none timed out. The written sweep
exited 1 because its four-byte boundary mutant survived. The Forma
header already requires 44 bytes on entry and resume checks for at
least 40. See mutation-survivors.tsv. Including earlier samples
for the other 34 files, oracle/kmutate.tsv contains 1,371 refusals,
53 survivors and 16 inconclusive timeouts across 1,440 trials.
All 11 supplemental guards passed on three engines.

### Crate join and repository gate

The default lead join at 31a620780c included all 37 params inputs
among 638 files. It failed with LSR0102 on seven Plan and kernel
functions from collections. Its linked helper alone then hit
LSR0202 and LSR0203 on two duplicate scale names. Commit e00688a031
adds a checked import projection. Using both helpers in scratch
built the release archive and ABI, with 38,879 of 61,806 sites
certified across three modules. Both altered provider controls
were refused. The lead still needs to apply the sequence in NOTES.md.

Three npm run check attempts hit the shared 60-second deadline
at 60.07, 60.07 and 60.44 seconds. All four commands passed
individually. An unchanged npm run check then passed in 32.14
seconds, covering seven budget categories, all 22 caps tests,
issue format and 2,475 references in 337 LLP documents.

### Measurement

Over nine batches of 20,000 token names the median was 4.904 ms
for Rust and 3.692 ms for K. Every checksum was 58,760,000.
Combined peak RSS was 68,752 KiB. Display at 100,000 names took
29.07 ms for Rust and 97.91 ms for K. All 236,770 bytes agreed.
See baseline.txt for the load-sensitive measurements.

Resolution includes empty tokens. At an unmatched param. marker,
an empty display key can make the Rust scanner loop. K skips such
a match. The display comparison excludes this nonterminating case.

## Additional CLI failure

The control and adapter each reported 1,793 passes, 83 failures
and 1 ignored test. The comparison matched all 1,877 reported
statuses, 25 completed summaries and the same six failing targets.
Both aborted on a stack overflow. The unreported tests remain
unverified. The adapter reached 70 K entries. See
oracle/cli-current.json for the paired results.

The Notes measurement was 37,905,621 instructions for the adapter
and 33,903,785 for the same-pin Rust control. Both exceed the
33,762,858 ceiling. The extra 4,001,836 instructions in the adapter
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
