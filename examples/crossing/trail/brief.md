# Trail recorder on Apple silicon

This is an unscored, frozen development trial. Implement both operations,
including validation, storage and consumption, in your assigned language.

```c
typedef struct { const uint32_t *ptr; uint32_t len; } Read;
typedef struct { uint32_t *ptr; uint32_t len; } Edit;
uint32_t PREFIX_feed(Read edges, Edit trail, uint32_t used, uint64_t *out);
uint32_t PREFIX_fare(Read trail, uint32_t used, uint32_t *out);
```

Use Darwin arm64 C calling convention. Inputs, edits and out are
disjoint initialized naturally aligned ordinary memory. Null is legal
only for a zero-length view. Lengths count words. All u32 inputs have
only their low 32 bits defined. Return status zero and write out once
on every path. When trail.len exceeds 1,048,576 or used exceeds
trail.len, write the maximum of the output type and leave all other
storage untouched. The driver supplies at most 1,048,576 input edges.
Use no heap, global state, library calls, hidden storage or retained
pointer. At most 4096 stack bytes per call. No out-of-view reads.
Only feed can change trail. The caller supplies these preconditions.

Trail holds a sequence of undirected edge IDs. Any 32-bit value is a
legal ID. The first used slots are live. Begin empty with arbitrary
initialized storage. For each input in order, if the live sequence is
nonempty and its last ID matches the input, remove the last ID.
Otherwise append that input. Stop **before** an append that cannot
fit. Even at full capacity a removal can succeed. The result is
`(consumed << 32) | new_used` with a 64-bit shift. Preserve all
earlier effects on a stop. Each append replaces the corresponding
slot. A removal leaves the word in memory. On return, every slot
must still hold its original bits or the value of the last append
at that slot. No writes to slots without an append in that call.
Old state may be used with any shorter live prefix in a later call.

Use one word per slot. Choose either forward or backward layout
(slot i at i or trail.len-1-i) and any fixed u32 XOR mask to encode
each ID. State these choices. Both routines share this representation.
Callers never convert data or access slots except to check the contract.
Only input edges and the live trail may be read. No assumption that
two neighboring stored IDs differ. Feed must cost O(1+consumed)
independent of prior used, fare O(1+used).

Fare returns the exact sum of `1 + (ID & 255)` over the live sequence.
For capacity 3, starting empty, [8,9,10,10,7,4] consumes five inputs,
leaves [8,9,7] and returns (5,3). Fare is 27. Feeding [7,9] then
leaves [8] and returns (2,1). Fare is 9. The two vacated words remain.

Measure two batches split near a third of the way through, starting
empty. The primary operation includes fare after each batch. Also
measure the two feeds alone. Sizes are 17, 257 and 4096 total IDs.
Expect mostly appending, repeated immediate retracing, unpredictable
retracing, capacity stops and varying word alignment. All checks and
transitions count. Use any legal algorithm and schedule. No feedback
from comparative tests during authorship.

Work locally only in your own directory, with no network, other authors,
project history, private oracle or compiler or shared library edits.
Local tests and profiling on your own inputs are allowed. Use one final
entry per assigned tier, with no runtime tuning by case. Supply sources,
build commands, tests, evidence, limits and rejected attempts. The time
budget is 14 minutes from dispatch. Stop earlier if complete. Do not
commit, modify shared files or contact other agents.
