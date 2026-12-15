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

## Stable types for contract/lower

Vendor [shared/inferred.lsrk](shared/inferred.lsrk) unchanged. It has
no sibling dependencies. Import `CtInferred`, `ct_ty_create`,
`ct_ty_intern`, `ct_ty_find` and `ct_ty_coercion`. The owner lends
a u32 table of 3 + 4 × capacity words and a separate u32 edge array.
Initialize once per generation. Preserve both prefixes when growing.
IDs are zero-based and immutable. Interning equal types returns the
original ID even at capacity. Edit the table only through intern.
An insertion returns 4294967295 for insufficient space or 4294967293
for invalid input. Never publish either as a successful ID.

`CtInferred` has seven u32 fields in order, `generation`, `status`,
`ty`, `tag`, `first`, `count`, `aux`. Pass the generation and ID to
`ct_ty_find`. Status 0 means absent (ID 4294967295), 1 failed
inference (4294967294), 2 present and 3 invalid or stale. Unknown
is a present type with tag 12. Use the same name IDs everywhere in
one generation. Tag 1 stores entity in `first` and carrier in `aux`
(0 string, 1 number). Tags 2 and 10 use `first` for a name. Tags 7
through 9 use a child ID and 9 also stores the bound in `aux`.
Tag 0 takes ordered member name IDs. Tag 11 takes ordered parameter
IDs, with `first` set to 0 for known arity or 4294967295 for a
wildcard. For vectors the result uses `first` and `count` as an
edge range. Unused inputs are zero and unused item slices empty.

`ct_ty_coercion(have:, want:)` returns 1 for canonical ToString
only at a number-to-string boundary with the same entity, 0 for
no conversion, 2 for a failed result, 3 for invalid or cross-file
input and 4 for absence. Type checking still decides assignability.
See [test_inferred.lsrk](shared/test_inferred.lsrk).

## Checked lexical scopes for contract/lower

Vendor [shared/lexical.lsrk](shared/lexical.lsrk) unchanged. It has
no dependencies. Import `CtResolution`, `ct_scope_create`,
`ct_scope_child`, `ct_scope_edit` and `ct_scope_resolve`.
Use u32 loans of 3 + 4 × frames and 4 × bindings. Both buffers
stay on the file generation that owns the spelling and type IDs.

1. `ct_scope_create` makes frame 0. Append declarations with
   `ct_scope_edit` at zero-based positions in source order. Reusing
   a position replaces that declaration. A false result changes
   nothing. A type ID must denote a present inferred type.
2. `ct_scope_child` takes a parent frame ID and kind (0 ordinary,
   1 region, 2 call). The new frame becomes the only editable frame.
   An older frame remains available for lookup or a sibling branch.
   The result is the new scope ID, 4294967295 for capacity, or
   4294967293 for invalid input.
3. `ct_scope_resolve` looks up a spelling ID from the supplied scope.
   It returns the first declaration in the innermost matching frame.
   The seven u32 fields of `CtResolution` are `generation`, `status`,
   `scope`, `frame`, `kind`, `index` and `ty`. Status 2 is a match,
   0 is unbound and 3 is invalid. Only read the last four fields on
   a match. Kinds 0 through 10 are Slot, Derive, Resource, Mutation,
   Action, Prop, Param, Item, Index, Bound and Local. For Item, Index
   and Bound the index counts intervening regions. For the others it
   is the declaration ID. Use `ct_ty_find` to read the type.

[The sibling tests](shared/test_lexical.lsrk) cover all eleven kinds,
a call nested inside a local, duplicate names, sibling isolation,
retyping, branch depth, exhausted buffers and stale generations.
