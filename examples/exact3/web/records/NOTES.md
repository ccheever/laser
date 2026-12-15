## For the lead

The three requested entry points are web_usage, web_why and
web_build_record_why. All are synchronous writers. The query functions
need one u32 status slot (0 success, 5 refusal). A negative length takes
precedence. Bytes from a rejected write are scratch.

The group check currently joins the reachable vendor declarations from
base 006, cli/op, session/host and diag. Coalesce them once in the
combined scratch unit as in oracle/join.py. Use a single copy of WebSpan
from types.lsrk. No change to a shared declaration is needed.

Publication still needs a source-map and selection-program handle with
a generation shared by contract, styles, modes and expression lowering.
The local site projection accepts candidate locations and the expression
emitter accepts already lowered byte spans. Do not retain Rust references
in a publication row. The site, receipt and diagnostics overlay is a test
of the call boundary. Keep the shipping Rust implementations.

The order file stages whole base modules except digest.
linked/private.lsrk imports WebSpan, WebRequest and WebCompletion and
selects the private SHA-256 helpers. The lead supplies the other
helpers from oracle/owners.py. Listing them here too caused a duplicate
dg_boundary after merging 74a884c05. Run python3 -B oracle/join.py in
this group to regenerate the list and the private declarations.

The 40-group assembly at 74a884c05 stops with
`modes/vendor/modes_join.lsrk: duplicate num_byte also defined in styles/support/printer.lsrk`.
It reproduces with records omitted. The earlier sanitize import
conflict is gone.

Records needs a generation-bound selection program, a Code range and a
WebScope to get both the lowered value and the ordered selection reads.
The current expressions subset accepts prepared facts only. For the
pages dependency, supply the URL continuity decision from the same
plan generation, old URLs and candidate URLs before starting the timer.
Both are existing Rust calls in the overlay. No new layout is requested.
