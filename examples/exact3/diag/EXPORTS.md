# Stable diagnostic exports

| Caller | K records and operations | Files to vendor from diag |
|---|---|---|
| session (edit, handles) | Diagnostic, Fix, Range, command and edit builders, checked finding or verdict list | `shared/findings.lsrk` and `vendor/base/text.lsrk` |
| cli (check, check_admit) | The same Diagnostic, Fix and Range, Related, FileEdit, Replacement, ordered lists and location lookup | `shared/findings.lsrk` and `vendor/base/text.lsrk` |
| web | Diagnostic, DiagnosticRange, DiagnosticText, stable ordering and terminal formatting | `shared/diagnostic.lsrk` |

## Session and CLI findings v1

Place `findings.lsrk` beside `text.lsrk` from base snapshot 007. Reuse an
identical copy already in the build. Import the record types, including
the nested types, and the functions the client uses. Web's projection
has its own layout. Import only one module's `Diagnostic` into a scope.
The public names, field order, widths and meanings in each module are fixed.

The producer owns one byte pool and the row tables. A `DiagText` borrows
UTF-8 bytes at u32 `offset` for u32 `size` bytes. `finding_none()` is
(0xffffffff, 0). Zero bytes at a valid offset represent a present empty
string. A `DiagList` borrows `count` consecutive rows starting at `first`
(both u32). Preserve all live indices and bytes across growth. There
are no retained pointers or fixed limits on the number of list items.

* `finding_new(id, class, severity, message)` takes two spans and the
  catalogue tags. Classes 1 through 4 mean finding, usage, environment
  and internal. Severities 1 and 2 mean error and warning. Lists start
  empty. Set lost, expected, actual and doc on the returned value.
  Set host and fact together. Absent doc projects as `diag/REFERENCE.md#`
  plus the current id. To preserve a previous link on id replacement,
  supply that link explicitly.
* `range_in_text(file, text, start, end)` takes a file span, a source
  byte slice and u64 endpoints. It clamps to scalar boundaries and raises
  the end to the start if needed. Invalid UTF-8 yields `finding_no_range()`.
  Set `d.range` directly. To transfer a computed range use
  `Range(file:,start:,end:,line:,column:)`. All four positions are u64.
  Offsets count bytes. Lines and scalar columns start at one. Only LF
  advances the line. An absent file clears the primary range.
* For admission, pass the first sorted site as the primary range and
  append the rest with `finding_related(edit d, edit related, range, note)`.
  `finding_has_range(d, related, pool, range)` checks the primary and
  related sites. `finding_same_range(pool, a, b)` compares all positions
  and displayed path bytes. Absent locations never match.
* `fix_command(title, applicability, argv)` selects kind 2 with items in
  the DiagText argument table. `fix_edit(title, applicability, files)`
  selects kind 1 with items in the FileEdit table. Applicability 1 through
  3 means machine-applicable, possibly-wrong and none. Each FileEdit has
  a file and revision span and a list of Replacement rows with u64 start
  and end and a text span. `finding_fix(edit d, edit fixes, value)`
  appends either kind in order.
* For each append, set the list's first index to the start of the reserved
  region before the first call. Lend a table prefix ending at the region's
  exclusive limit. A full or invalid region returns false without editing
  the row or table. Already populated lists can be assigned directly.
  `finding_put(edit rows, index, value)` inserts or replaces within the
  loan, returning false on a miss. `finding_find(rows, pool, id)` takes
  a live row slice and id bytes and returns the first index or rows.len.
* `findings_json(roots, array, pool, rows, related, fixes, argv, files,
  replacements, edit stack, edit dst)` writes compact exact-diag JSON.
  Set array to false for one object (exactly one root) or true for an
  ordered list. Each consequences list indexes the same Diagnostic table.
  Lend one u32 stack word per open ancestor. Success returns the byte
  length. Discard output on −1 for invalid spans, UTF-8, tags, host/fact
  pairs, lists, cycles, insufficient stack or short output. Validation
  covers the reachable payload. Revision and edit applicability checks
  belong to the edit planner.

[The importing client](oracle/findings/client.lsrk) shows a complete
construction with nonzero list bases. Run `bash oracle/findings/check.sh`
for the K replay. The full crate check also compares a million payloads
with the pinned Rust builders.

## Diagnostic records for web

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
