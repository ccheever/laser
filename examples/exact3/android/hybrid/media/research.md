# Media port observations

The incoming group at d1f289a5cb already had five K files and a
differential harness. The first local replay matched all 386 vectors
in 15 tests across the optimized, sanitizer and Pilot arms. Both Lean
builds of the initial release approved 1,440 of 2,255 sites. This
checks the inherited implementation before widening its input set.

The inherited benchmark timed different outputs. It dropped owned
collections on the Rust side and reused a flat loan on the K side.
Use the same owned adapter on both sides for the comparison described
in README.md. Time a second Rust pass to show host noise.

## Href and capacity

The inherited Boolean adapter selected the call order and compared the
epochs in Rust. K now holds the pending request, checks completion
identity and controls all branches. Rust supplies provider effects,
including ownership transfer of the returned String. The original
admission rule in scene/src/read.rs rejects a future revision or a
different generation. The first additional probe expected the old
revision to fail. The reference ran the fallback twice. See the failed
probe in the report. The replacement verifies both frames and separately
refuses a changed generation. Capture now records the two epochs,
the target, the timestamp, the actual sequence of provider calls,
each result and the returned destination.

The word count and grow decisions for frame and symbol loans now run
in K. The host still allocates the requested backing stores. Growth saturates at the slice limit. The reserved
SC_SHORT and SC_NONE lengths cannot be used as successful byte counts.
The checked video input rejects invalid UTF-8 before publication.

## Wide reads and result substitution

At the start of this pass all four source modules already had K
implementations. The pre-edit run on compiler 3214567e49a7 passed the
same 397 vectors, 20 tests and 62 checks in each media configuration.
It approved 1,465 of 2,296 sites on each release target. The five
implementation texts, focused replay, Rust vectors and provider inputs
to the existing samples did not change. Their 160 mechanical results
and 18 directed refusals retain that pin.

The old reader wrappers needed one slice and reserved in proportion
to its full length. Even a small EXVC with a long following section
paid this cost. The new K reader tracks the 64-bit offset and five
other words of continuation state. A partial video scalar is re-lent
whole. EXVD checks the total after its last row. EXTF and EXVC stop
there even with bytes left over. Input windows are at most 16 KiB
and output pages hold 4,096 words. Only the draft and the owned result
scale with decoded content. Icon projection stops at the last required
delimiter. The effective artwork and writer bounds are described in
[BLOCKERS.md](BLOCKERS.md).

Each of the three million generated frames was checked again using
31-byte and 11-word windows. A million inline variants additionally
pass through 13-byte and eight-word windows before the final artwork
conversion. The wrapper supplies valid UTF-8 just like the Rust str
API. The ordinary decoder still tests raw invalid UTF-8. The fixed replay splits 179 decoder
observations twice. Four native tests use a sparse file to exceed the
u32 limit with real borrowed data. The video tail refuses trailing
bytes, vector and transform accept them, and a valid icon ignores its
trailing asset. Nine more cases exercise a UTF-8 split, a malformed
continuation and a long SF name near the adapter switch and beyond it.
The tests above 4 GiB touch the prefix only. The high video offset
is tested separately in K with continuation state near the boundary.

The first sample of the new file left two loops stuck on invalid or
incomplete input under mutation. A ten-second Node deadline turns a
stalled replay into a failed stage. The first sweep also missed
transform flag 2 in two places and a continuation byte at offset zero.
The new guard test pins all three. The second sample refused 40 of 40
in the fast Wasm stage, including two watchdog failures.

The skip control alone would accept a bridge that called K and then
returned Rust's result. The second control damages the reply after a
successful K call. The test must now fail. Substituting stock Rust
after the same call must remove that failure. All 14 entries showed
both behaviors. Five helper operations use a test-only BTreeSet or
allocation model. The real adapter loads the provider's rows, owns
the FFI storage and calls the engine on K's request.

Of 91 exceptional column cases, the two infinity remainders differed
in NaN sign on this host. R4 compares those arithmetic results by
class. The copied fields, signed zeros and all finite arithmetic
results compare by bits. The million-case finite libm checks remain
separate. No source body depends on a signed-zero min or max tie.
No new app arithmetic depends on Rust debug assertions.

## Shared node membership

The media section of LEAD-NOTES.md requires a union and publication
even for zero-byte frames. All three writers already used the shared
K operations and the same record declaration. The Rust publication
adapter nevertheless walked the projected 18-word rows again to
construct a second list of IDs. Passing the ID slice that K had
already produced removes that traversal and allocation. It preserves
the index across storage retries. The only Rust BTreeSet used to
compute media membership in the harness belongs to the reference
or a negative control.

The original helper bypasses used video for both index and publication.
They could miss a writer-specific bypass in vectors or transforms.
The new controls invoke each original Rust encoder and the installed
writer with identical data. They seed IDs 0, 7 and u32::MAX, then
offer repeated and out-of-order events against an empty snapshot.
Neither call appends bytes. A patch must preserve all three IDs and
a whole frame must retire them. Skipping the index loses the previous
set on the patch. Skipping publication retains stale IDs on the whole
frame. The control checks the actual set after each call and observes
one call per helper per frame. The receipt lists these six pairs
separately from the fourteen unique adapter entries.

## Owned EXVC measurement

[Raw samples](oracle/bench.txt) cover a 132-byte frame with nine pairs
of 100,000 optimized decodes and drops. The Rust result is checked for
equality with the materialized adapter result before timing. The Rust
median was 11.530 ms per batch. The second Rust control was 11.414 ms.
K plus conversion took 24.376 ms. Paired K/Rust ratios ran from 1.69
to 2.52 with a median of 2.12. Control/Rust ratios ranged from 0.66
to 1.33. These are sample ranges on a busy machine. All nine pairs
lost. This is a baseline for one section and its adapter. It gives no
end-to-end application timing.

In the [first matched run](oracle/bench-before-reserve.txt), growth
from empty vectors left 320 bytes of K-side result capacity versus
200 bytes in Rust. Passing the validated K counts to the constructors
brought both to 200 bytes. K needs a further 276 bytes for the flat
decode loan while materializing the result. These are simultaneously
live collection capacities. They omit stack, shared input, allocator
overhead and generated wrapper machinery. The flat loan costs another
allocation, clear and copy. The samples do not isolate those effects
from the decoder. A future measurement should separate the fixed ABI
cost from the per-row projection. Keep shipping Rust. This measurement
alone suggests no language change.

## Test-only providers

The cargo suite has cases that never enter a media body. The additional
target observes the original operations on Kotlin, Rust and build
sources, including a directory listing, and projects actual compiled
plans into the core-link tier2 layout. Test inputs are reconstructed
from the pinned tree. The committed index checks all offsets, expected
values and the SHA-256 of the byte pool. Source checks establish string
presence or absence and positions. They cannot establish device behavior.

For those queries vendor/core-link contains unchanged copies of
predicates, nodes, grid and paint_values from engine/core-link, and
common and promotions from its vendored core-plan/display. The test
join selects complete private definitions. ASCII comes from base 007.
The local oracle/contracts/queries.lsrk supplies line counting, the
two Web admission decisions from engine/core-plan/src/inspection.rs,
direct literal href classification and the per-node walk over the
projected bindings. Its input is restricted to the observed plan forms.
It rejects unexpected href or controls expressions. The actual engine,
contract compiler, dialogue provider and filesystem are external to
the four Rust modules. No test-only predicate enters join.txt.

## Differential results and misses

The release builds for native and Wasm each approved 1,524 Lean sites
and retained 938 checks. Capture observed 475 calls and kept 397
distinct input and result pairs. Nine of those are href traces.
The three-arm suite includes refusal and storage tests. Native
generated comparisons use one million inputs each for video, vectors,
transforms and symbols. For roundf and fmodf at 360 the two sets of
one million finite comparisons against libm also had zero platform
differences on the measured host. That says nothing about other hosts.

The first mechanical sample missed four real faults. The terminal bank
was accepting a second completion under mutation. Other edits caused a
repaint for an unchanged node, lost the first short draft when two SVG
roots were present, or accepted two copies of a node ID. The new
private-state probes expose all four. A fresh serial rerun of the
same sampled edits by the lane refused 156 of 160 with zero timeouts.
[Four equivalent edits](mutation-survivors.tsv) remain. A sample does
not exhaust the branches in the symbol parser or the provider graph.

The original full native suite and the joined media, delta and session
adapter each passed 178 cases with 12 ignored. Omitting the four
feature flags in the assigned targets adds three distinct cases and
gives 12 passes per implementation in that configuration. Across both
builds 18 of 21 distinct assigned tests entered a logged K operation.
The extra query corpus covers the other three and two overlapping
cases. The session gate and image paint projection are other groups'
K providers. The complete system still uses the original Rust front
end, engine and surrounding adapters.

## Joined release

Before the wide reader landed, a separate integration run used the lead's harness with all 14 groups.
Its [receipt](oracle/joined.json) records the inputs, group order, build
counts and cargo commands. The lead's standard check runs this stage.
To reproduce just the integration experiment from the hybrid directory
with the same lane environment and RUST_TREE set, use the following
driver. It leaves sibling evidence untouched.

```bash
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR"
PYTHONPATH="$PWD/oracle" python3 - <<'PY'
import check as c
import integration
tree = c.workspace()
paths = c.modules()
print(c.run(["cargo", "tree", "--offline", "--locked", "--workspace",
             "-i", "exact-android", "--depth", "1"], tree))
print(len(paths), c.build())
print(integration.integration(c.ROOT, c.WORK, c.FLAGS, c.FEATURES, c.LOG))
c.release_workspace()
PY
```
