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

The standalone check on Update 3 exited 1. The required suites passed.
The extra contract CLI returned 101. The comparison to the previously
recorded pinned Rust control found zero differing reported test outcomes.
No suppression or updated limit was applied.

## Evidence

* evidence.json records both pins, the executable digest, the Rust
  toolchain, source and replay hashes, commands, per-family counts,
  per-process traces and observed failures. The production static
  library retained 793 checks and certified 1,248 of 2,041 sites.
* All 534 fixed Rust vectors in 24 families matched. All 92 tests
  passed on optimized native code, ASan/UBSan and Pilot. All 92 passed
  on Wasm. The Wasm suite certified 1,998 of 2,876 sites and retained
  878 checks. All 37 targeted behavior mutations failed their tests.
* The seeded run matched on 45 comparison groups over one million
  iterations, including error strings and invalid byte probes. The
  full Unicode whitespace comparison passed on 1,112,064 scalars.
  Every one of the 46 generated binding bypasses was caught.
* The unchanged contract-lower suite passed 205 with 3 ignored.
  Its post-call receipts cover 30 K entry points. All 25 exact-core-eval
  tests passed with 5 K entry points observed. Grouping and source
  classification now have receipts in both suites.
* The lead's 142-file assembly verified and built after adding the
  shared numeric dependency paths to this group's base.txt. It certified
  7,570 of 13,024 sites with 5,454 checks retained. The earlier assembly
  had omitted three numeric files. No lead or shared source was edited.
* The new nine-pair benchmark in baseline.txt measures only token naming.
  Median per 20,000 names was 3.199 ms in Rust and 2.303 ms through K.
  Combined peak RSS was 2,128 KiB. The checksum matched every time.

The separate kmutate sample used seed 1245 and four faults per group
implementation file. Of 64 mutations, 63 were refused and none timed out.
The tool returned 1 for the single survivor at text.lsrk line 36. The
private lookup's malformed-pair branch cannot fire after table validation.
See mutation-survivors.tsv and oracle/kmutate.tsv. All six initially
surviving changes in the newly extended files were caught on retry by
additional tests. This is a sample, with no claim of exhaustive mutation
coverage. The repository check passed all seven budget categories, 22
regression tests, issue format and reference validation.

## Additional CLI failure

Both runs reported 1,793 passes, 83 failures and 1 ignored test. The
integration target aborted on stack overflow, so these counts exclude
any unreported cases. Both runs ended with the same six failing targets.
The CLI reached 44 generated K entries. See oracle/cli-current.json
for the paired names and statuses. The adapter took 34,655,176 Notes
instructions, 790,774 more than the Rust control and 892,318 above the
ceiling. This is a measured overhead even though the control also failed.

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

## Supplemental exact-session failure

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

The lead table still repeats all five group paths. NOTES.md asks the
lead to remove those duplicate rows under the single-writer rule.
The group table itself contains exactly one row per assigned path.
The next integration step is to connect the checked producers named
above and replay their actual view and design generations.
