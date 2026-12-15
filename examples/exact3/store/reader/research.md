# Reader port observations

The 1,109 table cases and five batch boundaries were the first native sweep.
The extended collector records 55,757 numbered calls, including repeated
inputs, seeded bit damage, random lengths, fixtures and scenario comparisons.
It checks complete byte order and metadata, all errors, a canary and short
buffer refusal. The native executable matched every occurrence. The short
Pilot set has 18 representatives. Initially 17 representatives missed the
missing-run mutation. Adding the smallest suitable run case exposed it.

A separate full sweep compared 8,334 of 8,391 distinct numbered input and
answer pairs across all three builds, all passing. The compiler moved from
af0e038d to dc92ac9b during the sweep. The recorded compact run uses the
latter pin. The default check reruns the sweep. It skips 57 pairs above
131,072 combined bytes, a conservative harness cutoff for fixed Pilot fuel
and the destination array bound. This is not a measured fuel boundary for
every excluded pair. The 4 MiB cases alone need more than five million fuel
for CRC work. Native results cover them. The large sweep is supplementary
evidence and does not establish a single-pin universal parity result.

The native corpus uses the original private chain builders and part and
value cases. It includes damaged log sessions, equal heads, reordered
heads, unsupported sizes, missing files, empty live segments, named store
kinds and moving reads. All 48 chain, 14 part and 34 image comparisons passed.
The moving harness compares the count of calls as well as status and bytes.
Five mutations on a ten-case subset exercise session, head, store kind,
retry and error precedence. Three part-table mutations cover ordering,
overlap and value size. Five more cover numbered recovery. Selector parity includes 4,224 native
cases. The K selector smoke test also ran on Wasm. Full arena builds cannot
link freestanding Wasm with this pin.

A duplicate head paired with a foreign version uncovered a difference
between ordinary and synced recovery. The original pair passed only 1/2.

```
  FAIL test_sr_image_34: pilot=Ok(0) arm1=`test_sr_image_34 0 0` arm2=`test_sr_image_34 0 0`
```

For a full-length slots image, synced recovery now checks the head before
the partition and version. Ordinary reads still check the version first.
The final evidence uses the compact run with the affected stages rebuilt
and rerun after this correction. Hourly and bulk sweeps exercise the
separate numbered reader, which did not change.

The public adapter passed 42 reader tests, 347 web unit tests and three
integration tests. The two hourly reader searches and 100 ignored web
tests are excluded from those counts. The test-only seeded build drives the
18 numbered negative controls through K. The weak point is coverage of
complex native images with full value files, overflow lists and multilevel
tables. The private table checks exercise the range rules in isolation.
The lane has no independent corpus from a native production writer.

## Ownership, dependencies and build

The local directory module ports the needed StoreKind mapping from
exact-store-api and UTF-8 checking from store/files with a crate prefix.
The local CRC functions, decimal parser, sorted directory and row arrays
supply work that Rust got from the standard library. No numbered base or
dependency snapshot was available. The joined build stays necessary after
dc92ac9b because calls carry arenas and mutable records and several records
contain booleans. The compiler accepts public flat integer records only.
The join keeps all declarations in types.lsrk. No hand-written Rust
implements a public operation on the checked path.

The Rust workspace originally hit an unavailable unrelated ibex-bc package.
The harness regenerates a local lock offline in scratch, removes unused
target-specific conformance development dependencies there and uses
Cargo offline and locked for builds and tests. The Rust oracle sources
stay unchanged except for test-only collection in the disposable harness.

The initial Lean gate reported failed cutpoints for functions 29 and 32.
Binding immutable row lengths outside output loops fixed the proof. A
similar change names stack indices before reversing a tree level. The
numbered build approved 201/391 sites and the whole reader 639/1159.
Residual checks run at runtime. With no arena slice view, gathered records
and unpacked logs occupy additional bytes until the read returns. Sorted
array insertion can move many rows. The harness does not measure peak RSS.

## Single baseline

50,000 reservation reads per sample in alternating order. Both checksums
were 100000. Raw Rust and K nanoseconds follow.

```
13784621,31636508,100000
13806732,31926683,100000
13807574,31579540,100000
13816150,31620347,100000
13816511,31581744,100000
```

This small read took roughly 2.3 times as long through the K ABI. The K
call copies input into its arena and serializes a store. No tuning campaign ran.

A separate untimed allocation probe wrapped malloc, calloc, realloc and
free at link time. One reservation read after input construction had zero
observed heap requests on either path. Both returned reservation 2. The
184-byte file fits the K arena's 1,024-byte inline buffer. The K caller
supplies 36 output bytes. Stack space and process RSS are excluded.

The final test-only build approved 831/1549 Lean sites and left 718 runtime
checks. It also routed the private chain decoder and range validation
functions through K. The original 42 reader and 350 web tests passed again.
Both normally ignored reader searches passed in a separate native run
(358.69 seconds) that streamed each input to Rust and K immediately.
Those additional images are outside the stored 55,757-vector census. Web
uses numbered read. The native path has no separate downstream client in
the web suite. Rung 3 records integrated source and the private suites.
Rows that include native-only data keep the lower per-corpus rung.
