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

The full pass compared 184 cases on the three builds and Wasm, including
the original declaration test's 16 runs and dotted keyword fixture.
The replay follows all reachable projected fields including spans and
ordered diagnostic lists. The standalone shape-cycle replay compares the
entire Rust syntax file after native K, with type diagnostics still from
the compiler. Both suite runs reported 116 failures with identical names.
The runtime adapters only translate rows and carry opaque Rust subtrees.
The initial mutation sample identified missing coverage of the enum
length check and the empty private stack.

The schema input pass now runs all 40 shape-cycle examples in a separate
native replay. The full compile answers in cycles.tsv come from Rust.
The initial JSON encoding comparison agreed on 1,000,000 inputs including
219,293 invalid ones. Comparing encoded bytes for deduplication can
distinguish signed zero and repeatedly allocate the same scratch. Direct
JSON value comparison now uses a reusable stack within a scan.
