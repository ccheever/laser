## For the lead

No shared declaration changes. The term group lists its production
order in sources.txt. It now starts with two vendored base files,
vendor/base/libm/integral.lsrk and vendor/base/libm/remainder.lsrk.
Both equal base snapshot 007 byte for byte, and check.sh verifies this
on every run. Use the shared declarations once, plus the four Plan
modules listed for term in oracle/groups.py (types, reader, code/layout
and code/decode). The standalone order is in term/oracle/join.py.

The duplicate coverage rows reported earlier are gone. After merging
origin/port/exact3, the lead's coverage.csv lists no termination path,
so term/coverage.csv holds the only row for each of the nine files (R6).

Use the projection and frame protocol in README.md. Only an admitted
plan may supply bytecode. Use seed zero. Scratch offsets are local to
one successful synchronous analysis. A capacity refusal (status 2)
leaves the frame unusable: retry with more scratch from the start, or,
for warnings, from a copy of the published analysis. The group's
independent results are in evidence.json, copied from
CARGO_TARGET_DIR/lower_term after review.
