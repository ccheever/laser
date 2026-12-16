# Values handoff

The eight assigned files contain 2,074 newline characters. The latest
steering requires wc -l, so coverage.csv now records those counts.

## For the lead

The parent inventory uses 2,082 lines because it counts a terminal
empty line in each file. Update inventory.csv, GROUPS.tsv totals where
applicable and oracle/join.py's manifest counts together, or support
both conventions by validating against the Rust files. The standalone
check compares each physical count to its source and converts only the
disposable copy of the ledger when invoking the existing join. A direct
parent manifest check still expects the old numbers.

No change to types.lsrk is needed. The frozen records refer to frame
storage. Values also accepts direct, synchronous loans of those rows.

The two unchanged base files in values/vendor/base supply the numeric
formatter. They appear in sources.order so both the group and full join
resolve the same imports. In the root audit exclude paths under
values/vendor/base/ from the executable mutation inventory. The base
lane owns their tests. Compare these files with base/snapshot as in
values/oracle/providers_check.py. The aggregate runner stages the
renderer alone and cannot see sibling snapshots there.

The per-group launch checks every values ABI call with successful-output
corruption as well as an early return. The aggregate runner replaces
the local rung 3 section during publish. Retain the local probes there
if the combined report needs these extra controls.

Merge the [equivalent edit](mutation-survivors.tsv) into the parent
survivor table when aggregating. The macro-free Place declaration and
the full catalog move looks.rs and refusal.rs out of partial. Recompute
the counts in the parent README and the affected seam rows accordingly.
