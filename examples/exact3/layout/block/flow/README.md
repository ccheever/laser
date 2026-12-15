# Block children and alignment

Run `./check.sh` in this directory with the same environment as the
crate check. The group joins its dependencies from the parent, so copy
the entire block directory for a standalone check. `./check.sh replay`
uses the committed records. `./check.sh mutate` runs their Wasm comparison
without touching the Rust reference.

| Rust surface | K implementation |
|---|---|
| requests_alignment | lb_requests_alignment |
| ALIGNMENT.block, positioned, offset | lb_block_justify, lb_positioned_justify, lb_flow_offset |
| Child::new | lb_child_new |
| Child::step | lb_child_step, lb_flow_clear, lb_flow_offer, lb_flow_probe |
| Child::answer, inline_offset, reset_band | lb_flow_answer, lb_flow_inline_offset, lb_reset_band |
| Export phase | lb_flow_export, lb_flow_publish |
| Exact layout relative_offset | lb_flow_relative calls vendored la_relative_offset |

The frame lends its child slot exclusively for a turn. The private
LbFlowTurn projection flattens the shared LbChild, its referenced side
records and only the frame fields the child reads and writes. Handles
are scoped to that loan. Optional raw values have a separate presence bit.
Counts, retry number and export cursor keep all 64 bits. K selects the
next stage, makes requests for measurements and bands, and returns the
state and effects to commit. Applying a service reply re-evaluates that
same input with the reply filled in. Only the final state is installed.
K bounds band indexing to 16 additions on an ordinary probe. A taller
answer can complete the index before deciding to retry.

The Rust bridge borrows styles and fragments, transfers the exclusion
slice returned by the arena, and publishes K's changes through the existing
frame methods. Frame dispatch, the graph, baseline insertion, resume proof
and scroll store remain their owners' responsibilities. The caller retains
the children and releases the arena holds. Cancellation drops the frame's
slot and its borrowed snapshot. The ABI has no limit on child or exclusion
count imposed by the size of a turn.

The recorder observes the original Rust functions in a scratch copy. The
external trace sink deduplicates identical input and output pairs within
a test. The harness compares every projected word, including untouched
fields, and checks every assigned case for a native crossing. The inline
relative leaf reaches the relative-position entry from line output.
Fault controls suppress the alignment, child and relative entries in
separate trials. The check compares each answer with stock Rust and
requires a difference when the entry is suppressed.

The adapter contains 918 Rust lines including 533 lines of packet fields
and serialization. The other 773 oracle lines implement recording, checks and test scaffolding. These lines
are excluded from the port count.

The K dispatch entry takes the factory's tag and a 12-word alignment
row. The bridge passes it even when the table is absent. K selects
the registered operation and resolves the row. The two new probe
runs skip dispatch and discard its reply respectively. Both must
differ from the registered stock frame's child alignment.
