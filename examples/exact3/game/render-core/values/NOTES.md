# Values handoff

The eight assigned files contain 2,074 newline characters. The latest
steering requires wc -l, so coverage.csv now records those counts.

## For the lead

The parent inventory uses 2,082 values lines because it counts a terminal
empty line in each file. Update inventory.csv, GROUPS.tsv totals where
applicable and oracle/join.py's manifest counts together, or support
both conventions by validating against the Rust files. The standalone check now verifies all 128 paths against
Rust before translating the ten keys and eight values rows in scratch.
In particular, keys/coverage.csv records 32 lines for baked.rs and
inventory.csv records 33. The parent manifest still needs this handling
before aggregation. See values/oracle/check.py and audit finding C1.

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


The values unit includes only gm_select from vendor/game/math/shader_fns.lsrk.
Its body matches the game/math copy. The full file differs in gm_min,
gm_max and shader text handling. Review the provider for other groups
that import those functions. No values base file was stale.
