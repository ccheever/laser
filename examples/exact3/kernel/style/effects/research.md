# Effects port findings

## Scope and ownership

[observed] The [seven assigned files](coverage.csv) contain 1,539
Rust lines. The focused run uses the production join and workspace
from the style lead, with only the effects adapter installed. Its
[driver](oracle/standalone.py) adapts the environment group's runner.
The first shared check stopped in oracle/shared.py line 70 with
`KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
The group run bypasses that shared inventory check. The lead needs
to reconcile the inventory before a crate-wide result.

[observed] [Publication](links.lsrk) uses shared KsRotateAxis and
KsBackdropFilter records. [Layer staging](layers.lsrk) imports
KsRowValue, KsSymbolPalette, KsBoxShadows and KsTextShadow.
The production join keeps one declaration per type. The parser
uses shared packed colors and shadow projections, the schema
rotation reader, SVG trimming, cell borders, vendor/num,
vendor/color and base snapshot 007 including libm. No extra local
copy of a dependency was needed. K owns the token boundaries,
error priority, color request order, slot allocation, commit point
and CSS layout. The [adapter](oracle/bridge.inc) supplies stack
space and translates the published results to Rust carriers.
No K call retains a borrowed input. Shared K owns the color
fallback and gradient spelling. The registry still owns resource
identity, thread scope and string lifetimes.

[observed] The link bits replace OnceLock decisions. Host mutexes
guard each word. Native backdrop checks still require publication.
[The web test](oracle/observe.py) compiles a separate copy of the
generic grammar gate on native. The Node test runs the K logic
on Wasm. There was no Rust browser integration run. The public
Rust parser accepts an arbitrary picker over Effects and an
arbitrary return type. A public K function even with a scalar
callback failed with LSR0105 on compiler 3214567e. A private
specialization needs to know its target. The function table and generic
invocation remain in Rust, leaving effects.rs partial.

## Correctness and misses

[observed] The [stock example](oracle/examples.rs) uses 100 space,
72 backdrop and 185 paint inputs plus structured lists, typed rows,
border values and linkage probes. The observer records the color
spans and replies even when parsing fails. The [replay](oracle/run.py)
checks those replies at the request point and verifies the published
rows as well as the tokenizer. Signed zeros are compared by bits
and NaNs by class. A dashed width of -0 previously returned -0
instead of Rust's +0. The width clamp now keeps only positive inputs.

[observed] A box-shadow list counts top-level commas before its first
token. A glyph shadow rejects an extra top-level comma even if an
earlier word is invalid. The K reader retains length count and
adjacency across color requests. It must still request the fourth
and subsequent palette colors before a length refusal. The
[private tests](oracle/layers.lsrk) exercise transparent duplicate
colors, capacity failure, retry, late refusal and invalid resumes.
The rotation reader and translation use CSS whitespace. Velocity
also splits on vertical tab. An axis-only triple rejects a trailing
point in the middle component.

[observed] The first stock HDR assertion assumed a converted white
would be exactly [4, 4, 4]. Linear Rec. 2100 white converted to linear
sRGB at [4.000000000000005, 3.9999999999999964, 4.0]. The integration
probe now compares each component bit with the converted source half.
It also checks that a Display P3 half retains a negative green channel.

[observed] The first layer declaration grouped several editable
slices under one edit. Only the first was writable. Repeating edit
for each slice resolved LSR0105. The first focused join stripped
a trailing newline before @export_abi, producing LSR0013 and
`kmutate: the command does not pass on the unchanged copy`.
That attempt seeded nothing. The repaired join keeps the newline.
An early space sweep stopped with status 1 on three survivors.
The full replay rejects lost UTF-8 and kind guards. The remaining
empty-word change reaches the same refusal in sc_axis.

[observed] The first staged-layer sweep accepted two changes to the
kind and row-count guards. A malformed resume can select a different
error or append a ninth shadow with spare storage. The new misuse
test distinguishes both. The [final sweep](oracle/sweeps.tsv) rejected
348 of 360 sampled changes with zero timeouts. Each of the remaining
12 has an [equivalence explanation](mutation-survivors.tsv). Samples
are capped at 40 per file. They do not exhaust the possible edits.
[The replay manifest](oracle/sweep-state.json) records the current
test inputs and pin. The extra resume case caused a rerun of layers.
A literal audit found two backdrop and two shadow inputs whose
surrounding spaces were missing from the original vector set. The
test suites still covered them. The updated harvest preserves those
spaces with an escape, adds six mixed whitespace cases, and checks
both platform color fallback shades. All 3,456 earlier records remain
unchanged. The steering merge interrupted a repeat paint sample.
The new sweep replaces exactly the edited units, links, layers,
sides, pigments and dispatch. The four unchanged implementations
retain their samples. A targeted sides rerun after the additional
reply check passed four unchanged tests and refused the edit
with one failed test. Use oracle/recheck.py sides.lsrk 80 to
repeat that step with the original failing TSV and the new test.

## Comparison

[observed] The [evidence](evidence.json) covers 3,480 fixed records
on the stock, libm and integrated builds. The [generator](oracle/grammar.rs)
uses seed 495158 and compares one million iterations across 15
entries, with one million border probes as well. Translation and
its z projection share a reader. The generator also checks CSS and
wire rendering, structured backdrop lists, nonfinite inputs, wide
components and invalid UTF-8. Enumerating all 16,777,216 RGB triples
found none at the light cutoff 0.83077 and just (32, 32, 32) at the
dark cutoff 0.014443844. These are separate reachability tests.

[observed] K agrees with libm 0.2.16. Among the generated platform
calls, 269,978 of 2,871,209 powf results differed by one ULP.
All 796,064 floorf calls agreed. The fixed records added 16 one-ULP
differences in 189 powf calls and none in 224 floorf calls. Results
are specific to the Linux host and pinned toolchain in the evidence.

## Time and memory

[observed] The exploratory backdrop baseline had a median paired
increase of 76.9%. The [paired samples](baseline.json) use the
[shared position-try workload](../oracle/bench.rs) and the
[backdrop workload](oracle/bench.rs). Each parses seven strings,
renders successes, retains refusals and drops the results. Both
optimized versions agree on all outputs and checksums. Nine
rotating triples each run 7,000 warmups and 140,000 measured calls
per process. The control repeats Rust. The table gives median times,
median paired percentage change and the second to eighth ordered
changes. RSS is the median process peak including the host.

| Workload | Rust ms | K via adapter ms | Control ms | Paired change | Middle seven | Rust / K MiB |
|---|---:|---:|---:|---:|---:|---:|
| Position-try fallback | 74.29 | 64.91 | 69.69 | -5.1% | -45.1% to +35.4% | 1.50 / 1.50 |
| Backdrop | 85.43 | 116.78 | 78.08 | +52.3% | -3.7% to +132.9% | 1.50 / 2.25 |

[observed] The Rust control changes ranged from -50.5% to +88.6%
for fallback and -76.8% to +269.0% for backdrop. Timing includes
crossing the ABI, synchronization and allocating Rust output
carriers. The K parser uses bounded rows and no per-token heap
allocation. These runs cannot separate the cost of each part.
The measurements overlapped the full verification run on a shared
host. The shared fallback belongs to the lead and only enters the
timing overlay. The backdrop regression and control spread preclude a
replacement decision.

## Published callbacks

[observed] At 2eb275736a the storage group ledger had only a header.
The lead driver raised `AssertionError: storage` before assembly. The
group runner checks each of the 80 assignments, taking those twelve
paths from the aggregate ledger. It uses the same group paths,
production assembly and callback sources. A boolean-result link call
as a statement raised LSR0105. The result needs a local binding.

[observed] Shared shadow parsing can retain plain and scheme colors,
but a wide tag carries a span without a registry ID. The K reader
requests a second pass for a bound theme, a wide span or an unresolved
word. The staged pass preserves the order of callbacks even on failure.
K reads the supplied color with ks_color_parse_light_dark or the legacy
reader and writes CSS or wire text from borrowed paint rows. The
disposable registry exposes the thread-local live-properties bit.
The first shared replay passed 157 tests. The integrated example
matched 3,480 records and detected skipping any of 21 bindings.

[observed] Border widths project the eight computed fields in schema
order from a shared property snapshot with a borrowed environment
scale. The shared border operation reads a one-slot view of the wide
resource. K restores the original generation before asking the
registry to publish. The generated Rust signature takes the finished
paint record by reference. Passing it by value produced E0308. After
borrowing the record, all 3,480 example outputs and 21 skip checks
passed. The K replay passed 159 tests. The Rust source keeps profiled
colors as opaque IDs. It asks for fallback halves, never an appearance
resolved with host reports. The shared prepare call preserves this.

[observed] The scalar call now takes KsStyleValue by borrow and
returns the shared KsError for WrongKind. The caller passes the
StyleId ordinal directly. The reader selects its grammar, tag and
diagnostic in K. The single borrowed row requires no value arena.
The transform entry uses ks_space_parsers for both gated forms.

[observed] The backdrop check passes the shared flags into
ks_backdrop_parse. Its unlinked sentinel is distinct from an empty
filter and from each named parse refusal. The private direct parser
used by the Rust tests supplies the published bit explicitly.

[observed] Palette reads now enter ks_symbols_linked for the first
word and for each subsequent continuation. The shared link mask
distinguishes an unlinked palette from a rejected token. The public
Rust return type maps both to None.

[observed] Stroke reads use ks_stroke_parse on every step. The
unlinked return carries the original public stroke message. A
failed scheme-aware word still takes the legacy path before K
returns the grammar error.

[observed] The shared effects picker accepts two ordinals. K projects
filter rows and clip-path headers on these routes. The host can use
the SVG owner's existing row conversion for filters. The private
ClipPath projection belongs to shapes. The public generic API accepts
a function which can choose a third grammar and an arbitrary result.
This case still uses a Rust invocation after the K link check.

[observed] The first paint-resource sweep missed a bound but unlinked
shadow, a wide color after the first row, the difference between
transparent black and refusal, and a short profile scratch reply.
Additional probes distinguish all four. An out-of-range wide
continuation also exposed a missing assertion. The dispatch sweep's
first selector omitted its opening comment. This caused the runner
to use the entire library for each change. I interrupted that sample
and restarted it with the original comment preserved, the same limit
and the full replay on any fast-pass survivor.

## Integrated checks after the shared interface merge

[observed] The production join at 6af607bf61 produced byte-identical
source, static library and Wasm module in an independent build with
no Rust tree configured. The K replay and Node ran the same 164 tests.
The unmodified style and SVG file suites passed 153 and 30 tests on
both releases, respectively. Their separate runtime traces contain
19 and four distinct effects bindings. The example exercised all 22
bindings and detected each skipped call in a separate process.

[observed] The two new generated selectors compare filter acceptance
and operation count, plus clip acceptance, tag and command or URL
length. They do not certify every private field of either owner's
result. The direct filter case checks the blur tag and value bits.
Other generated checks compare parsed values, signed zeros, error
text, CSS, wire and refusal order. Private probes cover invalid
continuations, capacity, short writes, retry and unlinked grammars.
These checks cover this group. Only the lead can certify the crate.

[observed] Native and Wasm verification each counted 9,363 approved
sites and 4,227 remaining runtime checks across 1,763 functions.
The three native test arms were optimized, ASan and UBSan, and Pilot.
The unchanged replay and all nine file controls passed before the
negative run. All 94 [explicit faults](oracle/mutations.tsv) failed
their tests. The check verified the 360 sample records against 188
input hashes. This evidence supports six complete rows at rung 3
and one partial row at rung 3 for the public picker.
