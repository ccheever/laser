## For the lead

Use join.txt unchanged with the frozen schema. At aa1a78cb3 the sites
projection provides only sc_node and sc_computed and explicitly expects
SC_NONE and sc_flag from native. Both are now supplied by native's
vendor/native0.lsrk. The old paths vendor/join0.lsrk and vendor/join1.lsrk
are retired. The special case in oracle/combined.py for the former path
can be removed. It expects two matches in sites, which now has neither.
The standalone projection check also covers the new filenames.

At that revision the shared join next stops with

    ValueError: base_Decimal defined in both vendor/base/004/fields.lsrk and links/vendor/base/004/fields.lsrk

Both groups now supply their own providers in join.txt. In shared
oracle/combined.py remove the two consecutive blocks starting at
`if "display" in landed` and `if "links" in landed` inside joined().
Keep the following base text block. Links includes fields and number,
including base_float. Display includes layout and radix. With only
these two blocks removed in a scratch copy, the ten-group source passed
`laser check` on 2f0700f0 with zero diagnostics and 2,021 of 7,060
checks deleted. This was a source check. No owner link is claimed.

The executable collision was fixed in 62b976780. The full command now
compares the two default suites and preserves a failure in the stock
census. The group CSV contains only the two assigned rows. The parent
copy at aa1a78cb3 still reports both as partial at rung 1. Please sync
the aggregate from this group's CSV. To follow WORKAROUNDS.md R6, keep
the generated aggregate separate from the per-owner coverage.csv files
so a recursive coverage scan counts each source only once.
