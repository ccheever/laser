# Editing study

## Receipt and replacement

At the first checkpoint 2,225 Rust vectors passed in 20 batches per arm,
including the capacity and overflow checks. The recorded inputs use little
endian u32 counts followed by that many words. Tests in oracle/reflow.rs
exercise ParagraphState::apply with seed 29. The supported byte input is
a validated Rust str. The constructor and provider supply those loans.
K checks byte edges, sizes and copies the candidate before publication.

[Initial samples](initial-bench.json) time release test processes after
warmup. The same 500 and 4,000 append test observed a maximum retained
window of 29 scalars and 2,500 and 20,000 inserted scalars. Wall times
overlap. The identical RSS high water marks may reflect the Python
launcher. Neither result establishes parity. K replacement copies all
bytes even for a short append while Rust String can reuse capacity.

## Styled source

The source session uses the lead's TeSourcePiece, first-deepest split
and atomic arenas. It holds ordered rows in two banks. Swapping the
active bank publishes a staged replacement. Popping the other bank
retains its allocation for retry. Marker definitions are immutable,
shared across generations and released with the document. The Rust
adapter retains VerticalAlign values by ID and supplies Items as the
destination. Text arrives as a separate borrow. A source comparison
with eq_at needs an equal-length guard because the operation compares
a prefix and can trap past the end.

The private probes record real constructor classifications, ordered
window calls before Items coalesces them, and splice rows including
style and marker identity. Extra tests cover malformed loans, arena
refusal and payload fields. The earlier helper's tag 3 means a generic
marker in the fixture. The test decoder maps it to Tab. In production
3 always denotes derived EmptyInline.

## Restart profile

The native profile retains per-core flow columns, scalars, levels,
run ranges, source clusters, break rows and checkpoint indices. K
searches the columns and expands the selected side to a joining run
and then a grapheme boundary. The accepted restart returns IDs into
the immutable provider, including a common box ancestor. The provider
answers CachedRun::safe_at. Nine stock paragraphs check both edges of
each input character boundary and the restart at each flattened
character. They include collapsed spaces, RTL, combining sequences,
ZWJ, regional indicators and plaintext. Profile projection is extra
work until the providers can lend their own columns.

## Reflow and publication

The edit cache stores line positions, local offsets and restart keys.
Before an edit the session finds the last safe line before the change.
It advances the limit past missing restarts, charges each preparation
window, and tests a matching suffix against the saved bidi state, both
break histories, neighboring levels, script, stack and exclusion height.
The provider holds a typed seed view. K interns three-word break states.
The caller identifies equal stacks using the original VerticalAlign
comparison. It never uses an approximate hash.

An initial hold protects the current preparation until settle. Each
line acquires a hold before insertion. Retry drops that window's holds.
Publication stages suffix positions, reserves displaced-core retirement
space, transfers retained loans, then emits final-drop IDs. The native
session retains closed lease slots and interned states for its lifetime.
This costs memory on long streams. No retired core is reused by ID.

Thirty observations record stock Rust entry spans, old anchors, emitted
line boundaries, repeated limits, convergence and metric counts. These
are observed at the decisions in a scratch copy. The unchanged tests
are separately linked with stock and integrated crates. The dependent
also provides a real search function in eighteen extra transactions.
Those compare public text, epoch, errors, counters and complete line
debug output for both wrap policies, changing exclusions and revisions.

The provider boundary remains substantial. Rust drives synchronous
Prepared and LineJob requests and holds typed projections, shape and
exclusion callbacks, line arrays and stack handles. This is a partial
port of edit.rs. All four inline cases also run one at a time through
the combined engine, since only one case calls ParagraphState.
