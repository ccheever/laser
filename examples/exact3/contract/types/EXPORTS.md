# Shared Contract type operations

Use the files below as siblings, importing each named type from
its defining file. Public record layouts stay fixed. The original
[handle schema](shared.lsrk) remains available to existing consumers.
No handle or byte range crosses its check's lifetime.

## Type payloads

[shared/type_rows.lsrk](shared/type_rows.lsrk) supplies `CtTypeRow`.
The four words are `tag`, `start`, `count` and `aux`, all `u32`.
Offsets are absolute in the borrowed input. A returned word count
excludes uninitialized capacity.

| Operation | Contract |
|---|---|
| `ct_type_create` | Construct one row with a tag from 0 to 13. |
| `ct_type_edit` | Write a row at a word offset with four words available. |
| `ct_type_find` | Read a row at a word offset with four words available. |
| `ct_type_decode` | Pass a bounded start and byte length, plus editable word storage. Read the returned prefix only on success. Retry 4294967294 with more space. Discard malformed input on 4294967295. |

The payload is a preorder forest. Lengths, arities and limits use
little-endian u32 words. Tag 0 has an enum arity and length-prefixed
UTF-8 names, projected as tag 13 rows. Tags 1, 2 and 10 have a name.
Tag 1 adds a carrier byte in `aux`. Tags 3 through 6 mean number,
string, bool and unit. Tags 7 through 9 have one child for option,
list and bounded list. The last stores its limit in `aux` before its
child. Tag 11 has a presence byte in `aux` and, when present, an
arity and that many child types. Tag 12 means unknown. Named rows
use `start` and `count` for byte ranges. Containers use `count` for
arity. The encoder supplies valid UTF-8. A tag 13 byte in the input
is invalid. [Sibling tests](shared/test_types.lsrk) cover exact-fit
storage, nested and empty arguments, malformed counts and truncation.
