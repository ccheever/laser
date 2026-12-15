# Forma shared K interfaces

Import the record and functions directly from the module that declares
them. The layout and argument labels below are stable. No handle may
outlive its backing slice. Byte lengths and offsets are little-endian
u32 on both targets. See [the sibling tests](shared/test_origins.lsrk)
for construction, exact capacity, lookup and retry.

## Source groups

[shared/origins.lsrk](shared/origins.lsrk) defines `FormaOrigins`.
Its fields, in order, are `start`, `limit`, `used` and `end`, all u32.
They locate a directory, its maximum and published group counts and
the first free byte. The caller lends the storage. Only K publishes
offsets and advances the record. Use one directory per import.

* `forma_origins_create(start, limit, edit dst)` reserves a count and
  one word per group. It requires room for all these words. It returns
  an empty directory at the requested offset.
* `forma_origins_span(s)` returns the length of the first list in the
  input, including its count. Zero means malformed or incomplete.
* `forma_origins_append(edit book, s, at, edit dst)` copies one group
  beginning at its name. A nonzero return is the next input position.
  Zero means incomplete input or insufficient space. Bytes at and past
  the prior end remain unpublished on failure. A retry can use a larger
  loan containing the old prefix. Use a directory returned by create
  and a writable slice covering its reserved space and prior end.
* `forma_origins_find(book, data, i)` returns the absolute offset of
  group i or zero for a miss. The directory through its published count
  must be readable. At the returned offset are two absolute pointers,
  to the name and to a counted list of report offsets respectively.

The K producer writes a list count, then a name and a counted sequence
of reports per group. Each report contains block, variable, spelling,
an optional token and reason. Strings have a byte length prefix. The
optional token starts with zero for absence or one followed by a
string. These are internal UTF-8 values from a checked reader. The
directory handles lengths and record boundaries. An external byte
reader validates UTF-8 before offering strings.

Run `./shared/check.sh` for the sibling tests and recorded audit.
Run `./shared/check.sh audit origins` for the independent sample.

## Folding

Vendor [shared/folding.lsrk](shared/folding.lsrk) unchanged. Import
`FormaFoldings` and the `forma_folds_` operations used in
[the caller](shared/test_folding.lsrk). This is the result arena for
each design and its override probes. One generation may contain both
admitted and refused probes. The four u32 fields in order are `end`,
`active`, `count` and `errors`. Start with `forma_folds_create()`
and a byte loan of at least four bytes. Grow by copying the committed
prefix through `end`. Every operation on a book uses the same loan.

* `forma_folds_begin(edit book, design, probe, tuples, edit dst)`
  opens a result. Use a stable design ID and the selected override's
  row handle, or zero for the unmodified design. Use distinct pairs.
  A zero return means short storage or a probe already open.
* Feed the admitted checker rows to `forma_folds_value(edit book,
  name, css, kind, tuple, variant, bits, edit dst)` in declaration and
  tuple order. Kind 0 through 8 means color, length, number, box shadow,
  text shadow, duration, easing, type and family. Variant 0 is inherited,
  1 through 5 are px, rem, em, named and base, and 6 is any other
  concrete value. Use the original f64 bits for numeric values and
  duration, zero for nonnumeric values. CSS is the folded spelling.
  An out-of-range kind or tuple fails. Use `forma_folds_icon(edit book,
  name, sf, material, svg, present, edit dst)` for checked icons.
  Bits 0, 1 and 2 mark the optional fields, including present empty
  strings. The mask must fit three bits.
* Call `forma_folds_refuse(edit book, line, col, id, message, edit dst)`
  for each diagnostic in checker order. The first diagnostic replaces
  all tentative rows for this probe. No later value or icon is accepted.
  All three writers return false on short storage or invalid state,
  with the previous rows intact. Retry with a larger loan before
  calling `forma_folds_finish(edit book, edit dst)`. Finish returns
  the published handle or zero if no probe is open.
* `forma_folds_probe(book, data, design, probe)` finds the first sealed
  result for that pair. Its words are end, design ID, probe ID, tuple
  count and error count. A failure has zero tuples. Rows start at
  handle + 20. Their first word points to the next row or the end.
  Offsets are absolute and zero is a miss. Use only handles from
  this generation. Every string below has a u32 byte length.
* `forma_folds_find(data, h, name, tuple, icon)` finds the first
  declaration with this name in the selected namespace. Tuple is
  ignored for icons. Value rows store next, kind, tuple, variant, u64
  bits, name and CSS. Icon rows store next, 9, mask, name, SF Symbols,
  Material and SVG. `forma_folds_timing(data, h, after)` enumerates
  duration and easing rows for tuple zero. Start with zero then pass
  the last returned offset. `forma_folds_error(data, h, i)` finds the
  zero-based error row containing next, line, column, ID and message.

The arena owns publication and lookup. The checker still produces
the values. Use the existing K stages in `check/` and `folding/`
for checking. To stage the checker and all its dependencies as one
K source, run `python3 oracle/production.py folding` from Forma
and redirect its output into the consumer's build directory. The
arena does not implement lower's range policy or AST walk.
