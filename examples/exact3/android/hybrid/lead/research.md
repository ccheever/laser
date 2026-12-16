# Android field study

## Scope and design

The checkout already contained the four kernels and a joint experimental
runner. This check isolates the field adapter from the other thirteen
groups. The source scope is the traits, field tail, decoder and editor
in Exact3 LLP 1246.000. The release manifest imports the two flat
records from the original declarations. It joins scene's private byte
writer once and uses delta's RGBA rotation. The base text module supplies
comparison, UTF-8 validation and scalar output. The check compares the
vendored bytes with the current scene and base providers.

The scene port has no typed FieldHints catalogue or Snapshot row loan.
The local substitute is ah_fields_row in hints.lsrk. It binary searches
the sole ordered node projection. Row order is a precondition supplied by
the scene owner. Adapting a snapshot walks the table again for each node,
which could take quadratic time across a whole frame. Retain one sorted
loan per revision once the scene owner provides it. Rust's scene engine,
app compiler, JVM and host belong outside the two assigned files.

The reservation approach in directory.lsrk and layout_graph.lsrk applies
to publishing bytes and state together. A local header in reconcile.lsrk
protects the old post count during a failed release, and preflight protects
each borrowed prefix. No owner arena or retained pointer is required.
A portable refusal is an ordinary return. A trap invalidates unpublished
work. The strict decoder sizes and validates first, including unpaired
surrogates beyond a short destination. It preserves embedded NUL.

## Crossing the Rust boundary

The original experiment refused a post when the count reached u64::MAX.
Rust has a public usize counter, and on_user_type replaces both strings
before incrementing. With overflow checks enabled a caller can observe
those replacements after catching the panic. With checks disabled the
new count is zero. The segmented ABI accepts the caller's ceiling and
check setting. A full count is presented to the common transition as
empty only for typing, where the count does not affect a decision.
K then restores the count on a duplicate, wraps it on an unchecked
increment or requests a panic after the two changed strings are published.
The original portable API still refuses overflow atomically.

Rust strings may exceed a single K view. K compares matching byte
windows and accumulates the three inequalities used by the transitions.
A byte split inside a multibyte scalar is harmless for equality on
already valid Rust strings. The pending flag remains separate from
the text. K maps those equalities to one-byte identities, runs the
same reconciliation function and publishes the selected source for
each public Rust field. Only a value's identity is observed by the
algorithm. The host materializes strings and performs requested
panics. A large field can still cost extra copies in that host.
The separate direct UTF-8 interface validates all committed bytes
before use. The JNI adapter lends little-endian pairs and K selects
the end of each window to keep a surrogate pair together.

## Evidence boundaries

The differential example uses the actual three contract strings and Shop
plan, including reveal, conceal, both session constructors and a changed
placeholder colour. A second example is assembled in scratch from each
integration test, observing every unpacked pair, the wire refusal and
each source predicate. The capture uses the unmodified crate. The
separate integration suite uses the unmodified test files. The sources
for the line and substring tests are identified by relative path and
digest, then read in full into K test constants. The malformed frame
probe covers the empty mirror's first unknown node and its precise
rejection reason. These are test-only observations. They provide no
evidence for a general K mirror, Android rendering or actual IME delivery.

## Timing and memory

The [raw pairs](oracle/bench.tsv) give operation, calls, pair,
Rust ns, K ns, Rust bytes, K bytes and the common checksum. On this
Linux x86-64 host the medians for one million packs were 2,248,756 ns
in Rust and 9,118,937 ns through the generated K ABI. The median paired
ratio was 3.91, with a range from 2.20 to 5.49. Both paths requested
zero bytes from the Rust allocator during every timed batch. The scalar
K code has no container or heap allocation. The counter cannot see stack,
RSS or native allocations outside that allocator. This baseline does
not measure session latency, large string copies or frame growth.

Both pack routines use optimization level 3, identical input generation
and checksum work. The Cargo dev package override applies to exact-android
and its example. The dev summary also includes unoptimized dependencies.
Ordering rotates after one warmup. The shared machine is noisy and there
is no isolated ABI cost measurement. K lost every pair. Keep Rust in
production. The first attempt used cargo rustc with the test profile,
which built a test harness and printed `running 0 tests`. The benchmark
now requires all nine raw rows and uses the ordinary example entry.

## Observations

The group build on compiler 3214567e approved 211 of 287 Lean sites on
each target. The remaining 76 have runtime checks. A clean-cache replay
with RUST_TREE pointing to a missing path succeeded. The joined release
used the parent's combined.joined function, all 14 groups in manifest
order, and the same CLI options. It approved 3,706 of 6,555 sites per
target and matched all 768 field vectors on Wasm. That extra build
tests naming and linking alongside the other groups.

The 87 trait, 99 decoder, 205 frame and 377 transition vectors passed
under optimized native, forced ASan/UBSan and Pilot, then on Wasm.
The segmented path reused all 377 transition inputs and checked count
limits at both integer widths. The test-only reader for the inline
scene case uses a local copy of the relevant token and flag order in
oracle/catalogue.lsrk. It matched 28 lookups and five flag values.
The six integration cases produced 38 observations, including the 27
source predicates, ten unpacked words with colours and one malformed
frame. Only the field functions are production candidates.

The seeded comparison found no differences over one million cases per
family. It counted 503,163 invalid UTF-16 inputs, 432,440 present frames
and 293,533 true edit results. It checked the direct buffers and selected
strings against the same Rust state. For overflow, two builds per side
used opposite overflow-checks and debug-assertions settings and matched
18 observations per setting. The counter wrapped in the unchecked run.
The checked panic left the new live and dispatched strings visible.
The adapter and stock suites each passed the same 178 tests with 12
ignored. All four inline and six integration field cases were included.

## Faults and misses

The initial segmented sweep reported six survivors. Disabling the
negative-status return could overwrite selectors even though the same
status and post count came back. A four-slot sentinel now catches this.
The repeat refused 185 of 190 changes. Five edits affect a temporary
count or unused capacity only. The original four files rejected 107/107
traits, 102/108 decoder, 112/114 frame and 248/248 reconciliation edits.
See [survivors](mutation-survivors.tsv) for all 13 equivalences. The
mechanical totals cover one sweep per final file and exclude the
superseded segmented sweep.

For the adapter, each normal test passed. Corrupting the selected ABI
result failed that assertion. Substituting the stock body made the
assertion pass despite the fault, which the check treats as evidence
that the K result was bypassed. The integration run itself has no stock
field bodies. The adapter uses Cargo's runtime calling convention and
does not preserve const evaluation of the two Rust functions.

The first standalone join reported `unresolved or conflicting module
rgba.lsrk in ['lead']`. The manifest now includes the delta provider
explicitly, and the aggregate deduplicates it. The first observation
capture stopped on `FileNotFoundError` for observations.tsv before
the fixture was committed. Recapture verifies the file byte for byte.
A development check was interrupted after its Rust suites when a
second sweep needed the same scratch names. The driver now creates
a distinct run directory and uses the existing Cargo workspace lock.
This also avoids reusing generated K bindings from an earlier run.

## Disposition

The reverse dependency check returned only exact-android. The crate's
test binaries are consumers but no separate workspace crate can provide
the dependent run required for rung 3. The four JVM and eight device
tests retain their ignore attributes. No independent review or shipping
replacement is claimed.


## Verification after the ownership correction

The standalone check uses the parent scripts from the integration
branch. Their original field replay fingerprint matches the recorded
audit in `8dacf4ea4b`. The current check validates that archive for
all five modules. Fresh samples are capped at 40 changes per module
with two workers. A bounded sample can omit an equivalent from the
full archive. Any new survivor still fails the check. Separate tests
of both validators rejected 41-row samples and unexplained survivors.

The adapter calls seven distinct K functions. Four Rust methods share
the dispatch entry and have separate operation controls. In addition
to the eight method substitutions, two probes isolate the helpers.
One returns a two-byte UTF-16 window for every call, separating a
valid surrogate pair. The other returns zero for every difference
mask, treating new input as already dispatched. Each must fail the
same original Rust test that passes with normal bindings. This keeps
the helpers covered even when their callers still invoke K.
