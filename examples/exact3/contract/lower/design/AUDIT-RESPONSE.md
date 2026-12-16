# Response to the design audit at 03cc742837

The audited group was the version at 20a8bbf59e. The current group
includes the File and view work through cc229c4bb5, the numerical
checks in a54c6316a8 and the harness changes in c8ac16041d and c313c7b43d.
All six files remain partial. Only theme.rs has integrated credit.
See [coverage.csv](coverage.csv) for the Rust work left in each file.

## F-1. Integration build

The audited join staged FormaText twice after params started including
the shared design job. The current [join](oracle/join_design.py)
selects the motion policy and six required base helpers from params.
It imports the published Forma module once. The standalone scan
sibling qualifies its reference to the design policy in scratch.
The combined build keeps the original names. The 555-source aggregate
library built and the 18-module standalone library verified. A separate
K-only run succeeded with RUST_TREE, EXACT3_BASE, KPORT and LANE_ROOT
unset. Neither build generates K from Rust.

## F-2 and F-3. Mutation evidence

The previous summary counted cached samples as fresh refusals and
gave parser errors test credit. Those counts are superseded. The new
package overflow test in the common boundary suite changed every
file's selected tests. All 17 files were sampled again with kmutate,
seed 1121, four changes per file. Each trial runs in the tool's copy.
A complete version 2 test report must identify a failed test for a
refusal. A compiler rejection has zero executed tests. A timeout,
missing report or invalidated entry stops the check.

The new [records](oracle/mutations.json) identify 66 test refusals and
two compiler rejections. The invalid range changes in the old bind
sample have no credit. The new bind sample has four test failures.
The range changes at scheme line 56 and forest line 27 are compiler
rejections. Sample reuse checks the compiler pin, joined source,
imported module bytes, trial runner, file, selected vectors and tests.
The output says whether sampling ran. Use `./check.sh mutate scheme.lsrk`
to force a new sample.

The [live check](oracle/challenge.py) rebuilds one failing witness
for **every** compiled sample on every full run. It verifies the hash
of each altered suite, isolates the mutated function and its callers
and requires the exact failed test set. It also runs m1, m2 and m9.
The two unrelated schema tests must pass. A missing failure, compiler
error or extra failure fails the check. This remains a sample of
possible changes.

## F-4. Surviving mutations

| Edit | New check |
|---|---|
| m1, opacity cutoff lowered to 0.99 | test_cl_design_opacity_edge uses the f64 at 1 − 1e−9 and its two neighbors. The first accepted mode changes at equality. |
| m2, omit the folded role | test_cl_design_folded_role distinguishes the declared and folded keys of a fixed package token. Only the folded key reaches an app alias. Adding a condition breaks that edge. |
| m9, checked arithmetic in the wrapping path | test_cl_design_package_wrap reaches u32::MAX, both sides of the first addition overflow and both sides of multiplication overflow. |
| m4, saturate at 2^32 | The observable result is equivalent. See [mutation-survivors.tsv](mutation-survivors.tsv). |

The first replay with the audit edits failed exactly the three new
tests. The m9 failure was an overflow trap. The baseline and the live
mutant check run on optimized native, ASan/UBSan and Pilot.

The audit also distinguished debug and release behavior. K now takes
the actual overflow mode and reports the two panic kinds to Rust.
The [mode comparison](oracle/overflow.py) builds the unmodified
banded body and the adapter with both compiler switches set
independently. All 224 comparisons matched, including 40 panics
in each checked mode. The function is pure. There is no mutable
state to restore after a panic.

## F-5. Adapter controls

The old gate only established reachability. The new check runs
the clean public, private and lower regression consumers first.
It then derives the entry list from the generated bindings and
runs each consumer twice per entry, once with an early return
and once with the answer replaced after K runs. The marker proves
only that the fault fired. Each control needs a differing answer
or a failing Rust test. A timeout or missing marker is a harness
error. The number_tokens replacement returns false, as in the
review. Its witness is in the private harvest.

The stock regression suite exercises the two declaration decisions
and catches skipping the File reader. The first full run rejected
our negative control for cl_theme_document. Replacing its return
with zero left the correct count for the stock external designs.
The private inline fixture catches both skipping the reader and
replacing its result (answer 133). The stock skip check remains. A new test checks a length in the emitted Plan.
Another reads two uses of the same color through Read::of_lite and
checks the first span under both strictness settings. They caught
gaps in the initial choice of consumers. A bound scan returns slot
zero in the live adapter, so the replacement uses slot one.

## F-6. Provenance and vendor checks

The full run writes the parity invocation with `--json`, both tool
hashes, all staged import hashes, host, rustc, Lean totals and live
control outcomes. The check compares each vendored base file against
the newest published snapshot by content. All 18 matched 007.
No private base copy was needed. A scan of the port ledgers found
each of the six Rust paths exactly once.

## Reproduction

Run `./check.sh` from this directory with the tools, pins, cache,
target directory and RUST_TREE set as in [README.md](README.md).
Use `./check.sh bench` for the comparison. The local verification
used a sparse clone of the group and its dependencies at the
integration base with the fixes applied. It used the prepared
Cargo and compiler caches. The Rust reference tree was read only.

The negative controls ran against 45 exported entries. For each of
the two faults, 23 consumers returned a different answer and 22
failed a Rust test. The extra stock document skip failed a Rust
test as well. These results establish dependence on particular
answers, without claiming that all fields or branches are consumed.
The fixed private vectors and seeded scalar grammar cover only the
parts recorded in the ledger. Typed parsing, cross-call generations
and a full integrated performance comparison remain open.
