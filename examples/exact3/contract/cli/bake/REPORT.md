# Contract CLI bake group

**Rung 2.** No row was promoted. The 26 K entry points in 24 local
implementation files now own more of all three partial sources.
The full check is still red. The [original run](oracle/update6-baseline.json)
and [final run](evidence.json) use Exact3 fa6a2bcc, compiler 335a4d45
and rustc 1.100.1.

| Highest rung | Rust files | Scoped lines | Status |
|---|---:|---:|---|
| 0 | 3 | 795 | Test files awaiting end-to-end K replay |
| 1 | 0 | 0 | |
| 2 | 7 | 3,121 | Four complete files (650 lines) and three partial files (2,471 lines) |
| 3 | 0 | 0 | |
| 4 | 0 | 0 | |

[Coverage](coverage.csv) counts each of the ten files at its full
length, including Rust retained in a partial file.

## What moved to K

* **bake/mod.rs** now uses a K index over unsorted view IDs, one K
  resource table for names and four flags, and a K derive cache for
  lookup, admission, handles and reset. Rust still holds evaluator
  Values, runs bytecode and handles DataSource and Store calls.
* **bake/layout.rs** now uses that index for layout node generations.
  K computes absolute positions and picks the last depth-first frame
  for repeated fragments. K also matches CalcTable for infinite
  percentages. Four fixed cases reproduced the pixel mismatch before
  the change. K resolves effective line height, selects the textarea
  whitespace default, and measures text at all three width offers.
  Rust resolves inherited style, drives LayoutJob and publishes frames.
* **bake/tree.rs** now queries K's retained index for children, owned
  slots and Each regions. This removes two Rust maps and one vector.
  Rust still evaluates bindings and supplies style operations.

## Verification

* All 2,166 Rust vectors and 75 K guards passed the three arms of
  `laser test` (2,241 tests). WebAssembly passed the same 2,166 vectors
  and additional input and storage checks. Each optimized build recorded
  1,192 Lean approvals and 810 residual checks. The [native size
  checks](oracle/limits.json) also rejected the deliberate overflow fault.
* The generator compared 46,001,152 native answers in 1,000,000 seeded
  rounds plus boundary cases. These count calls, including repeated
  inputs. Generated float comparisons use exact bits except for NaN
  results, which compare by class. All 26 bypasses and 37 named K
  faults triggered the required mismatches.
* [Mutation results by file](oracle/mutation-files.tsv) record 318
  refusals out of 320 changes on 335a4d45 and 632 out of 640 retained
  trials on 91ed8193. The [ten equivalent mutations](mutation-survivors.tsv)
  have individual explanations. See [research.md](research.md) for
  commands, the archived baseline and the failed Calc cases.

## Integration

`./check.sh` exited 1. The final adapter added no failures. The 115
shared failures also appeared in both runs before the changes.

| Suite | Stock passed | Stock failed | Adapter passed | Adapter failed | Ignored per run |
|---|---:|---:|---:|---:|---:|
| contract | 2,275 | 116 | 2,276 | 115 | 4 |
| exact-agent-mcp | 19 | 0 | 19 | 0 | 0 |
| Inline bake tests | 4 | 0 | 4 | 0 | 0 |
| MIDI | 5 | 0 | 5 | 0 | 0 |
| Baked release | 2 | 1 | 2 | 1 | 0 |
| Refreshes | 2 | 5 | 2 | 5 | 0 |

The last four rows are subsets of contract. All six scoped panic
messages matched after normalizing thread IDs and ordering. I verified
the assigned Rust tests, core_runner.rs and inline tests against the pin.

Only the Forma budget differed. A breaking write took 10.511451 ms
stock against a 10 ms limit. The adapter passed. This timing test
failed in both runs before the changes. The growth budget failed only
in the original stock run. No speedup is inferred from either result.

[The MIDI benchmark](oracle/update6-bench.csv) measured medians of
5.25 ms Rust and 56.09 ms K for 100,000 shape checks over nine pairs.
Packing is excluded. Both loops allocated zero bytes through the Rust
allocator. K borrowed 441 input bytes and 256 output bytes.

## Remaining work

[Blockers](BLOCKERS.md) includes minimal callers and retained line
counts. Session publication needs atomic style application. Layout
needs inherited direction and font size. Recursive tree emission needs
theme binding and restoration. The three test paths need driver
compilation. MIDI also needs path warnings and step parsing. Refreshes
and baked release depend on the runtime group's live runner.
[Notes for the lead](NOTES.md) describe the storage required to link
the typed evaluator, style and layout producers.
