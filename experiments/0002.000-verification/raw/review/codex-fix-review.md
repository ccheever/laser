CHANGES — both original findings are resolved.

Read-only checks confirmed that the bridge and consumer reject literal indices and direct cursor use, `<9` is rejected before solving, the solver pin passes, and both arms still prove original G01–G04.

One new issue remains in `run.py:253–265`: aggregation ignores subprocess exit status and can consume old reports from a reused output directory. Executing the actual aggregation code with every recorded proof exit changed to 1 still produced `positive_goals_passed=True` and `wrong_order_detected=True`. Require successful exits and freshly produced reports for these classifications and the report-based controls.

The actual `raw/final` run has successful exits, passing classifications, and all 168 input hashes match. This finding does not invalidate that recorded run. Trust limits remain unchanged.
