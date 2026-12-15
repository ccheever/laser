# Missing producer probes

The six import files identify the first unavailable producer at a call site.
Each is deliberately just an import. The named producer belongs to another
lane. No host ABI or task-specific parameter list is assumed. To use one,
stage the named group's joined K module under the local name provider.lsrk
and run laser check on the importer. Until that group publishes a module,
run python3 repro/check.py from the group directory to inspect its current
top-level definitions. A missing definition is an integration dependency.
It does not show a language defect.

The separate arena.lsrk file demonstrates the actual LSR1005 compiler
limitation without external dependencies. A per-pass helper already avoids
it. It blocks no lines.

words.lsrk tests whether a mutable view of Arena[u32] can be lent to
the upstream CSS reader. With 335a4d45 laser check reports LSR0107.
The adapter currently lends initialized scratch words at that boundary.
