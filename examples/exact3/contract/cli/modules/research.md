# Module expansion study

The first comparison used 72 pairs including the bounded-list fixture,
all eight tags, reordered enum members, identical unsupported forms and
seeded wrappers. All three builds agreed with Rust. Refusing list and
option descent broke 12 comparisons. Lean approved 35 sites and kept
36 checks. The store uses stable row IDs and two allocation cursors
so growth does not change references. The first comparison only reads
preconstructed rows. The adapter still owns translation from Rust.

Schema generation uses an explicit stack and a separate active path.
A sibling may reuse a completed shape. The 133-vector run included
unknown names, Unicode enum values, optional fields, nested arrays,
cycles and all type display branches. The schema and display mutations
were refused. This comparison does not yet exercise tool input metadata
or the option rewrite. Snapshot 006 supplies JSON, numbers and text.
The syntax lexer supplies debug character escaping. The join selects
whole referenced declarations from unchanged copies.
