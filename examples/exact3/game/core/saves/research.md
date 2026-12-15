# Saves port study

## Interface and storage

Directory and layout_graph suggest reserving space before publication.
The portable implementation uses checked offsets into immutable byte
ranges, one exclusive loan for each output, a status and a published
length. Discard all scratch after an error. This gives the same ownership
rule for the decoder, migration report and writer. The adapter lends
buffers and retries on a capacity request. The session owns the backing
memory, including the cost of growth. Default game construction, typed
hooks, cache ownership, candidate lifetime and final publish remain in
Rust. See [the boundary table](README.md) for the corresponding items.

The first import experiment supported only plain integer fields and native
builds. Compiler 2f0700f0 now supports explicit targets and record calls
across files. The [group plan](../PLAN.md) still specifies an ordered
join for the shared nested, sum and flagged types. It brings in the base
hash, text and LZ code, the shared reader, codec and shape definitions,
Events' input validation and Tree's existing Data index. The two
[report type projections](migration_types.lsrk) use the exact fields
from game/data/types.lsrk. The [migration code](vendor/game/data/migration.lsrk)
is copied unchanged from game/data. No separate external library was
needed. The frame reader, decimal refusal formatter, root fold, graph
walk and loan protocols are local to saves.

## Identity baseline

The workload is Sim::identity_of on the complete 1,918-byte Drift save.
Each timed batch makes 500,000 calls including the generated K boundary
and compares both identity words. The K return is 32 bytes. Neither path
allocates per call. After a warm-up, alternate order and repeat Rust for
a noise control. Timing includes verification of the outputs. Record
wall-clock nanoseconds and peak RSS for the combined process.

| Run | Rust median | K median | Rust control median | Peak KiB |
|---|---:|---:|---:|---:|
| [Identity slice](bench.csv) | 40.51 ms | 18.53 ms | 46.36 ms | 2,304 |
| [Full library](bench-current.csv) | 50.00 ms | 18.63 ms | 40.21 ms | 10,752 |

The second run used compiler 2f0700f0 and Rust 1.100.1. The median paired
difference was 29.73 ms. The Rust control alone ranged from 27.28 to
73.69 ms. The portable peak measurement includes process setup. The first
baseline used the system timer and the second uses child resource usage.
These shared-host samples do not isolate memory by implementation or
predict end-to-end migration cost. Retain the shipping implementation.

## Differential evidence

The Rust oracle taps all 17 load sites in save_loading and 10 in
save_evolution_017, preserving assertions in separate fixture copies.
The actual integration suites use unchanged tests. The taps compare the
inspection projection at load boundaries. They do not purport to compare
every typed transformation in three-arm replay. Other vectors cover
ordered paths, labels, refusals, save output, root folding and field work.

- 70 identity cases cover every short prefix, invalid magic, version
  limits and seeded words. 92 inspection calls give 56 distinct rows.
  Wasm also checks all 1,918 truncated Drift prefixes and error positions.
- All four complete writes reproduce the bytes from two Rust games,
  compressed and uncompressed. The ten digest vectors use the Rust Data
  hasher and controlled root streams. Integrated game tests exercise the
  actual caches. A one-byte output loan lets the compact decoder validate
  the packet before allocating its expanded size.
- Registration and adoption yield 122 trace rows. Rust still owns the
  declarations and typed compatibility checks. K returns path indices
  in order, rejects invalid paths and chooses a reported-load outcome
  from canonical descriptions and counters.
- All ten removed-field workloads agree in Wasm including field order,
  change counts and work. For 2,048 fields the indexed path charges
  43,010 operations and the seeded linear scan 2,098,176. Three-arm replay
  covers both through 256 fields. Integrated resource tests exercise
  both load routes and sizes. The K Data implementation counts work,
  including the existing report index, before publishing any rows.
- [Evidence](evidence.json) records 191 optimized/sanitized/Pilot tests,
  17 Rust fixture tests and 2,090 Wasm calls. Lean approved 1,212 of
  2,122 sites on each target. The remaining 910 keep runtime checks.

## Mutation study

[The sample](mutation-sample.tsv) records independent kmutate runs during
development. I sampled all nine authored implementation files. The
declaration projection has no functions. Of 106 seeds, 94 were refused
on the first run, 12 survived and none timed out. Nine survivors now
have a named negative test in [seeds.py](oracle/seeds.py). The other
three have [equivalence arguments](mutation-survivors.tsv). The 28
named mutants include those nine. All 28 have failing tests with an
unchanged control. This is a sample, with no exhaustive mutation claim.

To resample one source in the port environment, run from this directory
with the desired file name and budget. The driver joins against the
unchanged parent and regenerates tests from the committed tables.

```bash
export SAVES_CORE="$(cd .. && pwd -P)" PYTHONDONTWRITEBYTECODE=1
kmutate report.lsrk --root . --run 'bash oracle/mutant.sh report' --max 6
```

The samples found missing conflicting-target, legacy decoding, compact
frame, capability and diagnostic buffer cases. The refusal writer needed
a zero check for gd_decimal, whose short-buffer result differs from
gd_copy's GD_NONE. Short diagnostic prefixes are now all exercised. An
initial compact-section seed failed with `AssertionError: ('frame', ...)`
because a literal cut at byte 83 still fell inside the allocator. Recording
the writer position at the start of the actual section gives byte 84.
The mutant then traps at `slice.tail(88) out of bounds (len=84)` and
the real implementation returns the Rust refusal position.

## Integration, misses and remaining dependencies

An early rustc invocation reported `E0463: can't find crate for
exact_game_core`. Cargo supplies per-artifact dependency directories.
The harness reads the emitted artifact JSON. The tap count first missed
two is_err calls. The revised pattern asserts the complete call count.
The components macro also needs CARGO_PKG_NAME. An ad hoc debug adoption
probe initially assumed a hash suffix for libexact_game_drift.rlib and
reported an absent extern location. The correctly located library
matched all 122 rows. The integrated command uses Cargo for that example.

The first core suite reported `558 passed; 1 failed; 17 ignored` at
every_test_file_is_registered with `Bun 1.3.14 is older than the pinned
Bun 1.4.5`. The checker now selects the installed pinned Bun. A wider
adapter then failed core/tests/content.rs:370 with `header mutation 26
allocated 129 times, past the fixed bound of 128` (20 passed, 1 failed).
Short-lived parser, input and schema loans now use inline arrays with
heap fallback. Splitting off an entire resource vector transfers it.
The unchanged 10,000-mutation test measured a maximum of 124 and the
focused content binary passed all 21 cases.

A grouped edit declaration gave LSR0105 for the second output slice.
Repeating edit on each slice fixed the loan. The minimal function-valued
game hook produced LSR0005. The production plan returns step indices for
specialized dispatch. The registered games still need K implementations
of those hooks and a History owner for detached typed reconstruction,
rebuild and publication. A passed integration suite verifies the replaced
paths only. Rust retains shape traversal, typed conversion, an ordered
registry and the returned simulation. See [requests for the lead](NOTES.md).

## Combined library

At integration commit 9a723f226 the lead joiner collected 150 sources,
including the save group once and the Tree index once. Running
`laser verify joined.lsrk --lean --target=TARGET --json` on native64 and
wasm32 approved 5,171 of 9,465 sites on each. These counts describe the
whole production join. The isolated save evidence uses the smaller
library. The integration adapter and the differential replay were run
as separate stages. The evidence collector checks byte equality of the
joined source, native archive, bindings and registration trace between
those stages.

## Integrated results

The default dependent is exact-game-drift. It reloads kept saves and a
save made during a drag. Core passed 887 cases with 19 ignored. Drift
passed all 16. The adoption trace matched all 122 rows after linking the
K library. The generated overlay leaves four warnings about replaced
Rust paths, covering Hasher, delivery_checked and hash_encode, hash_moves
and Entry.compact. All 20 assigned Rust tests ran unmodified.

An earlier planned full exact-game-save-check run would build the Guide
desktop and audio stack. Cargo's inverse tree includes alsa-sys through
cpal and native-sound. The host probe returned `Package 'alsa', required
by 'virtual:world', not found`. I stopped that build during dependency
compilation. The extra check builds the original save-check library and
runs eleven independent Rust test files directly. All 45 tests passed.
This excludes guide.rs and is supplemental to Drift. The host lacks the
development metadata for that test's native dependency. No packages
were installed and no Guide result is claimed.

The group ledger utility stopped on a stale Delivery receipt before
reaching saves. [NOTES](NOTES.md) records the assertion. A separate
check matched all seven assigned paths, kinds, newline counts and K
paths to the pinned Rust tree and the lead's plan. The seven-row ledger
counts 3,250 lines. The lead's extra terminal line per file accounts
for the difference from the shared 3,257.
