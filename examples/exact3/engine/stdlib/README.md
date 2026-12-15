# Plan-free roster

| Rust interface | K counterpart | State and owner |
|---|---|---|
| number, js_round, js_max, js_min | stdlib_round, stdlib_max, stdlib_min | K binary64 arithmetic with raw bits at the boundary |
| parse_number | stdlib_parse_number | K decimal accumulator, stack limbs and optional result |
| at_index, range_count | stdlib_at_index, stdlib_range_count | K returns value and status, including nonfinite error |
| text, is_js_space, length, trim | stdlib_space, stdlib_length, stdlib_trim | K validates UTF-8 and returns offsets into the input or UTF-16 units |
| lowercase_bounded, uppercase_bounded | stdlib_case | K Unicode tables, context and size preflight before publication |
| time, iso_date, iso_day, calendar_diff | stdlib_iso_date, stdlib_iso_day, stdlib_calendar_diff | K checks calendar fields and returns signed values |
| wall_ms, format_time | stdlib_wall_ms, stdlib_format_time | K clips and shifts time, allocates the formatted prefix |

The caller lends input and result storage for one call. K owns temporary values,
all sizing decisions and rejection. The oracle directory contains test scaffolding.

## Reproduction and ABI

From this directory, run `./check.sh` and optionally `./check.sh bench`.
The scripts source the lane environment, use the populated scratch Cargo
registry, and keep generated vectors, bindings and binaries in scratch/stdlib.
The common driver lives at ../wire/oracle. See evidence.json for the pinned
build, counts and commands. The local oracle has 377 lines including the
mutation list, plus 84 lines of Rust adapter, excluded from coverage.
The adapter supplies Rust slices and materializes the returned strings.
Contract types uses the replacement crate. The checked target is native64.
No shipping package changes.

The input and output unsigned words hold binary64 bits. Count status 1
means invalid or absent and 2 indicates nonfinite range input or short
case storage. The latter returns the required size after preflight. A
zero day, -2147483648 day count or difference and canonical NaN wall time
denote invalid results. Invalid formatted time is empty. Length 9 means
short format storage. The caller can release buffers on return. Keep
1 MiB of Wasm stack for the full fixture build.
