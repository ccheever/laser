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

## Revision and bounds

The 34 originals passed in the Rust control and through the first pieces
adapter. The capture added a boundary probe and recorded 59 distinct
revision, public transition and bounds vectors. The pure planning pass
recomputes the revision for consumption. K selects the prefetch set and
link targets. Rust supplies storage, performs inventory reads, and can
read later targets even after an earlier read error. The original stops
reading at that error. Aggregating blobs in one u32 projection also bounds
the request size. Neither limitation is exercised by the fixture suite.

The current base TOML reader uses 16-word events. parse16.lsrk adapts
the piece-table parse fragment to those offsets. All vendor copies are
unchanged. The reference piece port reports incomplete syntax diagnostics.
Splitting validation, counting and reporting into separate helpers cleared
a Lean cutpoint failure. Wasm test builds use a 2 MiB stack after the
default stack trapped in bt_path with the test arrays.
