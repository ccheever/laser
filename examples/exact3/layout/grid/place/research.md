# Placement port study

The section baseline is absolute grid edge resolution over a deterministic
mixture of spans, negative, equal, reversed and out-of-range lines. Alternate
optimized Rust and K, check both edge values, retain all paired wall-clock
samples and record peak process RSS. This includes the K call boundary.
No result here establishes parity for a complete solver.

## Edge slice

156 Rust cases include the three grid_solver absolute placements, the
cross-product of extreme and ordinary lines and 32 seeded implicit cases.
They compare the presence and value of both edges and in-flow start and
span. Both equality mutations failed. The first paired run took about
10 ms in Rust and 24 ms via K per 992,000 calls. The mixed process peaked
at 2,240 KiB. No per-call allocation is needed in either arm. See
[raw pairs](oracle/bench.csv). The adapter and compiler costs are combined.

## Repeat

The 54 records use the public Rust count and an independent instantiation
of the original private repeat module. The recorded states include partially
accumulated sizes, gap and breadth failures, min-only and max-only offers,
exact track limit, no offer and malformed groups. Each record also tests
nine index lookups against the identity of the selected Rust track.
The standalone Rust adapter supplies the existing BoxGeometry, resolve_length
and counting_breadth calls as external producer operations. K chooses the
basis, indices, operation order, transitions and decisions. No gap or track
resolver has been credited to this group. A suspended plan borrows no host
pointer. We use the shared grid declarations in one join because functions
take and return records and the editable plan crosses helper calls.

With repeat.rs replaced, all 65 grid tests and 192 dependent block tests
passed. Twenty-one dependent tests were ignored by their own suite. The initial
combined replay killed 13 mutations. The host still provides placement
apart from the edge slice at this checkpoint.

## Integrated extents and line placement

The joined and standalone overlays use the same in-flow, absolute and
extent routines. The 17 additional pinned Rust calls cover active limit
overrides, negative first lines, equal bounds, and signed addition and
subtraction overflow. The reply carries the active maximum on refusal.
The Rust machine still owns the order queues, child cursor, occupancy
and bounds. A K binding named fail produced `LSR0002 expected binding
name`. The name is now refusal. Across 227 cases the check caught 19
seeded mutations. The private Rust probe test remains in the test module.

## Occupancy and bounded scans

The 174 new vectors use the original private probe, advance, set and
clear_step. They vary both flow directions, negative origins, group and
locked status, spans, sparse keys, limits and resume points. The three
native arms agreed on all 401 vectors and rejected 25 seeded changes.
The freestanding replay covers the 227 line, extent and repeat cases.
The arena-backed owner still needs a Wasm arena implementation.

K uses one table of occupied 64-bit words. The column group and row
are relative to the gathered origin. A repeated bit or a second bit in
the same word does not create another cleanup obligation. Clear revokes
access, then drains a counter of wide words. The session drops both
arenas on retirement. The original Rust narrow-vector and ordered-map
representations are absent in the adapter. The enclosing phase machine
and budget remain Rust. Frame allocation failure cannot yet be propagated
through every private Rust signature, so the experimental adapter aborts
the unpublished call on that failure.
