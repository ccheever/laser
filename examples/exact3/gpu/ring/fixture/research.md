# Ring study

The Rust facade owns a Box and vectors. K sees a session word loan, an
initialized input prefix and a separate output loan. Like the directory
and layout graph examples it reserves before publishing. The session
has one writer. A failed prepare replaces the previous candidate, keeps
the old fixture metadata and publishes exactly one EGRP refusal. Finish
takes the pending changes at most once.

The unchanged frame builder, schema, codec and validator come from the
web fixture and device ports. Base checksum and radix are snapshot 007.
There are no local stand-ins. K constructs the larger cases from the
shared scene. A repeated draw costs 36 bytes and needs no per-draw tree.
An indexed variant builds a private tree, clones only changed descriptors
and writes a second recording. The intermediate recording and expanded
word tree are a cost to measure. The arena and command offsets depend on
EGPU version 5. Vectors compare each byte with the pinned implementation.

## Measurements and evidence

[Observed] The byte oracle covers the 15 supported kinds including
zero and multiple draws, invalid selectors, the checked slot boundary,
surface dimensions, staged flags, rollback, capability checks, stale
generations, repeated creation and submission identity. Injecting an
empty case into the Rust adapter makes Metal's stable draw test fail.
The seeded generator composes buffer descriptors and writes, alters
lengths, tags, truncations and checksums, and compares prepare status
and output on a million submissions. It rolls back after each sample.
That leaves long committed histories to the shorter recorded traces.

[Observed] The first attempt to build the dependent failed with
`xcrun: error: unable to find utility "metal", not a developer tool or in PATH`.
Selecting Xcode exposed `cannot execute tool 'metal' due to missing Metal Toolchain`.
The [fallback](oracle/adapter/metal.py) builds Metal's validator with its
unchanged validation and entry-point layout test files, an empty object
map and the executor's target function. It omits hardware invalidation and
the native executor. The full dependent requirement remains open.

[Observed] The [sample](oracle/kmutate.tsv) initially refused 108 of
120 changes. See [survivors](mutation-survivors.tsv) for six equivalent
changes and six exercised again with private tests. The tests now check
the rollback allocation mark, run caching, exhausted metadata and exact
output capacity. The persistent [seeds](oracle/mutations.tsv) try both
comparisons on the same source line. A returned status is observable
even on a refusal.

[Observed] Eight alternating pairs of 250 indexed two-pass recordings
checked the whole output every iteration. Median time per call was
10.64 µs Rust and 75.58 µs K. Peak RSS for the combined process was
2,224 KiB. See [raw timings](oracle/bench.csv). This is a noisy shared
host baseline. It includes boundary and allocation costs. It gives no
per-language heap attribution or evidence for shipping parity.

[Inferred] Edit the command descriptors before materializing bytes in
a future integrated pass. The current tree stores one word per arena byte,
then reconstructs the original byte sequence. The validator can retain a
whole decoded creation frame until session destruction, including dead
words after an attachment during staging. The fixed indexed workspace
depends on this version of the shared scene. Recheck its capacity on
every scene change. Replacing the provider API with a persistent borrowed
view needs a lifetime model across calls. No language change is assumed.

[Observed] The [evidence](evidence.json) records 34 tests on each Laser
build and Wasm, 1,116 approved sites and 1,455 residual checks. The adapter
reproduced the vectors and five linked Wasm submissions. Eight isolated
Metal tests passed and all 20 fixed seeds were rejected. The ring crate
has no Rust tests. This supports rung 2 with partial integration evidence.
