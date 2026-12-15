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

## Operations and baked values

The next slice takes all 32 PaintOp constructors in definition order
and replays Rust field tags, optional bits, signed indices, role values,
geometry inputs, and symbol selection. Fields are decoded by K. The
adapter only projects the resulting update to the Rust struct fields.
The reader uses a short source loop and a separate property search.
The original nested loop failed its Lean cutpoint check.

The baked writer retains typed and clear keys by property and written
bit. Numbers compare their raw words. String keys name the K text pool.
Open bindings keep the first parser and a typed miss emits a parse
request. The full scalar parser in exact-core has no landed K counterpart
here. This group consumes its typed result and implements the exact
clear-word subset locally in baked.lsrk using base 004 Unicode predicates.
The oracle exercises the empty, unset and uppercase UNSET margin-left
cases in tests/hello/descriptions.rs, percentages and em in tests/regions.rs,
and the translated offsets from regions and hello/scroll_overflow.
Guard, metric, theme and forest facts in isolated tests are borrowed.
No claim of replaying the other groups' full component tests.

The first short automatic mutation runs missed an exact-fit copy, invalid
shadow id, missing z-index and vector roles. Subsequent seeds found gaps
for pivot scaling at widths other than 100, side selection, truncation,
invalid descriptors and regional style admission. The corresponding
private tests now cover those distinctions. The duplicate motion guard
is explained in mutation-survivors.tsv.
