# Layout tree study

The first comparison is rendered_text on a 16,385 byte blank prefix with
a final visible byte, normal whitespace. Time 2,000 calls per sample in
alternating order, check every answer, and compare a second Rust pass as
noise control. Record the shared input size and per-call allocation. The
Rust public entry includes dynamic tree reads. K receives the borrowed
text and rule. This measures a boundary and scan together. No shipping claim.

The scan replay covers six CSS rules, seeded ASCII and part boundaries.
Both targets use u32 slice indices. A paused read needs both source identity
and version because stores can recycle addresses.

[Observed](oracle/samples.csv) on this shared host, the median of nine
samples was 22,389,847 ns for Rust and 17,885,578 ns for K. The second Rust
pass ranged from 18.8 to 35.1 ms. Both paths borrow 16,386 input bytes and
allocate no heap storage per call by inspection. The variation and different
call boundaries preclude a speed claim.

The child walk requests a read before advancing. The K header stores
depth even in measured mode. Rust keeps the backing allocation and an Rc
alive for a suspended scan in the integration adapter. No callback pointer
crosses the ABI. A short stack leaves the cursor unchanged for retry.
The per-byte visit limit is tested independently from traversal order.

The K child list allocates space for its refusal words with the list.
The Rust list allocates bits on demand. A logical word count still controls
billing. The code counts ordinal changes separately from list copies.
The stock oracle emits a rolling hash over each ordered key, generation,
position and refusal after moves, deletion and reuse. Six widths fit Pilot.
The two largest sizes run only through the optimized ABI on both targets.
The test checks credit consumed against actual flag writes.

Storage and edits use private rows because the public LaBoxStyle has
nested records and bools. [The codec](storage.lsrk) is standalone K.
One box payload occupies 205 u64 words, one text style 27 and a slot 56.
This is expensive compared to compact Rust values. The heap reuses free
blocks whole and can fragment. Counts fit the allocated slot space.
Tree text entry uses the unchanged base snapshot 002 text module for
UTF-8 validation. Neither hashbrown nor libm occurs in the assigned bodies.
The lengths producer now supplies exact decimal raw units. Calc expressions
in this group use a temporary five-word read projection until its descriptor
lands. There is no comparison evaluator here.

The stock edit vector hashes eleven public observations including leaf
hints, keyword reads, ordered child keys, checked removal, text, versions
and dependency totals. Intermediate observations include two different
turns. Exact tests for allocator failure and restoration supplement this
hash. A hash can conceal collisions. The Rust debug rendering includes
pointer identities. The K dump uses explicit handles and hex fields for
comparison inside one session.

The private rollback probe checks the two-stage downward move under
one and maximum credit, zero-credit polling, orphaning, restoration,
repeated restore rejection, and single-field damage to refusal bits and
counts. The Rust suite through the additional order projections passed
48 debug unit tests. That adapter marshals ordinals and lists for
non-append operations in linear space. A fast tail projection keeps
ordinary appends constant time. No performance inference follows from
adapter execution.

The first wide mutation run found a missing source pattern for flag
growth. A second found a stale epoch pattern. Both failed in the harness
before the mutant ran. Subsequent seeds change the actual flag write and
the epoch assignment. The initial Rust runner also selected rustc 1.93.1
outside the workspace and looked for dependencies in release/deps.
The pinned tree uses 1.100.1 and per-package directories. Running rustc
in the tree with paths from Cargo JSON resolved both errors.
