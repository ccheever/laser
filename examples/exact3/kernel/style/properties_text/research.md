# Properties and text findings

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

[observed] The five final random sweeps selected 200 changes.
The first runs rejected 183, timed out on the two changed
loop bounds and allowed 15. Extra ABI probes rejected six
more, including both exact-size scratch limits, a minimum
edit record and signed zero. See mutation-survivors.tsv for
the other nine outcomes. The common-prefix condition has
two strict bounds on the same source line. Changing either
one alone is equivalent for the same reason.

[observed] The expanded fixed replay compared 3,345 stock and
integrated records. All 146 focused tests passed on optimized
native, ASan with UBSan, Pilot and Node Wasm. All 80 targeted
changes failed. The supplemental link mutation failed after
adding the one-byte case. The separate K-only build without
the Rust tree produced the same assembled source and native
archive. The offline repository checks passed.

[observed] The properties_text group check on 9d7587d8 compared
27,141 fixed records and 99,000,000 generated inputs across entries.
All 1142 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 80 seeded changes
and distinguished all 210 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 5,089 approved and 2,305 residual
sites. Wasm had 5,089 approved and 2,305 residual sites.

[observed] The binding audit reached and distinguished all 26
new entries. Platform round and floor each agreed with the
reference libm implementation on all 920,234 generated calls.
The separately assembled K-only Wasm binary matched the final
rebuild byte for byte. The source ledger counts the six-line
test loader as untouched because it defines no grammar. Its
imported tests are counted in their own file.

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
