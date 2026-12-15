## For the lead

No shared declaration changes. The group supplies production order in
sources.txt. Use the shared declarations once and the four Plan modules
in oracle/groups.py vendor_deps for term (types, reader, code/layout and
code/decode). At 57ddbe47c I removed the former relative paths from
term/base.txt because they now cause a second inclusion. The standalone
order stays in term/oracle/join.py.

Two cross-group issues remain in that integration commit.

* Remove from the lead's coverage.csv the nine rows whose first columns
  match term/coverage.csv. They are the eight paths at src/termination.rs
  and src/termination/*.rs plus tests/llp1254_termination_remedy.rs. The
  lead table still has the older statuses and counts each newline-split
  segment including the terminal empty segment. The group table uses
  wc -l. Total 3,689 lines. The audit requires a single row per Rust path.
* After dropping the duplicate term prefix, the default groups.assemble()
  raises `ValueError: assets/vendor/plan/types.lsrk: duplicate PLAN_NONE`
  from vendor/plan/types.lsrk. The assets manifest includes its own
  Plan, number and other vendored files. Resolve these dependencies once
  for the aggregate while retaining each standalone build. The earlier
  missing symbols are supplied by the lead now.

Use the projection and frame protocol in README.md. Only an admitted
plan may supply bytecode. Use seed zero. Scratch offsets are local to
one successful synchronous analysis.
