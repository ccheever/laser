# Stable difftest K interfaces

Copy the listed files unchanged as siblings. Import a record from its
defining file. Keep IDs within the current session. A published layout
is permanent. New layouts get new names. The frozen v1 declarations
in [shared.lsrk](shared.lsrk) remain at the crate root.

## Ordered strings

Import [strings.lsrk](shared/strings.lsrk). `DtStrings(start: u32, end: u32)`
is a half-open range within one caller loan. Its elements have a four-byte
little-endian length and that many bytes. There is no terminator or
implicit Unicode normalization. Handles survive growth if the prefix
is retained. Publish only the range returned by a successful operation.

| Function | Contract |
|---|---|
| `dt_strings_new(at)` | Empty cursor at the requested offset. |
| `dt_strings_push(edit data, edit rows, value)` | Append, preserving duplicates. Short storage returns false with both arguments unchanged. |
| `dt_strings_include(edit data, edit rows, value)` | Append on first occurrence only. Duplicate is success even when full. |
| `dt_strings_find(data, rows, value)` | First zero-based index or 0xffffffff on a miss or malformed prefix. |
| `dt_strings_next(data, edit rows)` | Return the unframed byte range, advance the cursor. Exhaustion and truncation return two 0xffffffff fields without consuming input. |
| `dt_strings_close(edit data, edit rows, inner)` | Patch a reserved empty final frame with the length of the adjacent nested list and publish its end. False leaves both arguments unchanged. |

Each cursor passed with storage requires `start <= end <= data.len`.
Use a well-framed live prefix for insertion and membership. Close only
a placeholder created with an empty push. Copy a cursor to traverse
without consuming it. Drop the loan to release all entries.
