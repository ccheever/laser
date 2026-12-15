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
