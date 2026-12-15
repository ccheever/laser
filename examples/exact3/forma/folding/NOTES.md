# Public folding and IR

Run `./folding/check.sh` from Forma with the compiler, Rust and scratch
variables in the root README. The runner uses the same lower groups and
replaces the crate root and IR writer in the scratch integration. The
original tests also run on an unmodified projection. A separate
`./folding/check.sh audit` samples each module with kmutate.

## Ownership

The caller supplies borrowed text and typed values and lends storage.
The public check entry selects parse refusal or the design path. The
cache route consults the check group's four-entry owner in a non-test
build. K requests bounds, alias and icon checks, token checking,
diagnostic merging and publication. A preflight refusal stops immediately.
Icon errors still permit token checking. K identifies the misplaced rows
to clear and supplies the replacement colour. It retains original
locations, sorts combined refusals stably by location alone and keeps
declaration order for isolated base-name refusals.

The adapter only marshals the requests, invokes already replaced
operations, lifts values, and keeps typed Rust allocations alive. The
checked design remains with its caller. The folding packet extends
the design header with a tuple count at 48 and offsets to checked tokens,
dial strings, fallback pairs, icons and query modes at 52 through 68.
Checked rows contain name, kind, role, fixed flag, values, dials and pairs.
A value carries its CSS projection from the values group, a colour
payload when present and the tags of the value and type size. Value
lookups use a shorter packet of names and lengths and return a token
index so the adapter can lend the original reference. No K address
crosses the ABI.

The contrast pass indexes the first checked token of each name. K reads
the fallbacks and clips the two sides. It compares ratios as integer
hundredths after truncation, keeping the earliest equal minimum. White
contrast keeps full precision with the dark flag in the sign bit. Valid
ratios are positive. A zero result encodes absence. For a role whose
fallback colour is unknown, the original text survives. A missing role
has no pair. Size warnings follow every contrast warning.

The IR writer emits bytes directly to a retryable destination, recording
the first occurrence of each distinct CSS string in scratch words. Its
FNV-1a digest covers the body only. The header reserves sixteen digits
and K writes them after the final body byte. The IR uses Unicode escapes
for tab and carriage return and a two-byte escape for newline.

## Comparison

The private Rust example and the integrated binding share the input
packet encoder. The example takes the original `ratio` function and
replaces only its platform power call with `libm::pow` 0.2.16. It also
runs the unmodified calculation, separately recording platform drift.
The comparison includes the sign of zero. A seeded generator exercises
one million further valid and malformed pairs through the public
binding. The kernel schema, fixtures, corpus, expected values and
declared pairs run under the original integration test binary. Scratch
binding fault tests run only after the original suites. Each binding
in turn returns its zero value without entering K. The control observes
fresh fold requests as well as output so bypassing the cache is visible.

The main join and all three comparison arms compile every group through
folding. The additional kmutate sampler uses a smaller join that keeps
all folding functions, all test functions, and all transitively called
lower functions. It checks the same committed answers. It never changes
a retained function. On a newly written case, run
`./folding/check.sh harvest` before the full gate and inspect the vector
diff. The full gate always reharvests and rejects drift.

For this group and its successors the Wasm build uses release, Lean and
`--wasm-opt-size` for both library and replay. At -O3 the local wasm-opt
process hit its own constraint assertion during the link. The native
optimizer and both other test arms remain the same.

## Local harness size

| Handwritten component | Lines |
|---|---:|
| Public, pipeline and IR adapters | 180 |
| Shared Rust packet projection | 84 |
| Other Rust probes and generated comparisons | 341 |
| K replay and loan probes | 110 |
| Python preparation and bypass checks | 121 |
| Group launcher | 14 |

This count excludes data, generated bindings, reused group infrastructure
and vendors. The K production files contain 702 lines. The generated
design run compares traced, cached results and IR text for 2,400 inputs,
with seed 4691. Corpus tests still use the original schema fixture.
