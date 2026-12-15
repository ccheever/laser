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
numbers unsuitable for a performance claim. The nine paired
samples on 2f0700f0 yielded medians of 18.037 ms for Rust and 11.355 ms for K
per 830,000 lookups. Each process reported 1,536 KiB peak RSS and
checksum 13578469619541046224.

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
lifetime or runtime memory parity. Press arithmetic still uses typed f32
locals after compiler update 3 fixed literal widening.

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

The Rust harness now supplies 670 vectors, including 174 ordinary constructors,
15 additional full-width border index and equality comparisons,
100 symbol selections, four forest probes, 24 preparations of fixed,
bound and dynamic plans
and 20 mounted lookups. The tiny parser used as a fixture returns the
specified declarations for those plans. The harness links the unmodified
crate and records its resulting tables or observations. It samples
behavior relevant to this group. Coverage of entire Rust test files is
reserved for the case groups.

The native generator starts at 0x5eed1234 and compares one million
cases per path. It covers byte spelling, Unicode clear semantics, UTF-8
interning, binary32 press thresholds, animation entries and shadow
layers. Interner lookup tries both the original and a changed spelling.
The list comparison uses pairs with matching and differing contents.
Every Unicode scalar is also compared as a single-character string.
A direct Rust calculation of CSS trim and ASCII case matching checks
the private inline translate pre-parser. The public Rust API supplies
the field lookup, clear predicates, press predicates and typed lists.
Separate Rust expressions for em and percentage corners and both
pivot modes check the private arithmetic. Arithmetic NaNs compare by
class, while stored float words compare bitwise. Of the generated inputs 176,526 have invalid UTF-8. Invalid text has no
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

## Integration method

The default check runs both phases sequentially in a clean checkout.
This run split the phases to overlap the stock suites and Cargo builds
with K checks. Both stock results are from the current pins. A failed
adapted core-plan compile exposed the u8 mask conversion described in
BLOCKERS.md. The second build used the corrected adapter and the same
verified K archive. No Rust test or reference ledger was edited.
The final differential distributed the named mutations across four
processes. They ran the same check functions with disjoint seed lists.
The reports were combined after checking identical production source,
compiler identity, common build records and disjoint seed coverage.

The overlay no longer keeps the original BTreeMap preparation, bound
style publisher, reader implementation or mounted lookup. The K cursor
owns the next link to request. The adapter iterates plan rows in source
order, makes the requested calls to product functions from outside
these five paths and converts typed responses. A RefCell lends dynamic
bytes and handles across the shared Rust interface. It retains typed
references for returning the lifetimes required by the Rust callers.
Core owns the turn, table-work counter, windows and layout inputs. The
session must preserve the allocation generation while outputs borrow
the retained payloads. This is a scoped group implementation, with
no all-K product or no-std compatibility claim.

Each Rust vector was also observed with the adapter linked in place
of the stock implementation. A second, isolated copy of the generated
bindings allows one early return per run. A normal run must reproduce
the stock outputs and call every required binding. The first probe
could see the missing lifetime call only via tracing. Adding retained
palette cases made the omission observable. The final check rejects
any bypass that still completes with the stock answers. The probe covers the entries
the vector program actually invokes. Private reader, dynamic, admission
and publication paths also use K state tests, independent mutations
and the unmodified integration suites. They have less isolated public
differential evidence than the constructors.

## Steering audit

The integration source on 2f0700f0 has no duplicate declarations or
unresolved calls. The largest test local is 1,024 bytes. Production
contains no signed 64-bit slices, arena ABI or oversized stack locals.
Press predicates and pivot math keep typed binary32 locals. Percentage
corner multiplication uses binary64 deliberately, matching Rust.
Variable eq_at calls guard the window first. The pinned compiler supports
these needles. The new equal-length negative controls detect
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
implementations are no longer in the overlay. The selected product
supplies the typed StyleValue. Scalar and style parsers remain external
dependencies. No Rust map is used in their place.

## Results at 2f0700f0

The final library verified with 523 Lean approvals and 394 residual
sites. The 670 Rust vectors and private state tests passed all 67
test functions on optimized native, sanitized native, Pilot and wasm32.
The schema import and linked probe passed one case apiece. All 28 ABI
bypasses changed the vector stream or aborted. The final check refused
58 named faults. The original kmutate trials were samples, with 123
initial refusals, 27 survivors and no timeouts. The following table maps
each missed line to the regression seeds in oracle/check.py. The line
numbers refer to the committed mutation reports.

| Fragment | Surviving line | Regression or equivalence |
|---|---|---|
| baked | 154, 167, 180 | prop, flags, form_clear, themed_clear |
| rows | 121, 467, 612 | closed_choice, header, regional_ordinal |
| paint | 84, 99, 115, 127, 150, 151 | op_length, code_32, side_4, tint_role, transition, side_reset, side_buffer |
| shadows | 12, 24 (two), 38 (two) | shadow_tag, copy_end, copy_after_end, bad_shadow, bad_shadow_eq |
| motion | 21, 41, 62, 81, 93 | ease_exact, stop_extent, failed_stop, invalid_exit, invalid_anim_eq |
| motion | 8, 16, 27, 46, 50 | Five equivalent changes explained in mutation-survivors.tsv |

The first failed_stop regression still passed the fault (9/9). It
wrote the count at 17, inside the fixed properties. For an empty name
the count follows four length bytes, 16 property bytes and one easing
byte. At offset 21 the same two-stop count now exercises early refusal.
The two press thresholds are bracketed by Rust vectors 1065353200 and
1065353199, the nearest representable inputs on either side.

Stock and adapted exact-core-plan each passed 457 cases and failed
app_and_declared_fixture_plans. Their emitted files compare equal
byte for byte and have SHA-256
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
Stock and adapted exact-core-cost each passed 25 and ignored six.
All named verdicts match. The unmodified ledger remains a failed gate
for all five files, so coverage stops at rung 2.
