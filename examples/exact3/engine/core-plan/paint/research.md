# Paint study

## Names and fields

The field slice uses exact ASCII matches grouped by byte length. An earlier
compound guard left all 40 bounds checks residual. Separate length branches
certify all 40. The Rust executable and K replay agree on 166 names including
the open background and refused overflow keys in src/tests.rs and the four
corner names in tests/regions.rs. No allocation, retained state or callbacks
are necessary. The first alias, side and open-set mutations all failed.

The field lookup workload in baseline.json uses 5,000 passes over the 166
names, one warmup and nine alternating pairs. Each arm returns a packed
tag and side through a checksum. The K arm includes generated Rust FFI
and the Rust arm includes enum packing. Memory is process peak RSS from
GNU time. Scheduling noise on the shared machine and FFI cost make the
numbers unsuitable for a performance claim. Keep shipping Rust.

## Motion and shadows

The reserved spans here use the same reserve-before-write discipline
as directory and layout_graph. Canonical variable-length lists preserve
raw bits and UTF-8. List equality is byte equality after validation.
The session provides bounded backing storage and retires it with the
plan. K owns validation, placement, copy and selection. Base snapshot
004 supplies byte comparison and UTF-8 checks. The unmodified oracle
produced 77 press decisions and nine list comparisons. K additionally
rejects every proper prefix and checks reader replacement. Native and
Wasm both passed. The differential does not establish integration
lifetime or runtime memory parity. Press arithmetic uses typed f32
locals per compiler note 03.
