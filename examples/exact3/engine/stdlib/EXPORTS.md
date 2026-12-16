# Arithmetic trials for semantics/difftest

Vendor **[shared/stdlib_trials.lsrk](shared/stdlib_trials.lsrk)** unchanged
beside the importing K file. This one file supplies the five exact-stdlib
operations that `semantics/difftest/src/arith.rs` uses. It has no sibling
dependencies, host calls or retained state. The names, field order, types
and argument labels below are fixed for version 1.

## Calling the six-result operation

With the consumer's `semantic_rows.lsrk` available, resolve its three
text handles to UTF-8 slices and pass the original binary64 operand words.

```k
from "semantic_rows.lsrk" import DtArithmeticCase
from "stdlib_trials.lsrk" import StdlibTrial, stdlib_trial

fn read_case(c: DtArithmeticCase, numeral,from_text,to_text: Slice[u8]) -> StdlibTrial:
	return stdlib_trial(a_bits: c.a_bits, b_bits: c.b_bits, numeral:, from_text:, to_text:)
```

The difftest row module also declares arena operations. When importing
it in a Wasm build, use the default linker settings. The compiler rejects
custom linker arguments for graphs with cross-module arena loans.

The caller owns the input bytes for the duration of the call. The result
is a copyable numeric row. The six values correspond to `max`, `min`,
`round`, `parseNumber`, `years` and `months` in the consumer's operation
list. Treat numeric words as bits. The aggregate preserves signed zero
and returns `0x7ff8000000000000` for every NaN, matching `arith::canon`.

| Result | Meaning |
|---|---|
| `max_bits`, `min_bits` | JavaScript extrema of both inputs |
| `round_bits` | JavaScript rounding of the first operand, with ties toward positive infinity |
| `parse_bits`, `parse_status` | Status 0 supplies finite binary64 bits. Status 1 means `none` and the word is zero. |
| `years`, `months` | Signed completed calendar units from the first date to the second. Both are `-2147483648` for an invalid date. |

The date and numeral results are independent. Dates use the exact
`YYYY-MM-DD` grammar, including year 0000. For the individual functions,
`stdlib_parse_number` returns the same word and status in `StdlibCount`.
Pass `months: false` for years or `months: true` for months. The individual
`stdlib_round` preserves input NaN bits, so use the aggregate for canonical
trial output. Formatting the resulting words and `none` belongs to the
consumer.

## Frozen declarations

```k
pub record StdlibCount:
	value: u64
	status: u32

pub fn stdlib_round(bits: u64) -> u64:
pub fn stdlib_max(a,b: u64) -> u64:
pub fn stdlib_min(a,b: u64) -> u64:
pub fn stdlib_parse_number(s: Slice[u8]) -> StdlibCount:
pub fn stdlib_calendar_diff(a,b: Slice[u8], months: bool) -> i64:

pub record StdlibTrial:
	max_bits: u64
	min_bits: u64
	round_bits: u64
	parse_bits: u64
	parse_status: u32
	years: i64
	months: i64

pub fn stdlib_trial(a_bits,b_bits: u64, numeral,from_text,to_text: Slice[u8]) -> StdlibTrial:
```

Run `./check.sh k` to check the frozen declarations, regenerate the module
from the tested K sources, compare its bytes and run a separate importer.
The full `./check.sh` also compares one million seeded arithmetic cases
from the pinned difftest generator with unmodified exact-stdlib.
