# Diagnostic records for web

Vendor **`shared/diagnostic.lsrk`** unchanged. It has no sibling
dependencies. Version 1 fixes the names, field order, widths and meanings
in that file. Import the three types directly, including the nested ones.
Use the functions needed by the caller. The compiler rejects unused imports.
Keep one tab per indentation level. In this example the first
`id_size` bytes of the pool contain the id and the rest contain the message.

```k
from "diagnostic.lsrk" import Diagnostic, DiagnosticText, DiagnosticRange, diagnostic_new, diagnostic_sort, diagnostic_render

pub fn format_one(id_size: u32, pool: Slice[u8], edit dst: Slice[u8]) -> i64:
	facets no_gc, fuel
	var rows: FixedArray[Diagnostic,1]=fixed_new()
	if id_size>pool.len: return -1
	let id=DiagnosticText(offset: 0,size: id_size)
	let message=DiagnosticText(offset: id_size,size: pool.len-id_size)
	rows[0]=diagnostic_new(id:,class: 1,severity: 1,message:)
	if not diagnostic_sort(edit rows: rows.as_mut_slice(),pool:): return -1
	return diagnostic_render(rows: rows.as_slice(),pool:,edit dst:)
```

The caller owns one byte pool and a dense live slice of rows. Keep all
referenced bytes live through the last call. Each text span contains a u32
byte offset and length. Supply UTF-8 for text. `diagnostic_none()` returns
the absent span (offset 0xffffffff, size zero). A zero size at any valid
offset denotes a present empty value. File absence denotes no range.
Range start and end are byte offsets in the source file. Line and column
are one-based. All four positions are u64.

| Operation | Contract |
|---|---|
| `diagnostic_new(id, class, severity, message)` | Returns a row with no optional fields. Class 1–4 means finding, usage, environment, internal. Severity 1–2 means error, warning. |
| `diagnostic_put(edit rows, index, value)` | Install or replace a row. Out of bounds returns false without an edit. |
| `diagnostic_find(rows, pool, id)` | First index matching the supplied id bytes, or rows.len. |
| `diagnostic_sort(edit rows, pool)` | Stable ascending order by (id, message, actual), exactly as in web/src/lib.rs. None precedes Some. Checks all sort spans before editing. |
| `diagnostic_render(rows, pool, edit dst)` | Concatenates exact-diag terminal output in supplied order. Returns byte count or −1 for invalid required spans, tags, argv frames or short storage. Discard partial output on failure. |

Set optional fields on a local row and put it back. Host selects fact,
related.file selects note, and fix selects the command. For argv use a
span over consecutive little-endian u32 length and argument byte pairs.
An empty list has a present zero-length span. Applicability 1–3 selects
machine-applicable, possibly-wrong or none. Absent doc uses the default
diagnostic URL. The embedded title lookup follows the pinned catalogue.
Unregistered web ids render with an empty title.

This projection covers web's primary range, expected, actual, lost, host
fact, one related location, one command fix and doc override. Use the
full diagnostic tree interface in the crate for edit fixes, repeated
related locations or fixes, and nested consequences. The cross-module
client is in `oracle/shared/client.lsrk`.

For a partially filled fixed array use `diagnostic_sort_prefix`,
`diagnostic_find_prefix` or `diagnostic_render_prefix`. Their first argument
is the live u32 count. All other arguments follow the corresponding
whole-slice operation. An unsuccessful lookup returns the live count.
Counts above capacity return false, rows.len or −1 respectively.
When replacing the id of an existing record, store the previous doc
explicitly if it must keep the link chosen at construction.

`check.sh` runs the importing client on native64 and Wasm and compares
one million generated lists with the pinned Rust renderer. To replay
the client alone use `bash oracle/shared/check.sh` in the crate.
