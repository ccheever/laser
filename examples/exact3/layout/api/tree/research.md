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
