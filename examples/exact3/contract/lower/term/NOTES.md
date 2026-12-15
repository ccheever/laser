## For the lead

No shared declaration changes. The term group supplies its production
order in sources.txt. Use the shared declarations once and the four Plan
modules listed for term in oracle/groups.py (types, reader, code/layout
and code/decode). I removed the former relative paths in term/base.txt
because the lead supplies this prefix. Standalone order stays in
term/oracle/join.py. At 9a723f226 the default assembly includes all 13
term files once. The earlier missing symbols and Plan duplication are
resolved.

Please remove the nine rows in the lead's coverage.csv whose first
columns match term/coverage.csv. They are the eight paths at
src/termination.rs and src/termination/*.rs plus
tests/llp1254_termination_remedy.rs. The lead table still has older
statuses and counts the trailing newline as an extra segment. The group
table uses wc -l, totalling 3,689 lines. WORKAROUNDS R6 requires one
row per Rust path. The group owns its table only.

Use the projection and frame protocol in README.md. Only an admitted
plan may supply bytecode. Use seed zero. Scratch offsets are local to
one successful synchronous analysis. For the group's independent results
see evidence.json, copied from CARGO_TARGET_DIR/lower_term after review.
