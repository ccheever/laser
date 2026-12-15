# Motion audit response

Both reviews confirmed the six rows at rung 3. The two sources cover
496 lines and the four test files cover 1,562 lines by `wc -l`. No
assigned path remains partial or untouched. This response covers G1–G4
from AUDIT.md and F1–F6 from AUDIT-2.md.

## G1 · OneTickEarly at tick one

The keeper test stages ends 0, 1 and 2. The published ends must be
0, 0 and 1, with ties in key order. It checks running status before
and after expiry. The `saturating` edit in oracle/edges.py changes
`end>0` to `end>1`. The test now rejects that edit.

## G2 and F2 · Rust substitutions

The adapter test instruments the generated Rust binding in scratch.
A marker is written only after a native symbol returns successfully.
The core suite and the independent linked probes have separate output
directories. Both must show calls from both modules. The linked probes
also require all eight public sampling functions and both refusal guards.
They compare Rust and linked answers for sampled values, panic precedence,
shader text and all nine frame streams. A separate stock run produces
the same answers with no markers and must fail the call requirements for
each module. See oracle/adapter/hits.py, oracle/adapter/probe.py and the
runtime symbol lists in evidence.json. No production code writes markers.

For a separate reproduction of mutant h / Q1c, I disabled both
module substitutions in a scratch overlay while keeping the native
link. The unmodified suite passed 887 cases, including all 36 assigned
cases. All 16 probe files matched, including 672 refusal cases. Both
runtime marker directories were empty. The adapter failed with
`RuntimeError: no successful K return`. I reran the final symbol
requirements against those same directories and confirmed rejection.

## G3 · Full precision with a phase carry

The two cases in oracle/odd-phase.lsrk and oracle/differential.rs use
phase 1.0, full precision and curve zero. Starting at tick zero with
start phase zero and duration 10 gives 0x3DCCCCCD. Sampling at tick
five with start phase 65535 and duration seven gives 0x3F36DB92.
The `whole` mutation uses the carried tick in the float expression.
The numeric replay rejects it independently of WGSL equality.

## G4 and F4 · Shader expansion inputs

The private math files and the data text source match the versions in
game/math and game/data byte for byte. The expander uses the data
UTF-8 helper with the base text implementation from snapshot 006.
It no longer reads the lead's older prelude. The build compares these
inputs, runs the base refresh checker and regenerates sampling.lsrk.
The byte-zero literal `1u32` previously produced `1u`. It now gives
an empty result through the wrapper's rejection path. With a leading
space the output remains ` 1u`. The production shader still has to
match Rust exactly.

## F1 · Copy alignment

A 20-word loan with a declared 17-word active extent must be rejected
without writing the new header. The same loan with 16 active words
must copy. Native, Wasm and three-arm tests cover both sides. The
`alignment` edit drops the remainder check just as M13 did.

## F3 · Duplicate coverage

The merged lead table no longer claims the six files. The receipt
checks every coverage.csv under exact3 for duplicate paths and counts
newlines and test cases directly from the reference tree.

## F5 · Empty loans and sizes

The four direct calls previously trapped on empty loans. Replay and
running now return false, end returns zero and retain leaves capacity
unchanged. Tests in oracle/keeper-audit.lsrk, oracle/differential.rs and
oracle/wakes.mjs call these helpers directly. Only complete live rows
can supply an end. The portable interface still has the u32 length
limit specified in PORTING.md. K checks wide word requests before
narrowing. Tests exercise u32::MAX, its successor and u64::MAX without
allocating those buffers. A native Rust usize can describe larger
allocations. See NOTES.md for the precise per-loan limit and refusal
values.

## F6 · Borrowed owners

Debug Sim::running again yields `(&Owner, u64, Tick)`. The adapter
backs those references with decoded owners cached on first use for
one published root. K still owns ordering, eligibility, key decoding,
look and end. Publication invalidates the cache. The integrated crate
must type-check a function returning the original iterator item type,
and the unmodified why_awake caller exercises it.

## Other mutations

[Results](oracle/update5-mutations.tsv) track the 40 seeded changes per
production file on compiler 91ed8193. The first run rejected 144 of
160 with no timeouts. New cases cover both endpoints of interpolation
at ±1e38, invalid replay headers, internal status returns, release-mode
compaction and overlay ties. The repeated sampling trial and individual
deadline reruns rejected eight more. The eight equivalent changes are
listed in [mutation-survivors.tsv](mutation-survivors.tsv).
