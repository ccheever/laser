## For the lead

Keep the shared record layouts. The text check keeps the lead's build mode,
unit.rs and libapple_text.a contract. No shared type change requested.

## Design context

LLP 0041#decision and LLP 0041.004#one-decision-before-verification cover
evidence scope and portable widths. LLP 0037#can-the-writer-describe-its-result
motivates comparing the bytes and offsets as well as returned counts.

The native handoff now also includes libstyled.a, libbucket.a and
libappletexttier.a through APPLE_LIBRARIES. The three extra bindings are
installed in scratch by oracle/unit.py. The lead still loads unit.rs and
libapple_text.a. The group check force-loads all four archives.

The session and revision APIs retain their shared owners. This group
receives the host's measured text, prepared lines and resolved engine at
the existing call points. It creates no duplicate session or revision
table. The adapter uses the real Apple provider for the callback pointer
and the shaper. The typed provider gaps in ../NEEDS.md still apply.
