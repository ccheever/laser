# Shared motion API

Copy the relevant K sibling unchanged into the importing directory. The
names, field order and field types below are stable. A future layout
change gets a new record. No other crate owns these declarations.

## Timeline rows

Import [timeline_rows.lsrk](shared/timeline_rows.lsrk). An engine has one
independent table each for source axes, scroll offsets and bindings.
Start each with an empty or zeroed word slice. Keep the contents opaque.

| Public item | Contract |
| --- | --- |
| `MotionTimelineRow` | `node: u64, source: u64, kind: u32, axis: bool, a: f64, b: f64` |
| `MotionTimelineEdit` | `code: u32, index: u32` |
| `timeline_row` | Construct a row. Binding kinds 0, 1, 2 and 3 mean drag, scroll, inactive and missing. The last two fields hold offsets or range endpoints. |
| `timeline_count` | Return the live count or UINT32_MAX for a malformed header. |
| `timeline_find` | Find the declaration index by node, returning UINT32_MAX on miss or malformed header. |
| `timeline_at` | Read a live index below the count. The function checks physical capacity. |
| `timeline_update` | Insert or replace if present, otherwise remove. This edits the backing slice. |

Codes 0, 1, 2 and 3 mean unchanged, replaced, appended and removed.
For 1 through 3 the index identifies the affected row. For code 4 extend
the allocation to the returned word count, preserve old words, zero the
extension and retry. UINT32_MAX on a retry signals invalid storage or
exhaustion. A retry leaves the table unchanged. Replacement keeps the
index. Removal moves later rows down and clears the retired tail.
[Tests](shared/test_timeline_rows.lsrk) exercise a sibling import.

## Clock origins

Import [clock_rows.lsrk](shared/clock_rows.lsrk). The two opaque backing
slices hold name bytes and u64 words. Start with both empty or zeroed.
The sibling accepts byte keys, including empty keys and embedded zeros.
Playback validates UTF-8 at its outer boundary.

| Public item | Contract |
| --- | --- |
| `MotionClockOrigin` | `origin: f64, begin: f64, pending: bool` |
| `MotionClockPosition` | `index: u32, found: bool, value: MotionClockOrigin` |
| `MotionClockEdit` | `code: u32, words: u32, bytes: u32` |
| `clock_origin_new` | Set origin and beginning to the supplied time. The pending flag controls first-frame deferral. |
| `clock_find` | Return the value on a hit or the sorted insertion index on a miss. UINT32_MAX signals a detected invalid header or name range. |
| `clock_update` | Insert or replace a named value in both backing slices. |
| `clock_waiting` | Test for any pending origin. |
| `clock_advance` | Pass a nonempty word buffer. Release origins due at the frame or all pending origins when requested. A wait contributes at least zero elapsed time. |

An edit code of 1 commits the value. Code 2 requests the indicated
word and byte capacities. Preserve both slices, zero any extension and
retry. Code 0 rejects the edit. Only a successful edit changes either
slice. The caller owns the backing allocations and must preserve the
contents written by K. See [the sibling tests](shared/test_clock_rows.lsrk).

## Style values for contract/lower

Vendor [motion_style.lsrk](shared/motion_style.lsrk),
[motion_style_core.lsrk](shared/motion_style_core.lsrk) and
[motion_slots.lsrk](shared/motion_slots.lsrk) as siblings, with the
[libm notice](shared/libm-LICENSE.txt). No additional source join, link
operation, Rust code or generated data is needed. The
[consumer test](shared/test_motion_style.lsrk) demonstrates the imports.
The caller remains responsible for any extra restrictions on literals
in `contract/lower/src/dataset.rs`, including its control-character filter.

```text
from "motion_style.lsrk" import MotionStyleItem, MotionStyleParse, motion_style_parse

pub fn shadow_easing(s: Slice[u8]) -> bool:
	var rows: FixedArray[MotionStyleItem,8]=fixed_new()
	let r=motion_style_parse(kind: 0, s:, edit items: rows.as_mut_slice())
	if r.code!=0 or r.items!=1: return false
	return rows[0].property==22 and rows[0].timing<8
```

| Public item in motion_style.lsrk | Layout or contract |
| --- | --- |
| `MotionStyleParse` | `code: u32, first: u32, count: u32, items: u32` |
| `MotionStyleItem` | `kind: u32, property: u32, timing: u32, name_first: u32, name_count: u32, duration: f64, delay: f64` |
| `MotionStyleKey` | `first: u32, count: u32, property: u32` |
| `motion_style_request` | Convert transition, animation, timing or property to 0, 1, 2 or 3. The two timing-function spellings and transition-property are accepted. Unknown names give UINT32_MAX. |
| `motion_style_parse` | Parse a value with the requested kind. The caller lends up to eight output rows. Times are seconds. |
| `motion_style_parse_into` | Same operation with a caller-provided f64 scratch slice before the output. A sufficient size is 153 + 2 × input byte length, computed with checked arithmetic. |
| `motion_style_properties` | Return the property mask of one parsed row. Bit p means property p. Supply the original value, a name pool and a slice of keys. Invalid spans or IDs give UINT32_MAX. |

On success code 0 publishes exactly `items` rows. For a diagnostic,
`first` and `count` are a byte offset and length in the original UTF-8
input, including any leading whitespace in the offset. The span covers
the token, declaration or value named by the parser. Code 2 means unknown
property, 3 bad time, 4 bad easing, 9 spring in animation, 10–13 bad
function arguments, 20–53 shape or value errors and 101 or higher a
validation error. UINT32_MAX rejects invalid UTF-8 or a request kind.
UINT32_MAX minus one requests more space. A nonzero `items` then gives
the required output count. Zero requests a larger scratch slice for
`motion_style_parse_into`. Errors and shortages leave output rows untouched.

Selectors 0–28 follow MotionProperty in [types.lsrk](types.lsrk).
BoxShadow is 22, all is 29 and border-color is 30. Timing IDs 0–8 are
linear, ease, ease-in, ease-out, ease-in-out, cubic-bezier, steps,
piecewise linear and -exact-spring. Absent IDs are UINT32_MAX.
An animation shorthand supplies a name span. A caller with resolved
keyframes gives `motion_style_properties` one `MotionStyleKey` per
name and property, using offsets into its name pool. Matching is exact.
An unresolved name or timing alone has mask zero.

### Parser implementation imports

The two dependency files are exact declaration subsets of the checked
K join, with module visibility and imports supplied by
[publish_parser.py](oracle/publish_parser.py). Run it with `--write`
from motion to regenerate, or without arguments to compare. Keep one copy
of motion_slots.lsrk if both consumers share a directory.

The core exposes `MotionSpan` with `first: u32, count: u32`,
`motion_parse_trim`, `motion_parse_selector`, `motion_transition_eq`,
`motion_transition_property_covers`, `motion_transitions_parse`,
`motion_animations_parse` and `motion_parse_easing`. Its dependency
exports `MotionNumber` with `value: f64, present: bool`, the vendored
`num_utf8`, `motion_fold`, `motion_equal_ascii`, `motion_word_lookup`,
`motion_word_is_number`, `motion_word_number`, `motion_word_time`,
`motion_word_time_like`, `motion_word_easing_call`, `motion_anim_count`
and `motion_anim_ident`. The stable style entry points above handle all
intermediate row and diagnostic layouts for the consumer.

## Animation roles for contract/syntax

Vendor [motion_slots.lsrk](shared/motion_slots.lsrk) for `animation::Role`, `animation::Slots` and `animation::is_easing`.
This single file includes all numeric, word and UTF-8 helpers needed by
`contract/syntax/src/scope/motion.rs`. For edits through a typed record, also vendor
[motion_slot_edits.lsrk](shared/motion_slot_edits.lsrk). The
[consumer test](shared/test_motion_slots.lsrk) exercises both forms.

| Stable item | Layout or operation |
| --- | --- |
| `MotionRole` | Seven u32 fields in order, `time`, `easing`, `count`, `direction`, `fill`, `play`, `name`. |
| `motion_roles()` | Return the field values 0 through 6, in Rust enum order. |
| `MotionSlots` | `times: u8, eased: bool, counted: bool, directed: bool, filled: bool, stated: bool, named: bool` |
| `motion_slots_empty()` | Return the all-clear record. Packed initial state is 0. |
| `motion_slots_unpack(state)` | Decode the low 14 bits. |
| `motion_slots_fill(state:, role:)` | Assign a computed role using its zero-based ordinal. |
| `motion_slots_take(state:, word:)` | Classify a literal and update the packed state. |
| `motion_animation_parse_is_easing(s)` | Recognize easing keywords and function prefixes without checking arguments, including spring(. |
| `motion_slots_pack(slots)` | Encode a typed record for use as a state key. |
| `motion_slots_fill_role(role:, edit slots:)` | Require role below 7. Update the record and return whether the role was accepted. |
| `motion_slots_take_word(word:, edit slots:)` | Update the record and return the ordinal or UINT32_MAX on refusal. |

The last three functions live in motion_slot_edits.lsrk. For packed calls,
`result >> 24` is zero on refusal and the accepted ordinal plus one on
success. Use `result & 16383` as a state key. The low byte counts times.
Bits 8 through 13 hold the six remaining occupancy flags. A third time is
refused but still increments the saturating count, just as Slots::fill
does. A prefix search should drop refused edges. To start another
animation, use state zero.

```text
from "motion_slots.lsrk" import MotionRole, motion_roles, motion_slots_take

pub fn reads_as_name(word: Slice[u8], state: u32) -> bool:
	let next=motion_slots_take(state:, word:)
	return (next>>24)==motion_roles().name+1
```
