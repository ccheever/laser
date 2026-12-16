## For the lead

The runtime_cases assignment contains only fixtures. The ledger counts
3,955 physical lines in nine files. GROUPS.tsv counts the nine final
empty lines as well. All 72 cases contribute source vectors. The two
support rows refer to the same cases and add no tests.

No shared schema change is needed. The driver group currently has only
coverage.csv. Replace the private cli_runtime_compile text stage query
with the driver's cli_compile once available. It currently imports
CliCompileCall and cli_compile_begin/resume from shared/compile_call.lsrk.
Full execution still needs compile_path, compile_path_all, mapped and
selection capture, testing::compile_snapshot, analysis, lowering, boot,
layout, session and action evaluation.

Run ./check.sh from this directory. The scratch joins in oracle/providers.py
use the shared types and producer files directly. All generated test names
start with test_cli_runtime_cases_. Do not concatenate the vendored
dependencies with another group's copies. The public lookup and scene
queries use only fixed width scalars and borrowed slices. Their scratch
and results expire at the end of the case.

Rung 3 remains blocked. See BLOCKERS.md for the stock suite and REPORT.md
for the differential and integration results.

The audit requires a read-only source checkout. The fresh evidence
path is `$CARGO_TARGET_DIR/runtime-cases/evidence.json`. When collecting
this group, read that file in oracle/groups.py. Its current mtime
check on the committed copy would report “no new evidence”. The group
check preserves that copy. The three route invariants in the historical
silent-results report are under the shared vendor/route directory,
outside this group's sources and joins.
