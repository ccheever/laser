## For the lead

The aggregate ABI join in oracle/assemble.py includes shared/flow.lsrk
but omits shared/visitor.lsrk. Please add the visitor fragment alongside
flow in integrated() so that the portable binding can call te_visit_line.
Keep the existing all-seams join in oracle/groups.py unchanged.

Line counts in coverage.csv follow oracle/groups.py inventory, which counts
the trailing empty split field. The two physical counts are 751 and 644.
