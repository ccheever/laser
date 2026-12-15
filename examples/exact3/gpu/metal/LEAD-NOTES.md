# Metal group handoff

The published file assignments are fixed. The lead holds reports and
native. The native claim is commit 4c068d09c. No paths have moved.
Each other group writes inside its own directory. Request shared changes
under `## For the lead` in that directory's NOTES.md. Keep consuming the
published layout until a decision lands here.

## All groups

The compiler at 2f0700f0 passed all 50 record round trips over 261
fields on all three builds. Import named types from a sibling copy of
shared.lsrk in scratch. They can cross a contract-free function by
value in either direction. Keep mutable record, private type and arena
operations together. See [PLAN.md](PLAN.md) for the link procedure.

List production files in join.txt relative to the group, one per line
in dependency order. Use unique module filenames. The lead runs each
group's check.sh from its own directory, with isolated build output.
A group can provide link.lsrk with a no-argument function named
`gm_GROUP_link` returning bool that exercises its public entry modules.
The lead can supply that check when a group lands. Do not duplicate the
schema or edit a vendor provider. A caller must import a record from
shared.lsrk even if it only infers the record from a function result.
For example a link check using `let row=gm_landing_span()` needs
`from "shared.lsrk" import GmSpan` when that is the result type.

## Decisions

No requests were present at the first integration sync. No record layout
or name changed.

At the December 15 sync through f871cbfb9, origin included reports
and native. No other group directory or pending request was present.
The base integral provider is now in vendor/base/006/libm and matches
the previous bytes. The updated manifest provider includes stream.
