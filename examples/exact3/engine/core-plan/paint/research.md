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

## Differential and storage limits

The linked probe imports the two groups' complete provider functions in
scratch. A negative zero literal from cp_literal and a child in a selected
interval from cp_links_in_forest drive a mounted lookup. This is separate
from the all-group join. Native import of CpPaintField from the unchanged
types module also passes. The production library and Wasm replay use the
fixed join required by the parent.

The Rust harness now supplies 645 vectors, including 174 constructors,
100 symbol selections, 18 preparations of fixed, bound and dynamic plans
and 20 mounted lookups. The tiny parser used as a fixture returns the
specified declarations for those plans. The harness links the unmodified
crate and records its resulting tables or observations. It samples
behavior relevant to this group. Coverage of entire Rust test files is
reserved for the case groups.

The native generator starts at 0x5eed1234 and compares one million
cases per path. It covers byte spelling, Unicode clear semantics, UTF-8
interning, binary32 press thresholds, animation entries and shadow
layers. Of these inputs 176,526 have invalid UTF-8. Invalid text has no
Rust str, so the oracle uses Rust UTF-8 rejection at that boundary.
Lists also get a truncated counterpart on each iteration. A previous
version refused direction and fill bytes above 3. Rust's AnimEntry
stores all 256 values. The codec now retains each byte and the generator
exercises all bits of the optional stop mask. The generator is a native
release comparison. The committed vectors also run with forced checks,
Pilot and Wasm.

K owns the allocation cursor, typed and fallback lookup, string
interning, list copy, alias precedence, deduplication, registration,
staging and reader retirement. Cells and payloads are explicit slices
lent by the session. A generation pins all retained spans until its
last reader releases. The caller must provide fresh generation ids and
grow the candidate on a capacity response. There is no per-frame foreign
pointer. Small tables use linear search and insertion. Worst-case setup
can be quadratic, and snapshot retention can keep superseded bytes alive.
Neither effect is measured by the field workload. Keys and style values
in these tables are ids supplied by the owning groups. A full core
session still needs the interfaces listed in NOTES.md.

The nine new pairs on 2f0700f0 have median times of 23.324 ms for Rust
and 16.934 ms for K per 830,000 lookups. Both arms reported 1,536 KiB
peak RSS on every run. The checksum was 13578469619541046224. The
ordering reversed relative to the earlier busy-host observation. These
numbers include scheduling delays and do not support a speed claim.

## Integration method

Use the default check from a clean checkout. For this run I split the
comparison and integration phases to overlap the long Rust build with
K tests. I reused the completed unmodified stock logs and emitted ledger
when retrying the host build script fix. Both stock commands, compiler
digest and reference pin were unchanged. The rerun installs a fresh K
archive and overlay in scratch. The reference tree and its expected
ledger remain untouched. The Rust first-party tests and exact-core-cost
exercise the real runtime but the partial rows still have the Rust
orchestration described in README.md.

## Results at 2f0700f0

Lean certified 501 of 872 sites. The remaining 371 retain checks.
Native import and the linked provider probe passed one case each.
The optimized, forced-check and Pilot replays agreed on all 54 tests.
The Wasm module executed the same 54 tests under Node. All 28 named
faults were refused. The last kmutate samples refused 40 field faults
and ten in each of the other five fragments. These samples cover
90 changes, far fewer than all possible edits. The earlier equivalent
motion survivor remains documented for the original sample.

Additional samples motivated regression tests for payload comparisons,
choice variants, stale dynamic choices, missing gradients, starting a
second generation while the first is active, regional dispatch, the
placeholder tag and role slots. The invalid translate warning now has an
exact-fit and a short-buffer test. BLOCKERS.md contains a reduced
reproduction of the nested loop certification failure on the latest pin.

Both exact-core-plan runs passed 457 cases and failed only
app_and_declared_fixture_plans. Their candidates are byte-identical.
The SHA-256 is
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
The original expected ledger has 81 apps and 101 plans. Both runs
report 83 and 103. The additional plans are frame and
web-fixture/routes/appearance. The runtime binary has linked symbols
for field lookup, paint operations, scalar clears and both list writers.

Both exact-core-cost runs passed 25 cases and ignored 6. All named
verdicts matched. The aggregate check exits nonzero for the two census
failures. The final evidence combines the two phases after checking
the host, pins, compiler binary hash and common verification records.
The joined K source used to build the overlay was byte-identical to
the final production join.

## Steering audit

The integration source on 2f0700f0 has no duplicate declarations or
unresolved calls. The largest test local is 1,024 bytes. Production
contains no signed 64-bit slices, arena ABI or oversized stack locals.
Press predicates and pivot math keep typed binary32 locals. Percentage
corner multiplication uses binary64 deliberately, matching Rust. Both
variable eq_at calls guard the window first and the pinned compiler
supports these needles. The new equal-length negative controls detect
a zero-length comparison for both payload and text interning. The
silent-findings inventory lists seven false alarms and no affected
core-plan sites. The reduced nested-loop case is in repro/failure.lsrk.

## Baked integration

The port now treats parser, table lookup, guarded forms, region and
theme resolution as typed product links. The binding cursor in
cp_baked_request owns the order and short circuits. The scratch adapter
supplies only the requested results and lends typed StyleValue and
BindingsRow handles. K builds both the typed and dynamic tables, keys
them by their written bits and raw number or string identities and
selects a parse fallback after a miss. It also selects which mounted
operands are live. The original Rust Values maps and Mounted
implementations are no longer in the overlay. The intermediate
standalone K replay and a Rust metadata build passed. Full results
are recorded after the paint overlay.
