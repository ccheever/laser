# Policy study

The baseline is 33,000 longest-prefix queries on the pinned owners table.
Alternate Rust release and native K release first, compare checksums and
keep all eleven elapsed pairs in ns. Exclude parsing and projection. Count
the backing bytes of the projected path column. This measures a read-only
call including the generated boundary. It cannot establish shipping parity.

The first lookup run (oracle/bench.csv) used 1,438 bytes plus 133 u64
spans, 2,502 bytes total excluding spare capacity. Neither scan allocates
on a hit. Rust also constructs a String for each miss. K returned a sentinel,
so these timings do not compare error construction. The initial Rust
probe needed proc-macro paths from Cargo JSON and the workspace's panic
strategy. All 33 queries agreed after linking.
