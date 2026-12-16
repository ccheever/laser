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
adapter. The capture added a boundary probe and initially recorded 59 distinct
revision, public transition and bounds vectors. The pure planning pass
recomputes the revision for consumption. K selects the prefetch set and
link targets. Rust supplies storage and performs inventory reads. The
first adapter collected all blobs up front. That could read later files
after an error. The current adapter lends one blob to lo_policy_observe
and stops on K's first refusal. The final pass consumes counts or the
first read failure. The common u32 projection now contains metadata and
at most one error message. Each source loan is independently u32 sized.

The current base TOML reader uses 16-word events. parse16.lsrk adapts
the piece-table parse fragment to those offsets. All vendor copies are
unchanged. The reference piece port reports incomplete syntax diagnostics.
Splitting validation, counting and reporting into separate helpers cleared
a Lean cutpoint failure. Wasm test builds use a 2 MiB stack after the
default stack trapped in bt_path with the test arrays.

## Owners and shared tables

The TOML projection includes Owners and ownership Unit as schemas 6
and 11. Reuse avoids a second schema interpreter. The adapter exposes
Rust public fields and serde derives for compatibility. K parses the
documents and checks owner paths. The invalid-path formatter currently
escapes common controls, quotes and backslashes. It lacks Rust's entire
Unicode debug table. Shared rows use the sorted TOML value renderer for
identity and retain raw lines separately. The renderer is a proxy for
Rust Debug. It needs additional evidence for unusual nested values,
float spellings and date/time values. All successful raw text loans
are discarded after conversion at the boundary.

Both adapters passed all 34 selected Rust originals together. The test
for an Apple scalar merge calls the Rust TOML reader directly. The
other 23 growth tests reached policy. Their Git operations and the
surrounding queue, admission, timing and gate implementations are still
Rust. The thin adapter writes a per-entry trace and deliberately stops
at each disabled entry in a separate run. A panic here detects reachability,
while the vector mutations test sensitivity to wrong answers.
