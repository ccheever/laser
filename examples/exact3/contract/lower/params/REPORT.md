# Contract lowering parameters

All five assigned Rust files have partial replacements. No complete file
or standalone test file is claimed. The group covers 3,721 physical
source lines by the assignment's count. The counts below include all
lines in each affected file, including inline tests. They do not measure
the number of lines already replaced.

## Highest rung with passing tests

| Rung | Files | Physical lines | Operations reached by the passing dependent |
|---|---:|---:|---|
| 3 | 3 | 3,006 | params.rs identities and tokens, params/rewrite.rs source classification and owner grouping, var_tokens.rs fallback warning |
| 2 | 2 | 715 | motion.rs and scale.rs have differential evidence and calls from contract-lower |
| 0, 1 and 4 | 0 | 0 | None |

The standalone check on Update 4 exited 1. The required suites passed.
The extra contract CLI returned 101. Both it and a matching unmodified
Rust control aborted on stack overflow. Their reported statuses agree.
No test or instruction budget was changed.

## Evidence

* See AUDIT-RESPONSE.md for F1 through F6. The check ran from a clean
  local clone at 36c5733e5 with both lane variables unset. The library
  and replay also ran with both Rust tree variables unset. The separate
  mixed-table probe reused this native build. The coordinator decides
  rung 4 after another audit.
* evidence.json records pins, executable and input hashes, commands,
  receipts and failures. Lean certified 1,287 of 2,199 production sites.
  The library retained 912 runtime checks. The Wasm test build certified
  2,240 of 3,250 sites and retained 1,010.
* All 576 Rust vectors in 25 families matched. All 114 tests passed
  on optimized native, ASan/UBSan, Pilot and Wasm. All 40 targeted
  mutations failed their tests, including M3, M5 and M10.
* The generated run matched 45 groups of one million comparisons,
  858,537 invalid UTF-8 probes and 1,112,064 Unicode whitespace checks.
  The separate mixed-table run matched 840,000 resolver queries.
  The negative controls rejected all 46 binding bypasses and all
  49 single-site removals.
* The unchanged contract-lower suite passed 205 with 3 ignored.
  Post-call receipts cover 30 K entries. All 25 exact-core-eval tests
  passed with 5 K entries observed. Both suites exercised owner grouping
  and source classification. The 201-file lead assembly verified and
  built with 10,865 of 18,326 sites certified.
* The median batch of 20,000 token names took 3.130 ms in Rust and
  2.465 ms in K with identical checksums. The combined benchmark,
  including the scaling probes, peaked at 4,496 KiB RSS. At 2,000
  declarations one collision pass took 3.129 ms in Rust and 0.440 ms
  in K. See baseline.txt for all samples.
* The repository check passed seven budget categories, 22 regression
  tests, issue format and reference validation.

The separate kmutate sample used seed 1245 and 40 faults in each
of 16 implementation files. There were 615 refusals, 14 timeouts and
11 survivors. The tool returned nonzero. See oracle/kmutate.tsv for
the sample and mutation-survivors.tsv for each equivalence argument.
A timeout is recorded separately from a refusal.

Resolution includes empty tokens. At an unmatched param. marker,
an empty display key can make the Rust scanner loop. K skips such
a match. The display comparison excludes this nonterminating case.

## Additional CLI failure

Both runs reported 1,793 passes, 83 failures and 1 ignored case.
The stack overflow left some results unreported. Both
reported the same six failing targets. The adapter reached 44 K
entries. See oracle/cli-current.json for the paired failures. The
adapter measured 34,594,797 Notes instructions and the matched control
measured 34,478,596. Both exceeded the 33,762,858 ceiling. A separate
shorter-path stock run passed compile_cost and failed the other five
targets. See research.md for the control setup and earlier runs.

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
| var_tokens.rs | Source spans and original literal ownership after expansion | 51.3% |

The lead removed its duplicate rows. Across Exact3 each of the five
assigned files now appears once. The shared foundation matches
snapshot 006 and all six numeric copies match the shared sources.
