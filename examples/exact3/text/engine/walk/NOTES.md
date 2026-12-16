## For the lead

The aggregate ABI join in oracle/assemble.py includes shared/flow.lsrk
but omits shared/visitor.lsrk. Please add the visitor fragment alongside
flow in integrated() so that the portable binding can call te_visit_line.
Keep the existing all-seams join in oracle/groups.py unchanged.

Line counts in coverage.csv follow oracle/groups.py inventory, which counts
the trailing empty split field. The two physical counts are 751 and 644.

At the current integration pin, groups.inventory() raises
`AssertionError: .../text/engine/src/bidi.rs`. Three rows in
bidi/coverage.csv use physical counts 1014, 171 and 697. The inventory
uses split("\n") and expects 1015, 172 and 698. Reconcile those counts or
change the counting rule consistently for all groups. This lane leaves
the other groups' ledgers untouched. Independent of inventory, both the
portable ABI and the combined arena join passed Lean here.

The public Rust tests call both block APIs and the solver. The two
next-line constructors are also exercised in the walk group's driver
probe. If adding those entries to the combined native witness list,
include that probe first. All ten are required by walk/oracle/faults.py.
