# Properties and text findings

## Earlier trial observations

These are intermediate measurements. The final group run and the
scope of the evidence are reported separately below.

[observed] The first generated run diverged at iteration 92.
With minimum Infinity and maximum -0, the rejected minimum
defaults to +0. The Rust maximum then returns +0. A comparison
using only less-than left -0 in K. Equal zero inputs now
combine by bitwise AND to prefer the positive zero. The next
run completed all fourteen million entry comparisons. The
fixed cases include both orders of the signed-zero tie.

[observed] The CSS parsers live in the schema dependency.
The group selects whole declarations from the unchanged
vendored files. Selecting their dependencies twice initially
redeclared ScSpan. The selector now excludes the shared
declarations already supplied by earlier groups. The schema
build script also participates in the digest. The private
workspace compiles a sibling that changes the generated
forwards and keeps the original digest input intact.

[observed] The first line-building loops lost Lean cutpoints
when a run end came from a subscript in a range expression.
Binding both the run count and current stop to locals fixed
the failure in ks_pt_measure. An implicit u8 to u32 argument
in the label writer also produced LSR0105 and a cutpoint
diagnostic in ks_profile_parse. An explicit conversion
removed both diagnostics.

[design] A delayed space retains its original run. If a later
run makes a collapsed space visible, the width and edges must
come from the first space. Hard line breaks and word wraps
treat trailing advances differently. The input byte count
bounds the scratch count even for an unbroken word spanning
every run. The private replay's small fixed buffers are sized
only for its fixed fixtures. The generated and integrated
bridges allocate from their inputs.

[design] UTF-16 boundary movement compares scalars from both
ends and stops before their common prefix can overlap the
suffix. Insertion at an exact boundary leaves the boundary
in place. The adapter keeps span precedence by walking the
original names in order. Only K decides which ranges survive.

[observed] The generated PropId table starts at 312 despite
its id-order comment. The adapter therefore transfers a typed
(id, value) pair at each handle and checks that K made the
corresponding key move. Copying the key out of ALL using its
numeric discriminant as the index would change the list.
The payload stream mixes absent removals, inline and shared
text, integers, floats and booleans over the full vocabulary.

[observed] The release profile aborts on panic. The initial
catch_unwind probe exited on signal 6 at the first reversed
bound. Each invalid bound now runs in a child with a panic
hook, requiring the panic path and capturing its payload
before the child exits. The integrated example matched all
three stock messages as well as the numeric records.

[observed] The edit sweep timed out after 60 seconds on a
length loop with p <= s.len. For an empty input, base_scalar
returns 0xffffffff at position zero. Its high word sets p
back to zero and the altered comparison keeps the loop live.
The sweep records this separately from ordinary refusals.
At the common prefix loop the same change on just one bound
has a different outcome. The other side must be a real scalar,
so comparison with the sentinel exits without advancing.

[observed] An early key-only sweep showed that href lengths
zero and seven did not distinguish a minimum length of two.
The stock table now includes a one-byte href. The old sweep
also permitted a pivot one third of the way into the search
interval. That pivot still reduces the interval on each miss.
In the expanded map sweep the changed loop bound lo <= hi
timed out. With keys [2] and query 1, both bounds reach zero
and the next step assigns zero to hi indefinitely.

[observed] On x86-64, fixed rows 315 through 327 gave a negative
zero for the maximum when the minimum was -0 and the maximum +0.
The previous arm64 oracle gave +0. The portable range code takes a
tie policy. The Rust bridge supplies the target, and replay checks
the original arm64 rows as well as the new x86-64 stream. The
first focused replay passed 147 tests on three arms, and the stock
and overlay examples matched 3,345 records each.

[observed] The first attempt to measure RSS with wait4 reported the
parent Python process's 132,231,168-byte peak for every child. The
rerun uses the time executable per invocation. Both the label and
fallback benchmarks checked output and checksum before timing.
The label median changed by +1.03% and peak RSS was 1,572,864 bytes
at the system's measurement resolution. Variation between stock
controls rules out a speed conclusion. See baseline.json.

[observed] The receiver and two successive masked updates now replay
against both FromStyleRows implementations. Each record includes the
four-word request observed in the Rust callback, the masks and the
47-word before and after images. Copying fixed feature and variation
lists into the snapshot avoids a borrow from the callback. The first
K spelling of the line-height guard failed LSR0010. Parenthesizing
the shift admitted it. All 151 focused tests passed on three arms.

[observed] The named-span replay passed 152 tests. The new path
keeps the original source index instead of looking up a span by
name. The generated stream uses duplicate names. A capacity or
change-record refusal cannot mutate spans or publish any name.
The host supplies the backing allocations for the returned strings.

[observed] The current fixed stream adds 216 control-size results
covering the six metric columns, all twelve kinds and three em values.
Five stock feature diagnostics reach sc_font_error. The K prefix
view distinguishes empty, full and overcapacity lists of both kinds.
163 tests passed on three arms. The schema types in the adapter
transport the prefix as Rust pairs and lend the corresponding slice.

[observed] The typed stream adds exact payloads including i64::MIN,
negative zero and a NaN payload. The stock string cases check the
23-byte cutoff and pointer identity across a clone. The K checks
exercise count saturation and release after a clone. Rust still owns
the public SmolStr in an enum and the Vec needed to lend real
PropValue references. An explicit project parameter for a returned
slice is rejected by this compiler. See BLOCKERS.md in the lane.

[observed] The first integrated run with the typed property adapter
passed 153 style tests and 30 SVG tests on both builds. A million
inputs per entry passed the generated comparison, including the
separate ordered property stream. I stopped that run at the start
of the fault sweep after changing the control interface. The final
run rebuilds the adapter and checks the same mutations in batches.

## Shared interfaces on 3214567e

[observed] The lead published StyleProps projection, font rows and
box controls in the integration merge at 2eb275736a. The flat build
uses these declarations once in the lead's order. Selecting the schema
version of sc_physical as well would duplicate the shared implementation.
The numeric branch of ks_len_metric needs the lengths provider even for
these length-only requests. The storage group's empty coverage table
blocked the parent group manifest assertion. The local gate validates
the properties_text assignment, uses group_paths in GROUPS.tsv order
and calls the parent's production builder. No source was copied from
a different group or changed outside this group.

[design] Each inheritance callback supplies a source whose private
rows and references are valid for that call. K builds a 256-column
KsPropertySnapshot with ks_props_set and projects through the shared
ks_mono_from_style_rows. Only selected rows change the destination.
K copies both bounded font lists, so the callback can release its
source. ks_mono_resolve_rows resolves line height and direction after
the last take. The twenty-three source words and two lists are an
ABI image of the relevant schema fields. There is no live pointer into
a returned frame. Rust supplies typed inputs and runs the FnOnce loan.
Exported function parameters failed LSR0105. The lead has the request
for typed schema loans and an inherited row iterator in NOTES.md.

[observed] A release probe found a discrepancy missed by the grammar
stream. A strut of +0 followed by a run of -0 gave a negative-zero
baseline on this x86-64 host. The old maximum returned +0. The optional
fourteenth metadata word now selects the target's tie rule. The guard
exercises all sign pairs under both policies. The host probe records
min and max bits and checks max against the first baseline of both
Rust builds and against K. The lead's thirteen-word measurement client
retains its previous Arm policy pending the requested extra field.

[design] For node properties the sorted slot prefix and a free stack
share a buffer. Removal returns the retired value slot. A replacement
keeps it, and insertion can reuse it without moving another payload.
The previous adapter drained and rebuilt the vector in key order.
The new adapter retains a Vec of optional typed payloads. K chooses
the payload for every read and write. The Rust enum still holds a
SmolStr, so its public clone, lifetimes and storage remain a limitation.
The local inline and shared text helpers check the 23-byte split,
copy, retain, overflow refusal, final release and absent states.
Only their K tests exercise the explicit reference counter.

[design] The app retains the original decorations. K computes the
UTF-16 edit, compacts ranges and names in precedence order and returns
a KsResolved. The Rust conversion allocates each public String and
asks K to copy its bytes. This avoids a combined allocation whose
length might exceed one u32 even when individual names fit. The control
path also uses independent output slots for the choice's two strings.
It resolves metric requests through the published box_controls provider
and returns a KsSpan into the supplied text for truncation.

[observed] The initial name guard let two invalid edits through its
mutation check. Both test records also violated a later condition.
Making their suffixes agree isolated the start check. The first run
offset guard similarly mixed a partial UTF-8 scalar with short input.
Independent tests now exercise invalid UTF-8, partial rows, exact
capacity, empty runs, an incomplete partition and an endpoint near
u32::MAX. An invalid allocation watermark could also be hidden by
a full map. Testing removal from a nonfull map exposed that change.
Changing a mutable byte-slice local in the first choice test gave
LSR1013. One immutable slab and selected offsets worked.

[observed] The five K files edited for this steering pass received
200 kmutate changes. Of these 197 were refused. One altered search
bound timed out and two were equivalent. The unchanged and earlier
files retain their previous results under their original hashes.
The eleven-file history contains 417 samples, 395 refusals, two
timeouts and twenty equivalent changes. See [the table](oracle/sweeps.tsv)
and [equivalences](mutation-survivors.tsv). Each sample's digest covers
the whole selected K input, test bytes and compiler pin. A changed
joined input is marked archived in the evidence and earns no cache hit.
The steering instruction restricted new sweeps to edited files.
The separate targeted fault pass always runs on the current source.

## Sibling imports

[observed] The first separate import failed with
`types.lsrk: K line 120: shared type \`KsRowValue\` conflicts with a declaration in api.lsrk`.
The selector had included its own copy of the frozen record. The
import harness now checks for an exact match and replaces each such
declaration in the generated API with a sibling import. The consumer
also imports the frozen records from types.lsrk. The production join
still strips the resolved imports. The joined function bodies did
not change. All 72 projections and 216 control dimensions passed
in 24 tests on all three arms and on Node Wasm. Both targets had
83 approved checks and 11 residual checks. See [imports.json](imports.json).

## Timing

[observed] The final [paired benchmark](baseline.json) used seven inputs
per workload, 7,000 warm-up calls and 140,000 measured calls per
sample. Nine paired runs on the shared Linux host alternated order.
Every case and checksum matched. The position fallback medians were
61.975 ms stock and 44.922 ms integrated, with a median paired change
of -18.92% and a stock-control change of -15.41%. The option-label
medians were 12.942 ms stock and 17.902 ms integrated. The median
paired change was +30.10% and the stock control moved +1.35%.
Peak measured process RSS was 1,572,864 bytes for all three builds
on both workloads. The coarse RSS measurement cannot separate heap
traffic. The label path now validates UTF-8 and writes to a caller
buffer across the binding. The comparison includes those costs.
The label regression and the fallback control variation preclude
a parity claim. Shipping Rust remains unchanged.

## Integrated group result

[observed] The [final run](evidence.json) passed 168 focused tests
on native O3, ASan and UBSan, Pilot and Node Wasm. Stock Rust,
the libm reference and the integrated example agreed on 3,657
records. The replay also exercised thirteen alternate Arm zero rows.
Lean reported 855 approved and 596 residual checks on each target.
The native archive, production K and Wasm binary matched byte for
byte in a separate build with the Rust tree unavailable.

The unmodified style and SVG suites passed 153 and 30 tests on both
builds. The style suite reached 17 of this group's bindings. The
SVG suite reached zero, so it checks dependency compatibility only.
The example reached all 40 and detected a skipped call for each.
All 112 targeted faults failed with complete three-arm reports.
One million generated comparisons per entry passed for 14 entries,
along with a million ordered map updates. The generated platform
round and floor results each matched libm on 920,234 calls.

The completion claims cover controls, decorations and the schema
reexports for features, variations and snapping. These public Rust
types transport K-selected values. The control client loads the
active metric column and raises the requested panic. The decorations
client supplies storage for names and typed results. The schema clients
lend the returned prefix, typed ordinal or static string. The public
property payload owner and inheritance callback remain partial.
The separate test loader has no executable behavior. Nothing here
establishes crate-wide completion or an independent review.
