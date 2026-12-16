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

The A adapter uses sw_a_open_slots for the selected root, layout and
meter. It uses sw_a_stream, sw_a_register and sw_a_window for both
checksum polynomials. Entry decoding needs the total length as u64
alongside a header and key loan. Keep the 16 KiB mutable table loan
for the lifetime of a Wide. No other owner retains these loans.
The three reproductions under A/repro are intentionally outside the
join. The per-entry probes, overflow comparisons and mutation records
run in the group check.

Use the installed A writer projection for layout_slot_bytes. The shared
layout_loan prefix still has 27 words plus five per file. For a write,
append one u64 from layout.list.root.is_some() as write_layout_loan
does in A/oracle/adapter/write_layout.rs. The presence word is required
to distinguish a root in file zero from no root. The shared reader
projection stays unchanged. Its format cannot contain a file-zero list
root. A's adapt_native installs this conversion in the scratch adapter.
No change to the shared K types or on-disk bytes is needed.
