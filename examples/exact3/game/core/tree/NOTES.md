# Tree handoff

The interface follows the [core index](../README.md). Entity words use
index in the low half and generation in the high half. All ones represents
absence. Tree owns no retained address. Test drivers lend component values.

## For the lead

No shared declaration changes requested.

Tree currently includes a local affine provider named gc_tree_* on top
of pose/math.lsrk. Replace it with pose's frame interface once available.
Tree uses the vendored GDTree declaration and index operations. Include
these only once if a second group needs the same game/data routines.
