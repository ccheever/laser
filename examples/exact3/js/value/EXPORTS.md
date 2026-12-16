# JS value K exports, version 1

Apple requested `Shape` and `from_json_text` for 1,548 lines across
app_modules.rs, ibex_carrier.rs, mac_calls.rs and the carrier tests.
The K functions below cover the typed argument and reply conversions.
They leave ticket ownership, admission, sequencing and delivery with
Apple and the engine. These lines belong to Apple and do not enter the
js/value coverage count.

## Files to vendor

Copy the following files unchanged into one directory with the consuming
K module. The public names, field order and field types below are fixed.
A later incompatible layout will have a new name.

| Operation | File | Required siblings |
|---|---|---|
| `Shape::from_plan`, `from_json_text`, `to_json` with compact serialization | [shared/value.lsrk](shared/value.lsrk) | [fields.lsrk](shared/fields.lsrk), [number.lsrk](shared/number.lsrk), [text.lsrk](shared/text.lsrk) from base 007 |
| Pack the type table once from an open plan or builder | [shared/plan_shape.lsrk](shared/plan_shape.lsrk) | [records.lsrk](vendor/plan/records.lsrk), [rows.lsrk](vendor/plan/rows.lsrk), [tables.lsrk](vendor/plan/tables.lsrk) from plan/shared |

Reuse identical siblings already in the consumer directory. Import each
named record directly from its defining file. The two importing examples
are [the small client](oracle/provider.lsrk) and [the plan client](oracle/provider_plan.lsrk).
The latter supplies both a lent table and a builder table. It constructs
a shape and converts a record containing an option and a list in both
directions. Neither client needs a Rust tree to build.

```text
from "value.lsrk" import JvShape, JvResult, jv_shape_from_plan, jv_from_json_text, jv_to_json_text

pub record JvShape:
    root: u32

pub record JvResult:
    status: u32
    size: u32

pub fn jv_shape_from_plan(spec: Slice[u8], root: u32, edit shape: JvShape, edit dst: Slice[u8]) -> JvResult:
pub fn jv_from_json_text(shape: JvShape, spec, s: Slice[u8], edit dst: Slice[u8]) -> JvResult:
pub fn jv_to_json_text(shape: JvShape, spec, s: Slice[u8], edit dst: Slice[u8]) -> JvResult:
```

## Using a live plan

```text
from "plan_shape.lsrk" import jv_plan_spec
from "records.lsrk" import PlanTable, PlanBytes, PlanText

pub fn jv_plan_spec(types, fields: PlanTable, cells: Arena[u64], data: Slice[u8], spans: Arena[PlanText], owned: Arena[u8], edit dst: Slice[u8]) -> u32:
```

1. Pass the admitted types and fields tables, cells, plan bytes and
   string spans. A lent text span indexes data. An owned span indexes
   the builder's byte arena. For a wholly lent plan use an empty owned
   arena. The result is the number of bytes needed in dst. A short
   destination stays unchanged. Retry with that size. The sentinel
   `0xffffffff` means an invalid table, invalid span or allocation
   failure. Keep only the written prefix as the immutable spec.
2. Call `jv_shape_from_plan` with the parameter or reply type ID. On
   success it sets `shape.root` to that ID. An error leaves the previous
   shape untouched. A shape is a handle into this spec. Store its root
   in the Apple call's u32 shape slot and retain the same spec until
   completion or cancellation. The provider retains no pointer.
3. In `wire`, after checking argument count, pass the single argument's
   canonical `Value::to_bytes()` to `jv_to_json_text`. The output is
   compact UTF-8 JSON using serde_json number formatting, sorted keys
   and JSON escapes. Apple supplies `{}` for the zero-parameter branch.
4. In `publish` or a successful `complete`, pass the entire body to
   `jv_from_json_text`. It performs Apple's UTF-8 check, finishes the
   JSON parse and then checks the declared shape. Later duplicate keys
   replace earlier ones. An option field must still be present. Null
   represents None. Success returns the canonical plan value bytes,
   suitable for `plan_value_decode` or the successful reply payload.
   A rejected provider call has no JSON conversion.

### Reading the result

`status == 0` means success. Shape construction writes no payload.
`status == 1` gives the exact UTF-8 error bytes, including the field path,
syntax location, UTF-8 position or plan error where applicable.
`status == 2` with size zero indicates an invalid binary loan or a
resource failure. These cases are outside the typed Rust API.
For status 0 or 1, `size` excludes any terminator. If it exceeds
`dst.len`, nothing was written. Retry the same operation with sufficient
space. Otherwise read exactly the first `size` bytes. All mutable
arguments must be disjoint from every other loan. The provider stages
work in K arenas and releases them on return.

## Binary formats

All words are four-byte little-endian unsigned integers. A spec is a
concatenation of rows, numbered from zero, with no count prefix.
Forward references and shared children are valid. A shape query checks
only the reachable graph for missing children and the plan depth limit
of 64. List maxima and string enum constraints belong to declared
projection. Rust Shape uses plain lists and strings.

| Spec tag byte | Following bytes |
|---|---|
| 0 unit, 1 bool, 2 number, 3 string | None |
| 4 list, 8 option | Child row ID |
| 5 record | Field count, then each child ID, name byte length and UTF-8 name in declaration order |
| 15 missing field range, 16 missing element | None. A missing field name uses length `0xffffffff` and no name bytes |

The value encoding starts with one byte. Tag 0 is followed by eight
little-endian bytes holding the f64 bits, 1 by a zero or one byte, 2 by a length
word and UTF-8 bytes. Unit (3) and None (4) have no payload. Some (5)
has one child. List (6) and record (7) have a count word followed by
that many encoded values. Record values follow declaration order.

## Checks

`./check.sh build` builds the value consumer without Rust. `./check.sh`
checks the published core against the port, compares the copied base
and plan dependencies byte for byte, runs the K clients, compares
generated calls with pinned Rust, and replays the saved provider vectors
on Wasm32. The provider exports are checked separately from the
original crate integration. This evidence does not claim an Apple build.
