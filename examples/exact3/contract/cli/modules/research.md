# Module expansion study

The first comparison used 72 pairs including the bounded-list fixture,
all eight tags, reordered enum members, identical unsupported forms and
seeded wrappers. All three builds agreed with Rust. Refusing list and
option descent broke 12 comparisons. Lean approved 35 sites and kept
36 checks. The store uses stable row IDs and two allocation cursors
so growth does not change references. The first comparison only reads
preconstructed rows. The adapter still owns translation from Rust.
