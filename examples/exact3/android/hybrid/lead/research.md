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
