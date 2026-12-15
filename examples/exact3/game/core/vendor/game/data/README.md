Unmodified exact-game-data snapshot from Laser port/exact3
ede7efbc8fc1d0a9eb7586fef93d7287c5e04a85. Join text.lsrk then
digest.lsrk once. Core calls gd_utf8 and gd_fnv1a. These files are
dependency code and do not count as game/core coverage.

traverse.lsrk is the unchanged gd_traverse function and its
comment from game/data/shape.lsrk at 8bb64ec04abfaa48d08b422e5ad4b68623fa99ac.
Join it through base/data.join after Delivery's shape helpers.
The Game Data wire fixture needs the caller-provided traversal
stack. Keep Delivery's existing fixed-depth gd_skip entry point.

## Current production graph

The production base/join and roll replay select current/text.lsrk and
current/digest.lsrk from Game Data at 549c1a092f. Both files are
byte-identical to the provider. current/sip.lsrk is the complete
GDSip definition from the same types.lsrk. The text module needs
four Base functions. current/primitives.lsrk holds their unchanged
definitions for the single-file joins. vendor/base has the full
sources at snapshot 007. oracle/providers.py checks the full files,
the four definitions, Game Data and its record before every build.

The earlier text.lsrk and digest.lsrk at the top level remain for
independent consumers that include those paths directly. Groups
using base/join already receive the refreshed graph. Do not mix
the two preludes within one program.
