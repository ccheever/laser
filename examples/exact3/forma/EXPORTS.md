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

## Design

Vendor [shared/design.lsrk](shared/design.lsrk) and its parser sibling.
From Forma run `python3 oracle/vendor.py "$destination"`. This stages
the unchanged shared sources and builds `forma_parser.lsrk` from the
same grammar, schema and base dependencies as the production library.
Only the sibling modules are needed at runtime. A consumer joining
everything into one source can use the parser already present in
`python3 oracle/production.py folding` and omit the import line.
The [consumer tests](shared/test_design.lsrk) use the sibling form.

`FormaDesignRows` stores four u32 fields in order, `end`, `app_end`,
`sources` and `probes`. Call `forma_design_create()` and lend a byte
slice with at least four bytes. Ingest the optional application first
and packages in source order. The first row is at 4 and each row's
first word links to the next or `end`. Keys are offsets, zero is absent.
Keep the source bytes in the loan until all users finish.

* `forma_design_parse(edit book, src, home, source, band, edit lines,
  edit words, edit tmp, edit parsed, edit dst)` runs Forma's UTF-8
  parser. Supply six u32 per physical line, at least `src.len+1`
  words, scratch of at least `max(48,src.len)` bytes and independent
  writable grammar and result buffers. The high word returns 0 on
  success, 1 for grammar diagnostics in `parsed`, 2 for a short
  loan, 3 for unsupported size or source order. The low word gives
  the occupied prefix in `parsed`. A failed merge leaves the book
  and all previous rows unchanged. Grow the loan, copy the prior
  prefix and retry. `source` is the original source ID and `home`
  is the identity prefix before `#`. Use band zero for the app and
  lower's nonzero line band for each package.
* For package admission, use the parser's `forma_parse` directly,
  apply lower's namespace, permitted-block and package-count rules
  and call `forma_design_merge(edit book, s, home, source, band,
  edit dst)` with the successful grammar stream. Its result is the
  unshifted status. This entry takes only a trusted parser result.
  The app shadows whole package tokens and icons including `when`
  rows. Other package declarations remain ordered, with components
  available for resolution. The source headers retain their names.
* Each row contains next, source, band, parent, header and then the
  unmodified grammar row at +20. Its size, tag, original line and
  original column occupy +20, +24, +28 and +32. A header has one
  additional length-prefixed home after the grammar row. Add the
  band to the original line only at the diagnostic boundary.
  `forma_design_find(book, data, tag, name)` finds the first named
  declaration. Tags 1 through 11 denote header, axis, dial, token,
  icon, params entry, exports marker, component, component parameter,
  export and when. The marker and when are unnamed. A component
  parameter points to its component and a when points to its token.
* `forma_design_resolve(book, data, name)` resolves a component
  parameter by `home#Component.param` or unique `Component.param`.
  A shared short name returns 0xfffffffe when the requested parameter
  exists. A missing declaration returns zero. Lower retains its own
  additional contract declarations and package validation.
* `forma_design_probe(book, data, i)` returns the zero-based override
  in declaration order, including the base and every when.
  `forma_design_select(data, row, chosen)` applies a slice of such
  handles without modifying the merged design. For an overridden
  entry read the original name at `row` and the value at the returned
  row. Skip a when if the result is zero. Other entries retain their
  whens. The first choice per entry wins. `forma_design_value(data,
  row)` returns the offset of the value column followed by a counted
  string, or zero if the row carries no value. Read the value line
  and source ID from this same row. Use the selected handle as the
  key to `forma_folds_begin` for an individual probe.

The shared check runs a [two-module consumer](oracle/handoff.py).
It merges app and package text, resolves the full and short component
names, selects the base and both conditional overrides, and retains
the checker replies by probe. The [public Rust example](shared/oracle/handoff.rs)
supplies the callback inputs and independent value reads. The themes
check regenerates the example on stock and on K-backed Forma and
rejects any difference from [the recorded replies](shared/oracle/handoff.json).
This does not port the contract AST visitor or replace lower's caller.
