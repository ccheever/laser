# MoonBit core diary

2026-10-21T07:13Z — [observed] Read root AGENTS, rules, scope fence,
`style`, `llp-orient`, root LLP, foundation/current inventory and the target
interop draft. Foundation is empty; no implemented Fire design constrains this
standalone experiment. The user-authorized experiment does not implement Fire.

2026-10-21T07:13Z — [observed] The first `moon version` failed with permission
denied while the parent was installing the toolchain. Repeating after extraction
completed reported moon 0.1.20261020 (2284bd2). No code had been compiled yet.

2026-10-21T07:14Z — [inferred] Initial plan: explicit checked offsets, iterative
B-tree traversal, global page ownership, bounded payload and row counts, signed
Int64 for exact integers, and JSON as the cross-target ABI. Physical record
fields avoid inventing SQL semantics (rowid aliases stay NULL; added-column
defaults and logical REAL affinity are not reconstructed).

2026-10-21T07:14Z — [observed] Consulted SQLite's authoritative
[file format](https://sqlite.org/fileformat.html) and local installed MoonBit
core `.mbti` interfaces before implementation. The protocol requires finite
JSON numbers; non-finite stored reals will be explicitly unsupported.

2026-10-21T07:15Z — [observed] First `moon check --target js` rejected legacy
`moon.mod.json`: this installed compiler requires `moon.mod`. Ran `moon fmt`,
which migrated both module and package manifests. The next check found my
incorrect assumption that `Bytes` is mutable (three `op_set` errors) and an
infix `if` expression requiring parentheses (with cascading scope errors).
Read the actual `Bytes` interface, constructed through mutable `Array[Byte]`,
then froze to `Bytes`. The third check completed with zero errors and one
unused-json-import warning. This was two repair rounds, not three successful
compilations. The unused production import was removed.

2026-10-21T07:16Z — [observed] The first JS build succeeded. My first ad hoc
test import assumed old `target/...` output and failed with module-not-found.
`moon build --help` and the filesystem showed the current default is
`_build/js/debug/build/moonbit-sqlite.js`. Running the actual artifact passed
18 of 21 initial structural comparisons. All three mismatches were a
transport disagreement: the fixture manifest used blob `value`, while the
agreed core ABI used blob `hex`. Reported that to the coordinating lane;
the independent fixture lane corrected the field name without changing
SQLite-returned bytes. No parser result was used to supply expected data.

2026-10-21T07:16Z — [observed] Wasm-GC release compilation succeeded after
adding `inspect_hex` export and `use-js-builtin-string`. The exported function
successfully read the mutation-base fixture through Node's actual
`WebAssembly.instantiate`, with `builtins: ["js-string"]` and
`importedStringConstants: "_"`. No host database implementation is imported.
Native `moon build` attempted to link this library package as an executable
and failed at missing `_main`. The agreed native execution route is generated
fixture tests and three focused white-box tests, which need no product I/O.

2026-10-21T07:17Z — [observed] Three source tests passed on native, JS, and
Wasm-GC. They cover nine-byte signed rowids, each signed serial width, constants,
IEEE-754 conversion, malformed varints, public malformed-input boundaries,
reserved serial types, and strict UTF-8 rejection. Native runtime archive
creation printed platform-specific empty-object libtool warnings; execution
still reported three passed, zero failed. Test-only `@json` import is prepared
for the coordinator's generated corpus tests and is temporarily unused until
those are generated.

2026-10-21T07:18Z — [observed] All 21 fixtures passed the actual JS release
artifact after the fixture protocol correction. Added limits of 32,768 fields
per record and 500,000 total fields: input/payload/row limits alone allow many
NULL fields and do not bound decoded object counts tightly. Encoding zero or
schema-format zero now requires an empty schema. Reported a separate fixture
coverage error: strings spelling `U0001f680` do not exercise an astral Unicode
code point, despite the fixture diary's claim. Requested a fixture-lane repair.

2026-10-21T07:20Z — [observed] Replaced per-byte hexadecimal string allocation
with a `StringBuilder` after reading its installed interface. Reran native
unit tests (three passed). A deterministic JS safety probe applied 1,024 seeded
byte mutations/truncations to the one-row fixture; all calls returned parsed
envelopes with no uncaught exception (535 accepted, 489 rejected). Acceptance
can reflect mutations in unused data and is not an integrity verdict. The seed
and aggregate are in `generated/logs/core/mutation-safety.log`; this small probe
does not establish safety for all malformed SQLite files.

Compiler and test logs are retained under `generated/logs/core/` (ignored
artifacts). Initial shell transcripts are `moonbit-core-*`; subsequent runs use
`test-*.log` and `build-js-release.log`. Commands that displayed captured logs
used `cat` after the compiler; the compiler's own completion/error text, rather
than that shell's final exit status, is the evidence above.

## Reader boundary

[observed] The core follows the SQLite file-format page, overflow, varint and
record rules. It checks bounds, page reuse/cycles, monotone rowids, cell and
freeblock overlap, basic headers, and limits. It does not perform the complete
SQLite `integrity_check`: skipped index/freelist/pointer-map pages, separator
keys against subtree maxima, and all free-space accounting are outside this
bounded scan. A complete snapshot must be obtained by the host; this code
cannot discover an external hot rollback journal, and rejects WAL headers.

[observed] The ABI returns stored physical fields in B-tree rowid order, schema
entries in schema-rowid order, and tables in that schema order. A rowid alias
slot stays NULL, missing added columns stay absent, and REAL affinity is not
applied to integer serial storage. There is no SQL execution, SQL parsing,
index scan, write path, recovery, UTF-16 decoding, virtual-table execution or
WITHOUT ROWID scan. UTF-8 is strict and preserves initial U+FEFF as data.
Non-finite REALs are explicitly unsupported because the result ABI is JSON.

[inferred] This is enough to test one real cross-target byte-parsing workload;
it supplies no evidence that Fire's proposed semantics or toolchain exist.
