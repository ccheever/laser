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
