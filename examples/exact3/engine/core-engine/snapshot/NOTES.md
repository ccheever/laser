## For the lead

Please remove the five engine/core-engine/src/style_snapshot rows from
the parent coverage.csv. WORKAROUNDS R6 assigns them solely to this
group. The parent inventory currently duplicates them as untouched and
counts one extra line per file. This group's wc -l total is 2,639.
No shared declaration changes requested.

## Integration

Use join.list with the common engine prerequisites. The lead supplies
base_validate with the same UTF-8 implementation in 002 as the one
selected from 004 in this group's standalone check. support/ selects
the JSON quote, value defaults, plan columns, viewport and evaluator
wire declarations that full upstream files would otherwise duplicate.
check.sh regenerates those fragments in memory and rejects any
difference. Evaluation symbols have a snapshot prefix because ce_lower
is already the paint group's stacking search. The probes under repro/
are dependency diagnostics and are excluded from join.list.

With the integration branch at the December 15 merge, combined.assemble
joined paint and snapshot in 36 files. Native and wasm Lean verification
both passed with 1,660 approved and 1,041 residual sites. The all-group
join assembled 72 files but failed on both targets with cutpoint failures
in ce_native_symbol, ce_native_tab_spec, ce_native_tabs,
ce_native_find_bar and ce_publish_tab_bars (479, 480, 481, 484, 485).
Please route those to the native owner.

The pinned core-link fixture fails to supply Links.clipboard. Keep the
nonzero exit of the full engine command and the stock control. See
evidence.json for the actual commands and results.
