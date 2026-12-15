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
samples on 9d7587d8 yielded medians of 17.644 ms for Rust and 4.600 ms for K
per 830,000 lookups. Each process reported 1,536 KiB peak RSS and
checksum 13578469619541046224.

## Motion and shadows

The reserved spans here use the same reserve-before-write discipline
as directory and layout_graph. Canonical variable-length lists preserve
raw bits and UTF-8. List equality is byte equality after validation.
The session provides bounded backing storage and retires it with the
plan. K owns validation, placement, copy and selection. Base snapshot
006 supplies byte comparison and UTF-8 checks. The unmodified oracle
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
clear-word subset locally in baked.lsrk using base 006 Unicode predicates.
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
pointer. Prior generations can keep superseded bytes alive while borrowed.
Keys and style values are ids supplied by the owning groups. A full core
session still needs the interfaces listed in NOTES.md.

## Scaling and allocation

The independent review found quadratic construction of the string and
payload pools, binding registry, baked map and sorted rows. It also
found that the adapter retained unused capacity as logically live
string data. A reproducer with 10,000 copies of “background” grew its
logical length to 140,004 bytes. The paired adapter now asserts that it
stays at 18 bytes. It truncates the loan to K's used cursor after each
call. The code shares one TextPool implementation across both writers.

The new K helpers cp_paint_mix, cp_paint_hash, cp_paint_reindex and
cp_paint_append implement the indexing work provided by Rust maps.
The K index uses one chain per bucket and one four-word block per
possible entry. Rehashing reuses stored hashes. Text and payload equality
check original bytes after a hash match. Dynamic keys and registrations
compare every word of their key. Baked lookup uses a separate open
addressed table with linear probing and at most half occupancy in the
adapter. Collisions can still degrade hash lookup on adversarial keys.
The high-water cursor and offsets remain u32. A single borrowed span
must fit the K slice ABI. All these structures use linear backing space.

Mount membership binary-searches the sorted set. Candidate ordering
uses an in-place heap sort by node, ordinal and original input offset.
It takes O(n log n) time even for reverse order. A last writer that
clears a field removes the entire group. This requires temporary space
for every candidate before compaction. The closed-choice operation
deduplication still uses the source's sequential equality search
(paint.rs, position at line 1155). It may scan all earlier distinct
operations for each input. A published closed-key lookup scans its
small ordered alias list. These are separate from dynamic interning.

oracle/scaling.rs exercises seven workloads at 1,000, 2,000, 4,000 and
8,000 entries. Every run checks ids, lookup hits, ordering, retained
bytes, full capacity, misses and duplicates where relevant. It records
the median build time of seven trials in nanoseconds in evidence.json.
The timings describe this host. Only result checks determine acceptance.

## Integration method

The default check runs both phases sequentially. This verification used
the differential and integration phases separately on the same host.
While stock tests ran, I extracted the animation offset guard and
rebuilt the library. I staged a fresh overlay before either adapted
Cargo target existed and restarted the differential. The final joined
production sources and archives matched byte for byte across phases.
I checked the compiler, Rust revision and verification results before
combining the two records.
The two trees use fresh, disjoint Cargo targets. A test-only binding
records successful K returns once per function per process. The host
admission generator uses uninstrumented bindings and cannot satisfy this
runtime condition. No Rust test or reference ledger was edited.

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

The adapter and stock probes now share a child module in disposable
copies. It calls private APIs through the original trait objects and
real core turns. The scalar probe directly compares the K validator
and apply operation with Op::from and Rust's selected callback.
The generated bindings supply the complete export list. A normal run
must call all of them and reproduce both the vector stream and the
private observations. An isolated early return per entry must then
change a result or abort. A scratch replacement of cp_paint_dispatch
with the same Rust answer failed because its successful call vanished.

The review found that checking only the export name let one caller
fall back to Rust when three others still reached K. Test bindings use
Rust's track_caller to register the file, line and column after a
successful K return. The probe checks the expected distribution of
callers by function independently of line numbers. It skips each
location of a shared export in isolation, including two registration
sites and all four lifetime transitions.

For scalar clears the supplied parser returns Clear for both “unset”
and “clear”. Without a baked link only the former passes region_value.
With a link only the latter needs a stored clear. A second pair of
guarded forms has the same red light placeholder colour but black and
green dark colours. Rust assigns choice indices 0 and 1 and misses a
third key. The K replay also checks equal pairs, differing animation
exit modes, the rounding order of a 7% pivot in a 41-unit box and the
binary32 neighbours of 100% at the maximum finite extent.

The static-only inline case distinguished presence of a paint table
from presence of a dynamic parser. The previous adapter rejected three
stock successes. Passing table presence to cp_paint_dispatch and asking
for the dynamic link only after the open parse fixes them. Invalid input
without a parser remains a refusal. The actual field ordinals at this
pin are 60, 179 and 158.

## Steering audit

The integration source on 9d7587d8 has no duplicate declarations or
unresolved calls. The largest test local is 1,024 bytes. Production
contains no signed 64-bit slices, arena ABI or oversized stack locals.
Press predicates and pivot math keep typed binary32 locals. Percentage
corner multiplication uses binary64 deliberately, matching Rust.
Variable eq_at calls guard the window first. The pinned compiler supports
these needles. The new equal-length negative controls detect
a zero-length comparison for both payload and text interning. The
silent-findings inventory lists seven false alarms and no affected
core-plan sites. The reduced nested-loop case is in repro/failure.lsrk.

The A8 test uses the same offset calculation as the entry decoder.
Before extraction Lean certified 602 of 1,110 sites. Afterwards it
certified 601 of 1,111. Both checks inside cp_paint_easing_start are
proved. At the two flag reads the caller no longer has the local
inequality for the 16-byte block. Two bounds checks and one addition
remain guarded at runtime, replacing a residual subtraction check.
All 510 residual checks stay enabled.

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

## Mutation history

Before this audit, the 150 sampled edits at 06e1f7a45 included 123
initial refusals and 27 survivors. The table maps the earlier sample
to permanent regressions or equivalence arguments. Line numbers refer
to that revision. Current reports in oracle/mutations replace the older
sample. See AUDIT-RESPONSE.md for the new cases and REPORT.md for totals.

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
