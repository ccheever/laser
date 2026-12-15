# Flex group integration

The [assignments](GROUPS.tsv) match [the plan](PLAN.md). Each group
owns its named directory. Keep your standalone oracle, local substitutes,
check, coverage rows and adapter fragment there. Keep the original Rust
tests as the reference. Use the root schema unchanged. Give the lead
your production file order and any required schema changes in NOTES.md.

Alignment and distribution in core are ready. The lead is adding geometry. Use shared.lsrk once, core/alignment.lsrk,
then core/distribution.lsrk. Drop the sibling import of shared.lsrk
when joining. For a direct native build, stage distribution.lsrk and
shared.lsrk as siblings. No vendor library is needed by these three files.

* Pass La keyword tags to fx_justify, fx_lines and fx_cross_packing.
  Provide index < count to fx_before. For fx_share_prefix use a positive
  count and include the final boundary index when needed.
* For the fast stack, initialize fx_shares and call fx_next in reverse
  order with the recorded CSS-order prefix. Install late minima and
  prior through values before ordinary line work.
* For a precharged layout step, use fx_run with credit 1 on a line or
  use fx_advance for its row at s.index and fx_boundary at s.index == n.
  These calls return 1 to continue or 2 to finish. Map 3 to saturated
  length refusal. Status 0 indicates invalid state. A trap leaves no
  usable draft or progress. For batch offers debit exactly progress.paid.
  Only fx_run accepts repeated completed polls.

The root gate currently links the two core bodies. The remaining flex groups
are absent. The upstream snapshot includes partial services. See the
dependency section in research.md for the available pieces and limits.


## Combined checks

At the first steering merge a4758abd no other group had landed and there
were no schema requests. Core now includes geometry. Layout includes
resume and frame includes both edge files. All eight open groups can
start against the frozen interface. See PLAN.md for SOURCES conventions.
The root driver runs each landed check.sh from its own group directory,
then compiles the available production sources together. Keep group
coverage.csv local to your group. Use a heading named "For the lead" in
NOTES.md for shared declaration requests.

All 30 shared records import as siblings. Native tests may import them
directly without --target. Join record-valued callers and explicit-target
builds. All schema field names and layouts are unchanged.
