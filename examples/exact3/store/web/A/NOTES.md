## For the lead

The assignment names the six paths already present in A. The existing
aggregate inventory counts a trailing empty line in each file (1,526
entries). The brief uses 1,520 physical lines. Preserve the aggregate
convention in coverage.csv so the crate-wide inventory continues to work.
No shared type change requested.

Use the group-local `./check.sh` to reproduce the adapter results. The
group's evidence covers the frozen prefix plus A. The parent
`oracle/group.py` writes to the same evidence path and uses the full
crate hash and parent adapter. Preserve A's results separately if that
job is run. The whole parent join also passed a standalone type check.

For the joined scratch adapter, apply `adapt_format(src)` and
`adapt_native(src)` from `A/oracle/adapter/install.py` after the shared
`change_format` and `change_native`. Keep the group H observation
forwarders but skip the old format-specific substitutions. The two A
functions replace those checksum paths. No extra shared type, dependency
or change to a Rust test is needed. The exports use the sw_a_ prefix.

The CPU primitive and thread-local meter limitations are in the lane
BLOCKERS.md. Costs, missed observations and remaining host work are
also recorded in [research.md](research.md).
