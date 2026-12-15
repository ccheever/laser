# Android hybrid research

## Field traits

The first graph imports AhDecodedFieldHints from the frozen sibling
declarations. Both targets build directly. Lean approved 10 of 10 sites
on each. The 87 vectors combine the unit case, walking bits, field
boundaries and a deterministic generator. All three K execution modes
agreed on the packed word and every unpacked field. A short destination
retains a sentinel. No host work occurs during packing. The unpacker
writes nine caller-owned words. Rust still owns the other field behavior at this first checkpoint.

For the baseline use the same million argument tuples in both optimized
packers, sum the output words and alternate execution order. Report raw
elapsed nanoseconds and heap allocations after a warm-up, without claiming
whole-session speed. Keep Rust in place.

[Raw pairs](oracle/bench.tsv) use that rule, with K called through the
generated ABI. Median time per million packs was 5.096 ms for Rust and
14.409 ms for K on the shared Linux host. The Rust allocator counted
zero bytes in each loop. The K packer uses only scalars and the ABI
output word. The counter cannot see allocations made outside Rust.
The host was busy and the comparison includes the ABI. This baseline
does not qualify adoption. The first attempt to run the test-profile
binary gave `debug/examples/compare: No such file or directory`. The
measurement uses the dev example with exact-android optimized at 3.

## Strict UTF-16

The decoder accepts little-endian pairs and stages a complete size and
validity pass before calling base_encode_scalar from base 006. An invalid
stream and a short output leave the entire loan untouched. Sixteen-bit
code units use byte pairs since K has no u16 slice. The two passes
avoid allocating an extra copy. Native, forced checks, Pilot and wasm32
agree on the 85 additional cases, including all samples in jni_measure.
The combined graph retained 51 runtime checks out of 132. An entry
consisting of unused imports failed with LSR0202. The archive joins
leaf bodies and still imports records and base text. Standalone replay
exercises the original sibling graph. See the lead blocker log.

The ad hoc flags exact_native, exact_canvas_images and exact_dynamic_colours
omitted prerequisite selections. Cargo reported
`error[E0425]: cannot find type \`Entry\` in this scope` at scene/src/entry_index.rs:58
and `could not compile exact-scene (lib) due to 167 previous errors`.
Use the complete android-hybrid-images unit selection. A separate direct
rustc experiment gave E0463 for exact_android. Cargo examples resolve
the pinned dependencies and are used for all reported results.

## Scene row projection

The scene port has neither a FieldHints catalogue nor the typed
Snapshot::row implementation. The local ah_fields_row uses a binary
search on a sorted loan of eleven-word records. The adapter lends the
entire table, leaving lookup and absence to K. Use the scene provider
when available. The unchanged scene/bytes.lsrk supplies the private
little-endian writer by a scratch join. Its types file is vendored
unchanged. ah_fields_argb is the local rotation until the delta group
publishes rgba_to_argb. The probe covered actual search, decimal,
captured-submit and reveal/conceal plans plus a recoloured scene
through Producer::walked. Rust still constructs the scene and owns the
unported Session. Projecting the whole table per node in the adapter
can cost quadratic work per frame. A production integration should
lend a single retained row array per revision.

## Reconciliation

The field owns four independent buffers. Empty pending text needs its
own presence flag. A copied header lets K postpone publishing the
saturating post decrement and the composing/queued flags until after
checking every affected loan. The adapter maps those prefixes to the
public Rust strings. It currently copies and validates the old strings
on each step. The native generator additionally carries the buffers
across a million steps, comparing the entire visible state at each one.
An all-ones count refuses increment and retains the old contents. This
is a K ABI refusal outside the nonoverflowing Rust counter domain.

The first UTF-16 sweep had 12 survivors among 100 edits. Some mistakes
were masked by errors from the scalar emitter. Prefixing boundary scalars
with ASCII exposes a partial write on a one-byte-short destination.
A zero-sized output on malformed input checks error precedence. Repeated
with these vectors, 102 of 108 edits failed. The remaining six are equivalent on valid loans and listed in mutation-survivors.tsv.

## Selection and integration

The stock image unit in loop/tables/units/android-hybrid-images.toml ran
39 library tests and failed one of six fields_1246 cases at line 468.
The Shop fixture returned the following boot errors in succession.

```
plan uses node.NativeView, which requires --cfg exact_native --cfg exact_native_views on android/hybrid
Android app-owned operations require exact_local_calls
```

The second failure was in the harvest after enabling native views alone.
Shop imports local/item-code and local/item-entry. The package now gets
the two additional cfgs and app-modules selected by android/hybrid/build.sh
lines 329–340. The scratch build script announces them for both the
unmodified library and the adapter. The Rust source, plans and all tests
remain identical between those selections except for replacing the field
implementation in the adapter run. The reference then passed 41 library
and six fields_1246 cases. The final corpus had 95 frame encodings, 99
UTF-16 streams, 87 trait pairs and 377 transitions. The native stress
runner compares a million inputs in each of the latter three categories.
Its memory counter measures Rust allocator traffic only.

## Adapter check

The full hostless Cargo run passed 178 tests with 12 Android and JVM
cases ignored by the reference. Eight separate missing-call mutations
in the scratch adapter each failed a real Rust assertion. All 17 directed
K faults failed a named replay test. The first 60-edit hints sweep left
three changes alive. The fixture plans had too few rows to force a
successful search on the right of the midpoint. Extend the Rust inputs
before accepting this evidence.
