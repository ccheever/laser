# Data group progress

All nine assigned paths (3,547 Rust lines) reached differential replay.
The two completed source rows cover 145 lines. One partial source covers
1,495 lines. Six replayed test paths cover 1,907 lines. Rungs 0, 1, 3
and 4 have no highest-rung rows. Native integration with the authority
changes passed 287 engine tests and 41 worker tests. The extended
replay and the added core-data header operations are under verification.

Contract compilation and three oracle failures also occur on stock.
The data session has no joined K provider for the typed settlement and
clock callbacks. See BLOCKERS.md. Next verify the header integration and
record the final sample baseline.
