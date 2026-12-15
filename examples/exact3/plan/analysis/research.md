# Plan analysis research

The page export uses exact-plan's PlanPage and bit normalization unchanged.
The caller lends the word and retains storage. The scalar projection has
no heap allocation on either side, one u32 input and one boolean output.
The K ABI also carries a status. In the first eleven alternating million-call
samples (oracle/bench.csv), median Rust took 537456 ns and K 1599278 ns.
K includes an out-of-line ABI call where optimized Rust can inline. The
measurements are a baseline on a shared host, with no speed or replacement
claim. The paired checksums matched. No RSS or compiler stack attribution.

The oracle includes the crate's inline page inputs plus seeded words and
invalid names. The retry convention discards all output beyond the returned
prefix. No user state survives between calls. The page comparison covered
6570 vectors in each build and Wasm, with five refused mutations.

Vendor contains unedited plan sources, num, js/value and base snapshot 002.
The frozen Plan types contain nested records and booleans. A scratch join
keeps one declaration and lets helpers accept records within a module.

Viewport uses base_display for Rust-style lengths, checks grid capacity
before publication and treats validation of a fold separately from a
viewport. All 1431 cases matched on four builds. Nine mutations changed
observable results. The output sizes assume the portable u32 limit.

Device uses a static table of 35 rows with parallel indexes for policy,
needs, conflicts and narrowing. The byte-for-byte oracle checks every
platform column. Parsing stores at most three words per device, with
purpose spans into the input. All 815 cases matched. Lean needed a
separate line consumer. Invalid specifications discard the whole grant set.

Delivery has a separate development link for replay. The ordinary link
returns production authority for every tag. Base JSON validates complete
metadata. The permissive extractor scans immediate members even when later
data are truncated. A Wasm case starting with a quoted fragment exposed
an absent-member bug, fixed by checking the occurrence count before
unquoting. All 417 vectors then matched, with nine mutations rejected.

Plan scans use a read-only column projection. The local plan.lsrk supplies
instruction lengths, first operands, string offsets, alias traversal and
table indexing missing from the snapshot. It assumes validated row links
and acyclic ancestry. The dependency union can ascend from each candidate
instead of revisiting all rows for each enclosing node. Sorted insertion
and string scans remain linear. No large-plan timing claim. The local
value reader in lib.lsrk canonicalizes boolean bytes, validates UTF-8,
depth and counts and discards malformed placeholders. The data seam
has no local port, so the 16 MiB host work limit and status tags are
local. The 49 scan and 231 value cases include invalid code, alias and
cycle boundaries and declaration failures, with nine mutations each.

Tools receives already constructed Shape and serde_json::Value nodes as
typed bytes. The local adapter passes through field iteration order and
numeric kinds. K selects the first diagnostic and renders mismatched JSON,
using base quote and number routines. The existing js/value port supplies
no matching Shape and serde_json node interface. The six inline inputs and
15 additional cases passed, with five refused mutations.

Surface record decoding uses a local iterative JSON reader because this
API exposes byte offsets and custom errors for malformed strings, keys
and numbers. It uses exact-num's num_read_decimal and a temporary tape
of eight u32 words per node, decoded text and 33 shape frames. Matching
89 cases includes duplicate escaped keys, surrogate pairs, list maxima,
missing records and published host fields. Nine seeded faults failed.
The vectors exercise the size message without embedding a 16 MiB literal.

Viewport reads use operand offsets into the immutable bytecode and a
two-ended stack for temporaries and locals. K counts equal Code pairs,
marks reachable derives and subtracts paired action and argument uses.
The adapter passes each_code as a complete field projection. The key
uses exact-num's ShortestDebug for whole sizes. The 35 scan and 483
projection cases passed, with 14 rejected mutations including a two-hop
derive. Comparison and media order are observable.
