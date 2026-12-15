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

The clean Update 4 check exited 1. Both required suites passed. The
extra contract CLI returned 101. Both it and a matched stock Rust
control aborted on stack overflow. Their reported statuses agree.
No test or instruction budget was changed.

## What changed

The review found two missing tests and a scaling problem. The largest
finite step and first declaration of a shared token are now tested in
both replay and generated comparisons. One-shot display builds an
index for messages with multiple markers. Its ABI takes two additional
borrowed buffers before dst. NOTES.md specifies their sizes.
AUDIT-RESPONSE.md records the faults and the tests that detected them.

K now also performs per-column substitution, shadow length splitting
and reply assembly, expanded parameter scans, motion helper literal
dispatch and fallback name extraction. The coverage ledger still
requires the five integrations below before any row can be complete.

## Evidence

* The clean local clone at 582400a8a ran with LANE and LANE_ROOT
  unset on compiler 9d7587d8, Exact3 fa6a2bcc and rustc 1.100.1.
  Library and replay passed separately with RUST_TREE and EXACT3_BASE
  unset. The supplemental mixed probe was expanded after that checkout
  and rerun against its native library.
* evidence.json records pins, executable and input hashes, commands,
  receipts and failures. Lean certified 1,360 of 2,310 production sites
  and retained 950 checks. The Wasm tests certified 2,610 of 3,677
  and retained 1,067.
* All 780 Rust vectors in 29 families matched. All 146 tests passed
  on optimized native, ASan/UBSan, Pilot and Wasm. All 51 targeted
  faults failed their tests, including A5 and A8.
* The generated comparison matched 50 groups of one million iterations,
  858,537 invalid UTF-8 probes and 1,112,064 Unicode whitespace checks.
  The controls rejected 51 successful ABI bypasses, 54 call removals
  and a changed token result. A separate run matched 840,000 resolver
  queries, 100,000 scale inputs and 10 length and depth cases.
* The unmodified contract-lower suite passed 205 with 3 ignored
  and 31 distinct K entries traced. All 25 exact-core-eval tests
  passed with 5 K entries traced. The 237-file lead assembly verified
  and built with 12,959 of 21,280 sites certified.
* The median of nine batches of 20,000 token names took 3.336 ms in
  Rust and 2.298 ms in K. Every checksum was 58,760,000. The combined
  benchmark peaked at 71,408 KiB RSS. With 100,000 names and 7,693
  markers, the final one-shot display took 43.70 ms in K and 11.32 ms
  in Rust. All 236,770 output bytes matched. See baseline.txt for raw
  samples. The review's previous 144.6 s was from a separate run.
* The repository check passed seven budget categories, 22 regression
  tests, issue format and LLP reference validation.

The separate kmutate sample used seed 1245 and 40 faults in each
of 18 implementation files. There were 693 refusals, 16 timeouts and
11 equivalent survivors. The tool returned nonzero. See oracle/kmutate.tsv
for the sample and mutation-survivors.tsv for each equivalence argument.
Timeouts are inconclusive.

Resolution includes empty tokens. At an unmatched param. marker,
an empty display key can make the Rust scanner loop. K skips such
a match. The display comparison excludes this nonterminating case.

## Additional CLI failure

Both runs reported 1,793 passes, 83 failures and 1 ignored case.
The stack overflow left some results unreported. Both reported the
same six failing targets. The adapter reached 48 K entries. See
oracle/cli-current.json for the paired failures. The adapter measured
34,015,230 Notes instructions and the matched control measured
34,478,596. Both exceeded the 33,762,858 ceiling. A separate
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
