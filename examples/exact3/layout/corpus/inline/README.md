# Inline controls

The public boundary is listed in the parent README. This group owns
control enumeration, document construction, row pairing, digest selection,
differencing and the block-rule witnesses. The Rust tests stay in place.
Each family has a stable zero-based case index. Returning zero means end of
iteration. A negative count refuses the scratch buffer. A positive count
publishes one complete case. A new case reuses the buffer after the caller
has consumed the prior case.

The private exchange format is a signed word tape. The first three words
are used length, first node and last node, followed by the UTF-8 name as
one byte per word. Each node has depth, element, text length, property
count, text byte words and ordered tag/payload pairs. A child follows its
parent in preorder. This is a lossless adapter format for these inputs.
Tags follow the relevant subset of property kind order. The K producer
performs ordered insertion. The adapter maps tags back to the original
types. It must never sort, infer a default declaration or build a case
from an expected answer.

The browser, document and engine lanes retain ownership of their own
operations. Inline provides the case inputs and receives their outputs.
The real capture digests and seeded assertions are the oracle. Coverage
reports what has been exercised through this interface.

Run `./check.sh` for the locked recording and full replay, or
`./check.sh replay` with only the committed vectors and K toolchain.
The original 15 traversals produce 1,783 cases. The direct LTR mixed
path reuses the eight recorded outputs at the end of the leading series.
The input family and index are the only inputs to each K producer.
A packed test holds up to 12 neighboring cases. Each case checks short
and exact capacity. Each traversal checks exhaustion and the largest
possible index. Unknown families publish nothing.

The parent check overlays the 15 original producer bodies in a separate
workspace. It keeps the Rust tests, including their capture names,
annotations, seeds and assertions. The host recorder is 118 Rust lines
and the initial tree adapter is 111 Rust lines. Neither counts as K.
