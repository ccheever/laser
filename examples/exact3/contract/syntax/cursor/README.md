# Parser cursor and lossless CST

The cursor owns token movement and raw-event publication. See the parent
PLAN.md for signatures. A parser borrows the initialized token prefix,
including EOF, and a decoded byte buffer. Discarded branches use private
side-table loans. Restore the saved counters on every return while
retaining token progress and the CST event sink. An expect failure
preserves the current token position.

The green tree builder accepts source bytes, a complete five-word raw
token stream and completed four-word parser events. K checks the source
partition, adds delimiter groups, sorts intervals with stable ties, removes
redundant neighbors, skips crossings and publishes preorder nodes.
For R raw tokens and E input events, loan R stack words, 6(R+E) order
words and 9(R+E+1) output words. On failure discard unpublished rows
and retry with larger loans. Drop the whole tree by releasing the loans.

Each node has nine words in the following order.

| Offset | Value |
|---|---|
| 0 | SyntaxKind ordinal |
| 1, 2 | First and past-last raw token indices |
| 3, 4 | First and past-last source offsets |
| 5 | Parent index or CS_NONE at the root |
| 6 | Zero-based node ordinal within the parent |
| 7 | First row following the subtree |
| 8 | Number of immediate node children |

Uncovered raw intervals are the token children. Paths are generated on
demand in K, starting at root. A source range reconstructs exact text
without copying all the descendants. Offset searches include both
endpoints, favoring the first sibling at a shared boundary.

Run ./check.sh with the same environment as the parent. The private
event projection in oracle/expose.rs is compiled only in scratch.
The original Rust crate independently produces expected public CSTs.
The parser still produces the grammar events and the result of parsing
a slipped source. The adapter replaces the interval builder and uses
K for paths and token projection. It reconstructs Rust values for the
original clients. The remaining parser methods have only partial coverage.

The lazy line index is a loan of start/end byte pairs that excludes
CRLF and a trailing empty line. p.lines is zero until a complete index
is available. A number returns a source range. Method edits have
three words per change, the token ID for both end spans and the start
and end offsets in a replacement buffer. The parser advances to just
after the closing parenthesis before it asks for a repair plan. Retry
a refused plan without consuming more tokens. Only a zero status
publishes the prefix. The private Rust oracle helpers are projections
appended to parser.rs and migrate.rs in the capture copy only.
