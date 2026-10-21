# MoonBit SQLite snapshot reader

A working read-only SQLite file-format experiment for Fire. The user requested
the implementation, a development diary, and an analysis of what we learned.
This implements no Fire compiler or production database.

- [Development diary](DIARY.md), plus [core](core-diary.md) and [fixture](fixtures-diary.md) lane diaries.
- [Findings and limits](REPORT.md).
- [Research LLP 0003.006](../../llp/0003.006-moonbit.research.md), including measured results and lessons for Fire's four goals.
- [Recorded run](evidence/results.json) and [toolchain receipt](toolchain.json).

## Run

Requires Node.js 24+, Python 3.9+ with sqlite3, and a C compiler for MoonBit's
native tests. The browser test uses an installed Google Chrome on macOS. Set
CHROME_PATH to another Chrome/Chromium executable, or install Playwright's
browser with `npx playwright install chromium` on other hosts.

```sh
cd experiments/moonbit-sqlite
npm ci
npm run bootstrap
npm test
node inspect.mjs generated/fixtures/primitives.sqlite js
node inspect.mjs generated/fixtures/primitives.sqlite wasm
npm run demo
```

Open http://localhost:8765 after starting the demo. Pick a checkpointed SQLite
database and select JavaScript or WebAssembly. Both use the same MoonBit core.
The file picker performs the read when a file is selected; select it again after
changing backend. Files stay in the local browser.

The SDK is installed under ignored .tools/, without changing HOME, PATH in your
shell configuration, or user-global skills. Upstream's download URL is mutable
latest; the observed version and archive hashes are recorded. An existing SDK
is reused. `python3 bootstrap.py --refresh` explicitly opts into updating it;
retain .tools/cache/ archives to reproduce the installed SDK. Other hosts or a
future download may have different versions and results.

`npm test` generates real SQLite fixtures, tests the core on JS/Wasm-GC/native,
validates the TypeScript adapter in Node and a fresh headless browser profile,
runs seeded malformed-input probes, and records build/runtime measurements.
Outputs and detailed logs are under ignored generated/. The browser screenshot
is generated/demo.png. No new repository-wide CI gate was added.

## Supported contract

- Snapshot bytes, up to 16 MiB; rollback-format read/write header version 1.
- Standard SQLite page sizes 512–65536, UTF-8, ordinary rowid-table B-trees,
  interior pages, and overflow records.
- Schema metadata includes tables, indexes, views, and triggers. Only table
  records are scanned; indexes, triggers, and views are not executed.
- All signed SQLite integer widths and 64-bit rowids, finite reals, NULL, valid
  UTF-8 text including astral/NUL characters, and blobs.
- At most 1 MiB per record payload, 100,000 total rows including schema,
  32,768 fields per record, 500,000 total fields, and B-tree depth 64.
- Errors use explicit invalid, unsupported, or limit envelopes. No partial
  successful snapshot is returned if a table cannot be read.

The result exposes **physical stored records**. Rowids and integer cells are
decimal strings, avoiding JavaScript's precision limit. Blobs use lowercase hex.
An INTEGER PRIMARY KEY alias has a NULL placeholder in values and its value in
rowid. SQL defaults for subsequently added columns and REAL-affinity coercion
are not reconstructed. This is not equivalent to SELECT *.

The input must be a consistent snapshot made using SQLite's backup API or an
otherwise correctly checkpointed, quiescent database. The reader cannot see a
missing hot journal or WAL sidecar through a bytes-only API. Checking a header
does not certify that an arbitrary live database file is a complete snapshot.
The caller must not concurrently mutate the input bytes during a read.

Unsupported: SQL execution, writes, transactions/recovery, UTF-16, virtual tables,
WITHOUT ROWID tables, and non-finite REAL values. Malformed UTF-8 text is rejected
as invalid under this reader's Unicode policy, although SQLite can store it. Finite
JSON numbers are an experiment ABI choice, not SQLite's complete value domain.
The parser validates bounds, selected headers, record sizes, ordering, page
ownership, and overlapping cells/freeblocks; it is not SQLite integrity_check.

## Boundary and measurements

The JS adapter passes a Uint8Array. The Wasm-GC adapter currently hex-encodes
input and uses JS string builtins; this incurs a deliberate copy/encoding cost
and requires that host feature. Output is JSON text on both paths, parsed and
checked by a typed TypeScript adapter. This is a simple portable prototype ABI,
not zero-copy or seamless generated object interoperation.

The fixture oracle uses Python sqlite3 SELECT/PRAGMA and normalizes only the
documented rowid-alias placeholder. SQL queries are not used to implement the
MoonBit parser. Valid fixtures are checked with SQLite integrity_check; selected
corruptions retain independent SQLite reference probes in the fixture manifest:
eight fail integrity_check, while the invalid-UTF-8 case passes SQLite integrity
and bytes queries and fails Python string decoding. Mutation acceptance alone is
not classified as a correctness failure because unused file bytes can change.

See [SQLite's file-format specification](https://sqlite.org/fileformat.html)
and [MoonBit's FFI documentation](https://docs.moonbitlang.com/en/stable/language/ffi.html).
