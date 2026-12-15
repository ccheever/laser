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
