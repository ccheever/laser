# Contract CLI vocabulary audit response

The audit found five gaps in the evidence. Its comparisons agreed with
the six production files at the Exact3 pin. These changes keep those
files at rung 2. The three integration files stay partial. See
[coverage.csv](coverage.csv) for ownership and [REPORT.md](REPORT.md)
for the counts and integration results.

## G1. Suggestion thresholds

Added 68 Rust answers in oracle/audit-commands.jsonl. The argument
vectors are also the suffix of oracle/inputs.json. The check verifies
the split, preserves the previous random corpus and compares each
answer again with Rust before running the combined replay.

* The long miss UINotificationFeedbackGeneratorx has exit 1 and a
  148-byte diagnostic suggesting haptics. The old 24-byte cutoff
  mutation loses that suggestion. The corpus also covers ordinary
  short names, long misses, Unicode and the 140/141-byte boundary.
* The text and JSON forms of cont must return content-design, choice,
  let and menu in that order. A fifth candidate exists. The earlier
  form and background cases have exactly four candidates.
* oracle/command_replay.py seeds both of the auditor's edits. The
  command tests check exit, output and diagnostics. oracle/bounds.lsrk
  and oracle/mutation/lookup.lsrk also test the private count, stop
  words, prefix lengths and edit thresholds. This covers cases the
  pinned names cannot distinguish through the command.

## G2. Generated command coverage

oracle/generated.rs sorts and deduplicates the name pool, then varies
edits, case, Unicode, long suffixes, repeated arguments and prefixes.
Every one of the million primary command comparisons supplies at
least one non-flag name and requires a success or a refusal. It counts
both. Help and usage errors run as 977 additional comparisons. Six
further cases exercise long UTF-8 arguments, large responses and many
arguments. The native oracle compares both output streams, interleaving
and exit. The other eleven readers retain their million comparisons
each. All twelve still receive every lone byte from 128 through 255.

## G3. Detecting discarded K results

The scratch binding in oracle/bypass.py perturbs a successful K result
after the real call. On every fixed argv the adapter must publish the
marked stdout, stderr and exit. A retry reserves a byte on both streams
even if the real response has an empty stream. The ordinary pass still
requires the entire original Rust answer. Separate builds skip K,
substitute Rust directly, and call K before returning Rust's answer.
The last reproduces the audit's bypass.

The private probes derive the entry names from the adapters and check
them against the reference functions. Every entry has a clean test and
a marked response, with negative controls for early return and stock
substitution after the call. A new unclassified entry fails the probe.
The compiler observer separately checks public calls in the three
partial test files. The ordinary Cargo runs use unmarked bindings.
The integration comparison records target-qualified test failures,
aborts, the test inventory, case inputs and dependent results. A matched
failing control can pass the regression check. Rung 3 requires green
suites.

## G4. Reproducing constant data

oracle/snapshots.py runs the pinned private helpers in a scratch tree.
It reconstructs the grammar, guide, card and range projections and
checks the committed bytes, counts and origins. A separate scratch
probe replaced one byte table in each of the four files. Regeneration
restored all four and the ordinary comparison verified them. The dependency
inventory separately checks the digest of oracle/declarations.rs
output and twelve ordered key lists. The dependency catalogue still
needs manual review when declarations change. The K sources contain
the tables. Neither joining nor building K reads Rust. The [build
instructions](README.md) include the offline regeneration command.

## G5. Fresh mutation evidence

Removed the inherited one-fault records. The 21 files received 675
changes on compiler 3214567e. The general replay rejected 657 and
the counter test below rejected one more. The table explains the
17 equivalent changes plus M10 from the audit. No trial timed out.

oracle/mutate.py runs kmutate with a maximum of 40 faults per file. The unchanged
copy must build and pass first. Each trial compiles the copied implementation to Wasm,
runs helper checks and compares the command output with the original
3,233 committed vectors. The separate compiler entry uses the shared
imports and producer cases. The full differential replay includes the
68 additional commands and the two explicit G1 faults.

Each trial digest includes the compiler version and source hash,
implementation, vendored files, test program, trial scripts and input
vectors. Scratch reuse requires the matching digest. An unclassified
survivor or timeout fails collection. Targeted tests under
oracle/mutation cover exposed guards. [The survivor table](mutation-survivors.tsv)
explains each equivalent change. Sampling leaves other changes untested.

One Wasm trial removed the u32 overflow check on an intermediate
stream offset. A second test, oracle/limits.py, starts the actual
command counters near the limit in a scratch build. It checks the
last representable offset and refuses both removal of that guard and
removal of the final size check. The evidence keeps the original Wasm
result and names the focused test that rejects it.

## Remaining Rust work

The documentation replay now also compares the assembled navigation
app and three routes against the original helper. It exercises the
pinned guide format. Rust still supplies the real compiler producers,
runner and host operations needed for the full test assertions.
[BLOCKERS.md](BLOCKERS.md) identifies the remaining work per file.
