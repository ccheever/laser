# Render integration

The lead's [oracle](../oracle) is the source of truth for the Rust adapter,
inline and generated cases and mutation sweep. The group compares the
stock and adapted suites by target, name and outcome.
The group runs extra formatter and editor inputs separately so it can use
the same artifacts without changing the four-export production Wasm join.

## For the lead

No shared type changes requested. Use physical line counts for this group.
The aggregate inventory accepts both final-newline conventions.

The new [native pager](wide.lsrk) is linked by this group's
[staging driver](oracle/stage.py). To adopt it in the aggregate adapter,
select the two files from `render/oracle/adapter` for the render group,
add `wide` to its static library list and re-export `cli_wide_quote`,
`cli_wide_cap` and `cli_wide_diff` from the generated `abi/wide.rs`.
The group check already supplies the archive and ABI in the common work
directory. Reuse the driver's supplemental quote inputs and
`render/oracle/mutations.tsv` if running the lead replay independently.
The group has left the lead-owned aggregate installer unchanged.

Use `render/check.sh` for the paged integration comparison. The standalone
lead installer still picks the single-loan adapter until it takes those
changes. No shared record or production Wasm export changes are needed.
