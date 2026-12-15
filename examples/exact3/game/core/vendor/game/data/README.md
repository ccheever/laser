Unmodified exact-game-data snapshot from Laser port/exact3
ede7efbc8fc1d0a9eb7586fef93d7287c5e04a85. Join text.lsrk then
digest.lsrk once. Core calls gd_utf8 and gd_fnv1a. These files are
dependency code and do not count as game/core coverage.

traverse.lsrk is the unchanged gd_traverse function and its
comment from game/data/shape.lsrk at 8bb64ec04abfaa48d08b422e5ad4b68623fa99ac.
Join it through base/data.join after Delivery's shape helpers.
The Game Data wire fixture needs the caller-provided traversal
stack. Keep Delivery's existing fixed-depth gd_skip entry point.
