## For the lead

### Published parameter table

Generation imports CliAppParams and CliShownIndex from shared.lsrk and
CliAppParamEntry with cli_app_params_set and cli_app_params_find from
shared/app_params.lsrk. The lookup now owns both missing-design decisions.
The remaining dependency is a loader returning the path ID, status
0 through 3 and live IDs for tokens, library, identities, files, paths,
packages and package roots, plus the inline bit. Reserve 0 for empty
lists. The Rust params_of result collapses absent into empty and
unreadable into failed. We preserve those results at the host boundary.
The loader still has to expose the original statuses and make the
token and package leases available to laid, check_design and located.
The map cannot produce the checked values or vocabulary by itself.


The initial inventory counts an extra line per file. The group records wc -l
as in BRIEF.md (3,830 total). The binary declares these modules privately.
No change to shared.lsrk requested.

The join order is in order. Stage imports first. oracle/deps.py prepares
K siblings from vendor alongside base 006. A unified build can reuse
forma_is_name and cl_var_tokens_whole_var. CliFeWinner is public within the group.
The CLI run functions currently implement argv selection only. Each
receives a private packet and a four-element u32 loan, returning 0 for
success, 1 for gen help and 2 for usage. Please arrange request slots for
design discovery, params, compile, admission with overlay, and isolated
import plus completion handles for the design, Folding, and Import rows
when those providers are available. There is no change to shared.lsrk.
Do not wire the argument phase as the whole command.

## Update 6

The run functions remain the argv phase. Add cascade_rows.lsrk as a
sibling to the join and import CliFeWinner and cli_fe_consider from it.
The spelling and exchange siblings come from vendor/forma through
oracle/deps.py. css_read is now K all the way from the raw stylesheet.
For N bytes, lend N+1 initialized words for lines, marks and declarations
each and 4(N+1) for deep reports. The arrays must be disjoint. A short
loan returns -1, and no prefix is published.

The new cli_fe_selected entry consumes a checked folding before export
filtering. cli_fe_sources takes alternating name and text. cli_fe_commit
returns the next baseline action, and cli_fe_evict returns the removal
IDs. These are private interfaces pending the whole command handoff.
See repro/check.py for unavailable producers. No shared schema change
requested. The TypeScript fixture harness builds the sibling emitter in
isolation. Do not join a second copy with the lead's emitter.
