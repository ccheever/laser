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
annotations, seeds and assertions. The parent [scaffolding table](../README.md#scaffolding)
counts the adapter, replay helpers, recorders and scripts. None earns
implementation coverage. The separate result probes check all 15 producer
responses, the span and harness output and both digest return paths.

## Calls for other groups

Use `lc_inline_tree(group, index, edit nodes, edit children, edit props,
edit text, edit sizes, edit entry)` with the parent plan's flat columns.
The result is 1 for a published case, 0 at end, -1 for a short output and
-2 for an unsupported internal tree bound. Only a positive return changes
caller storage. The three entry words form one LcCase. Nodes start at
index zero. Sizes count node rows, child IDs, property rows, value rows and
bytes. These cases have no compound values. Name bytes precede node text.
The current maximum is ten nodes, nine child IDs, eleven declarations and
90 bytes. Test helpers compare the complete columns, including ordinals,
against a second Rust traversal of all 1,783 cases. The test adapter
independently exercises the private signed tape.

| Group ID | Producer | Cases |
|---|---|---:|
| 0 | Inline pieces | 44 |
| 1 | Justified break spaces | 64 |
| 2 | Leading, including mixed LTR | 95 |
| 3 | Mixed RTL | 8 |
| 4 | Bidi wrap | 114 |
| 5 | Bidi pieces | 60 |
| 6 | Trailing space | 48 |
| 7 | Vertical alignment | 68 |
| 8 | Pre-wrap | 54 |
| 9 | Justification | 30 |
| 10 | Long words | 144 |
| 11 | Last space | 42 |
| 12 | Repairs | 158 |
| 13 | Paragraph edges | 646 |
| 14 | Places | 208 |
| 15 | Direct mixed LTR, included in 2 | 8 |

The host passes both page sources, the observation, the font and HTML to
`lc_inline_digest_inputs`. K chooses the paragraph page and hashed font
for paragraph-line-edges and places-at-text-edges. All other families use
the browser page and observation. The selector consumes the original
shared digest operation. Neither input pair outlives the call.

K checks the row count, matches each name and digest, decides which
comparisons to retain, and orders the diagnostic excerpts. The host
borrows HTML, parses frames through captures and invokes the existing
engine. The comparison ABI takes a three-word row cursor. Success writes
the next offset and the start and end of the frame fields. Failure leaves
it untouched. Kept-row reports use 82 words, with a count followed by the
first 20 byte ranges on each side. Byte equality still matters for rows
with identical sets. K returns a record or verify decision. File I/O and
the actual browser process remain host operations.

The job driver stores phase, remaining shaping tickets, step budget,
generation, width, advance bits and job kind in seven words. The original
registry, job handles, shaped runs, solver and release queue remain in
Rust. A delivery consumes one pending ticket. While any remain, stepping
is invalid. Completion and refusal both end the job. The omission path
checks the entire unpublished list before excluding names that already
differ without a seed. The kept output uses the original name and
difference bytes in control order.

Run `oracle/mutations.sh selector` only when that module or its vectors
change. Each trial replays the three fixed digest cases first. The fallback
runs the complete inline replay. Other modules take their own stem. The standalone oracle regenerates its
recordings in scratch and checks for byte identity. The parent command
also exercises the release packages and the debug controls through Rust.
