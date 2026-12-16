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

Three more tests finish in the lowerer or linker without opening an
engine. The direct driver reuses the plan selector from geometry.
The six invalid declarations reach the schema's sc_scroll_edge and
sc_bits with the original attribute values. The reference refuses
each at lower-attr-value. Eight admitted or rejected sources,
including the hello application, supply real node tables, handlers,
binding spans and bytecode. The core-link predicate selects the
ordered handler and binding sites. A small local check covers wrong
owners and the four tested presenter choices. General source
compilation and platform code generation remain Rust. Swapping the
refresh event comparison failed three vectors. Allowing a logical
automatic edge beside a styled physical side failed one.

The combined refresh check initially failed the Lean cutpoint
check even though all 14 cases ran. Separating the wrong-owner
scan and presenter selection into functions let the checker certify
the same tests. See [the evidence](evidence.json) for residuals.

The AppKit selection rejects the iOS dialog plan before post or
take_revision. The three Cargo runs all report the same diagnostic
at audit_p2p3_regressions.rs line 925. The runner compares that
negative result and requires the same case in the standard native
dispatch stream. It also checks the two AppKit-only cases. A
differential pass here leaves the AppKit Cargo failure visible.
