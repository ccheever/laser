# Forma parameter port

The lane is at rung 2. All nine files and 5,659 assigned lines are
accounted for. Three source files remain partial. All six test files
have fixture replay. Neither full Cargo suite passed.

| Highest rung | Files | Assigned lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 9 | 5,659 |
| 3 | 0 | 0 |

The 2,058 source lines include unported code. The remaining 3,601
lines are Rust tests. The group has 1,964 lines of K implementation
across 22 files, 1,100 lines of adapter code, 2,846 other
oracle source lines and 15 shell entry lines. These counts
exclude data, vendored sources, generated bindings and negative examples.

## What moved

* forma_uses now sends a plan loan and typed operands to K. K tracks
  reads through actions and derives, chooses the via and state, matches
  node instances, visits expressions and checks a source digest table.
* forma_params now uses K for spelling, diagnostics, group order,
  folded name lookup, short names and library reachability and JSON.
  K rebuilds the spelling table per call. The old Rust index is gone.
* forma_levels now returns a level tag and UTF-8 name from a walk over
  typed K rows. K orders and searches parameter, app, role and package
  names and accepts a 64-bit tuple. JSON operations use the existing K
  scans. No live Rust name map is consulted.

Five Rust test rows rose from rung 0 to rung 2. Their case bodies and
assertions still run in both complete suites. A supplemental binary
observes the fixtures that do not reach a replaced method on that path.
K receives the relevant operation inputs. The compiler and formatter
remain providers, and no supplemental call counts as a direct trace.

| Test module | Direct cases | Supplemental cases | Supplemental snapshots |
|---|---:|---:|---:|
| forma_levels | 10 | 0 | 0 |
| forma_native_params | 11 | 1 | 7 |
| forma_package_params | 12 | 5 | 13 |
| forma_params | 2 | 3 | 16 |
| forma_params_scope | 2 | 13 | 32 |
| forma_params_tools | 10 | 4 | 5 |

Package and native fixtures now compare parameter chains and located
refusals. Scope adds in-memory plan strings and large groups after the
timed interval. Tools adds the named design, lint, icon and image cases.
The parameter tests add inline source and both inputs to the formatter.
The earlier levels replay remains in place.

## Verification

* Repository `npm run check` passed, including 22/22 budget tests,
  issue format and reference checks.
* Compiler 3214567e, base snapshot 007 verified by content.
  All 118 cases passed on each of optimized native, sanitized native,
  Pilot and Wasm. The fixed Rust corpus has 1,413 observations.
  The standalone three-arm replay also passed.
* Lean approved 1,160/2,094 native library sites (934 residual)
  and 2,371/3,590 Wasm test sites (1,219 residual).
* 20 generated comparisons per iteration over 1,000,000 iterations,
  including 256 tag bytes, 142,858 truncated streams and
  62,500 invalid UTF-8 inputs. These are correlated inputs.
  There are no exported float parameters. The generator uses both
  zeros, both infinities, a NaN and a subnormal in f64 operands.
* The adapter build rejected 35 stock-body returns and
  35 discard variants at its source inventory check before
  rustc. The compiled binding controls separately rejected
  36 skips and 36 discarded results. These are preflight
  builds and binding probes. Cargo runs once per arm of each comparison.
* K mutation samples refused 844/857 with no final timeouts.
  See mutation-survivors.tsv for the 13 survivors and the
  oracle/sweeps directory for the pins and input hashes. Unchanged
  sweeps were verified from cache.
* Median of seven alternating spelling microbenchmarks on this host
  was 11.571 ms in K and 9.567 ms in Rust.
  Median peak RSS was 1,966,080 and 1,966,080 bytes respectively.
  This measures spelling only.

## Paired Cargo results

Both builds passed all 73 assigned cases and 19 exact-agent-mcp tests.
There were 47 direct K traces and 26 supplemental cases with
73 snapshots. Both complete suites exited 101 and both hit
stack_depth::deep_whens_fit_a_small_stack, exit -6. Counts include
the recovery runs, with two ignored tests on each side. The group check
compares named failures and exits nonzero when the adapter adds one.
A zero comparison exit does not establish rung 3.

| Commit | Stock passed/failed | Adapted passed/failed | Check exit | Only stock | Only adapted |
|---|---:|---:|---:|---|---|
| 9aa647b8ab | 2273/118 | 2273/118 | 0 | none | none |
| 467f47afd1 | 2272/119 | 2273/118 | 0 | resource_clock_advice_grows_with_derives | none |
| a9b28d93a8 | 2273/118 | 2274/117 | 0 | compile_cost | none |
| 9f1fe7844d | 2273/118 | 2273/118 | 0 | none | none |
| daa9bd3d91 | 2274/117 | 2273/118 | 1 | none | compile_cost |
| 5c573056d5 | 2273/118 | 2273/118 | 0 | none | none |
| f5f2defa3c | 2273/118 | 2273/118 | 0 | none | none |
| 9b06971c0a | 2274/117 | 2273/118 | 1 | none | compile_cost |
| 07e5bdd2b4 | 2273/118 | 2273/118 | 0 | none | none |
| 3fa0176555 | 2273/118 | 2273/118 | 0 | none | none |
| 980b7a4ad3 | 2274/117 | 2273/118 | 1 | none | compile_cost |

The refresh is the first row. Each coverage commit contains its own
evidence.json and oracle/integration.json with the complete named
failure sets and call traces. The compile_cost difference changed
direction across runs. Traced retries of a failing linked binary made
no completed K calls. Causation remains unresolved. See BLOCKERS.md
for the three provider requirements, remaining line counts, errors and
reproduction commands. NOTES.md gives the requested interfaces.

The final paired check exited 1. Stock passed 2,274 Contract tests and
failed 117. Adapted passed 2,273 and failed 118. The extra failure was
compile_cost. The Notes fixture used 33,814,419 instructions against a
ceiling of 33,762,858. All three isolated retries exceeded that ceiling.

## Limits and next steps

The graph group's sources.lsrk supplies design path decisions. All 54
of its path vectors ran with the group. The supplemental reader checks
group order, hiding and available diagnostics for inputs with more than
128 tokens. It skips the per-token reaches and levels walks on those
large inputs. The formatter and compiler still run in Rust.

The first missing input is a mapped plan with syntax, styles and origins
from one revision for forma_uses (930 lines). The next is a checked
editable generation for forma_params (711 lines) with folding, mapped
recompile and publication. The last is a reusable parsed app and package
generation for forma_levels (417 lines). Rust still holds those inputs,
assembles component IR and applies JSON updates. Once the owners supply
these interfaces, replace the remaining projections and rerun both Cargo
suites before considering rung 3.
