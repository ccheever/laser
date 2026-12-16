# Capturing the two scroll paths

Taking the portable allocation tests through engine dispatch missed
the case that measures a scene producer directly. Native adds another
such case. The runner explicitly removes only these named cases from
the engine roster. It requires the complete roster in all original
and adapted runs and compares both direct cases separately.

The observer uses one buffered writer per test. It emits a zero
marker followed by five little-endian u64 words for a motion or
quiet request. Ordinary dispatch uses the generated campaign format
in [traces](../traces/research.md). It was important to use the same
writer for all records. The allocator turns counting on locally around
post and run. The writer is already open from the initial revision.
The original portable and observed allocation assertions both passed.

The motion comparison uses the bit patterns of the motion amount,
old offset, maximum and computed position. K selects start, end,
relative or absolute displacement. For the quiet query, K chooses
between absence, the session window and unbounded travel. The actual
window limits stay with the session. Replacing absolute motion with
the old offset or removing the window request must fail the replay.

The additional producer observer writes the original tables and the
revision only after disabling allocation counting. Its four whole
cases include 128 and 1,024 rows, and the 1,024-row child list and
string clone controls. The portable Rust run measured 12, 15, 1,040
and 1,039 allocations respectively. A native fifth case projects a
delta after acknowledging a one-root walk. K uses the unchanged
scene producer transitions, the shared scene types and two arenas
for children and UTF-8. It compares revision and base, every node
ID and generation, offsets, lengths, child IDs and text bytes.
The K probe counts nonempty clone requests to compare the original
bound and keeps each input packet immutable. Absolute allocator
counts, pointer reuse and snapshot installation are Rust assertions.
The evidence carries the measured Rust allocation counts. The
committed comparison uses the bound outcomes for reproducibility.
