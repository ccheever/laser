# Contract CLI bake group

The audit gaps are closed. The layout port now resolves inherited
direction and font size through the style kernel. Its other style
fields and solver job remain partial. The check uses Exact3 fa6a2bcc, compiler 3214567e and
Rust 1.100.1. [Evidence](evidence.json) records the commands, checks,
remaining failures and comparison of both complete test runs.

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

The library has 33 entry points across 31 local implementation files.

* **Lint** now computes inherited visibility and placeholder flags,
  direct child extents and replaced descendants in linear time.
  The first diagnostic still follows preorder. On 32,000 hidden
  buttons the K median dropped from 1,118 ms to 6.53 ms. The final
  Rust median was 59.78 ms with layout included. K starts with the
  packed frames. [Research](research.md) records all four sizes.
* **Layout** uses the style kernel's computed rows to select inherited
  direction and font size. The adapter lends the candidate rows.
  Rust still drives the solver job and lowers other fields.
* **Session** uses K settings, ordered fact refresh, resource flags,
  memo values, frame bindings, cache invalidation and projection.
  Rust retains VM execution, provider callbacks and the typed tree.
* **Tree** uses K operation batches, frame stacks, view allocation,
  sites, children, slots, graph application and accepted roots. Rust
  evaluates bindings, binds themes and supplies property and patch
  values. The public testing API copies K frames into a Rust map.

## Verification

* The three execution modes agreed on 2,894 fixed vectors and 76
  guards, 2,970 tests in total. Optimized Wasm passed all 2,894
  vectors and its boundary checks. Both optimized builds recorded
  1,824 Lean approvals and 1,100 residual checks. The [native size
  test](oracle/limits.json) caught both overflow mutations.
* Rust and K agreed on 53,001,408 generated calls including boundary
  cases and repeated inputs. Each of the 33 entries ran at least
  one million times. Numeric NaNs compare by class where described
  in [README.md](README.md). Every adapter rejected the missing call,
  changed byte and substitution of the Rust answer. All 47 named
  K faults produced a failing parity test.
* [The audit response](AUDIT-RESPONSE.md) maps each finding to its
  check. For lint, facts and computed styles, 100 faults failed fast,
  15 more failed the complete Wasm audit, four failed on the added
  guard cases and one failed the native size check. The [retained
  records](oracle/mutation-files.tsv) cover 1,240 mutations across
  three compiler pins, with 1,230 refused and ten equivalent. Prior
  campaigns retain their pins and file hashes. The check verifies
  those records and the [current inputs](oracle/mutation-inputs.json).

## Integration

`./check.sh` passed the comparison. Both Cargo suites exited 101, so
rung 3 remains blocked. Stock and adapted contract runs had identical
sets of 116 failing tests. All 19 dependent tests passed in both runs.

| Suite | Stock passed | Stock failed | Adapter passed | Adapter failed | Ignored per run |
|---|---:|---:|---:|---:|---:|
| contract | 2,275 | 116 | 2,275 | 116 | 4 |
| exact-agent-mcp | 19 | 0 | 19 | 0 | 0 |
| Inline bake tests | 4 | 0 | 4 | 0 | 0 |
| MIDI | 5 | 0 | 5 | 0 | 0 |
| Baked release | 2 | 1 | 2 | 1 | 0 |
| Refreshes | 2 | 5 | 2 | 5 | 0 |

The last four rows are subsets of contract. All six scoped panic
messages matched after normalizing thread IDs and ordering. I verified
the assigned Rust tests, core_runner.rs and inline tests against the pin.

The 10 ms Forma budget failed in both runs. The breaking write took
11.288848 ms stock and 10.873554 ms adapted. These tests run on a
shared host.

[The MIDI benchmark](oracle/review-bench.csv) measured medians of
5.05 ms Rust and 56.91 ms K for 100,000 shape checks over nine pairs.
Packing is excluded. Both loops allocated zero bytes through the Rust
allocator. K borrowed 441 input bytes and 256 output bytes. This
sample measures one diagnostic path.

## Remaining work

[Blockers](BLOCKERS.md) records the retained Rust and the provider
interfaces. The session needs typed VM execution, provider callbacks
and root font installation. Layout needs the remaining style lowering
and solver turns. Tree emission needs setters consuming the K theme
context. The test modules need checked plan replies. MIDI also needs
warning and step producers. Refreshes and baked release depend on
the runtime group's live runner. [Notes for the lead](NOTES.md)
describe the storage and callbacks.
