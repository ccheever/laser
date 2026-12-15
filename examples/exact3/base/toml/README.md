# TOML 1.1 reader

The reference is toml 1.2.3+spec-1.1.0, toml_parser 1.1.7 and
toml_datetime 1.1.3 at the Exact3 lock. The target is document reading
as Value or Table with default features. Search the Rust tree with
`rg 'toml::|use toml' -g '*.rs'` and follow inferred Table and Value
methods in the callers, including piece-table, loop and engine/carrier.
Writing and editing uses are listed separately so they cannot earn parser credit.

| Rust item used by Exact3 | K counterpart and state owner |
|---|---|
| toml::from_str, Table::from_str | base_toml(s, edit events, edit text) borrows UTF-8, K validates and fills caller storage |
| de::Error::span, Display and its translate_position | Negative return locates the first error. base_toml_position(s, index) packs zero-based line above column. Caller owns diagnostic wording |
| Spanned::span, get_ref | Event value range and typed payload, retained by caller |
| Value::Table, as_table, is_table | Table event with direct child links |
| Value::Array, as_array, is_array | Array event with ordered children |
| Value::String, as_str | Decoded byte range in text |
| Value::Boolean, as_bool, as_integer | Event tag and bits |
| Value::get, Index, Table::get, Index, contains_key | base_toml_get(events, text, parent, key) or walk ordered children for indices |
| Table and map::Map keys, values, iter, into_iter, len, is_empty | Walk event links in document order. Caller owns any sorted view |
| Value::try_into, serde Deserialize | Consumer selects fields and validates types using events. No generic serde interpreter |
| Table::new, from_iter, insert, remove, get_mut, iter_mut, retain, IndexMut, Value::get_mut, as_table_mut, as_array_mut, IndexMut | Outside reader. Caller owns any editable copy |
| toml::to_string, Value::from, try_from, Display, toml! | Outside reader. Rust owns serialization and macro expansion |

Only the caller can publish or release buffers. A negative result or a trap
discards all writes. Each call starts fresh, including retries. No heap,
persistent cursor or host callback. Offsets and lengths are u32.

## Using the reader

Stage reader.lsrk, position.lsrk and vendor/base/{text,number}.lsrk as
siblings. The two dependencies are identical to base snapshot 002. Native
K can then use the imports in [oracle/imports.lsrk](oracle/imports.lsrk).
For explicit targets concatenate text, number, position and reader in that
order, dropping the import lines. Include each shared dependency once.

Pass distinct buffers. `text` needs s.len bytes. Each event uses 13 u32
words. A conservative reservation is 13 × (s.len + 2) words, subject
to the u32 slice limit. Use checked u64 sizing in the caller or start
smaller and retry on capacity refusal. No zeroing is needed.
`base_toml` returns an i64.

* Positive results give the number of **words** to publish, including
  the root at offset zero. Publish only the text windows referenced by
  events. Other bytes can contain old data or temporary digits.
* −1 through −4294967296 mean failure at byte `-1 - result`. This may
  equal s.len. Invalid UTF-8 reports valid_up_to. Error ends, descriptions
  and serde paths are outside the contract.
* −4294967297 means short storage. −4294967298 represents a Rust error
  with no span, including the 81-component path case.

Read each row at a word offset `n`. All ranges are half open.

| Word relative to n | Meaning |
|---|---|
| 0 | Kind |
| 1 | Parent offset |
| 2, 3 | Key range in s. Both zero for array elements and root |
| 4 | Decoded key length in text starting at word 2's byte offset |
| 5, 6 | Value range in s, including delimiters. A table header spans its brackets. Implicit tables span their key. The root spans the whole input |
| 7 | String length in text starting at word 5's byte offset, or packed date |
| 8, 9 | Low and high words of numeric bits, Boolean 0 or 1, or time fields |
| 10, 11, 12 | First child, next sibling, last child. Zero ends a chain |

Kinds 1 through 4 are explicit or root table, implicit parent, dotted
parent and inline table. Kinds 5 and 6 are array and array of tables.
Each double header adds a table under kind 6. Kinds 7, 8 and 9 are i64
two's complement, binary64 and Boolean. Kind 14 is UTF-8 text. Events
appear in creation order. A later header can promote an implicit table
in place. Follow links for children since tables can gain children later.
`base_toml_get` takes an unquoted UTF-8 key and returns the child offset
or zero. Use a table parent and pass the published prefix.

Kinds 10 to 13 are date, local time, local datetime and offset datetime.
Word 7 packs year, month and day at shifts 16, 8 and 0. Word 8 holds hour
in bits 0–4, minute in 5–10 and second plus one in 11–17. Bits 30–31
give 0 local, 1 Z or 2 numeric offset. In the last case subtract 1440
from bits 18–29 for signed minutes. Word 9 stores nanoseconds plus one.
Zero represents absent seconds or fraction. Use the source range for
the original case, decimal precision and offset spelling.

## Mapping a derive

For the piece-table shape `Vec<Piece>`, look up `piece` under root,
check for kind 5 or 6, then follow words 10 and 11. Require a table
at every element. Here is a K projection of one required signed field.

```
fn piece_ceiling(e: Slice[u32], text: Slice[u8], row: u32, edit dst: Slice[u64]) -> bool:
	facets fuel
	let n=base_toml_get(events: e, text:, parent: row, key: b"ceiling")
	if n==0 or e[n]!=7 or dst.len==0: return false
	dst[0]=as_u64(e[n+8])|(as_u64(e[n+9])<<32)
	return true
```

For an optional ceiling, handle zero separately and set the presence
bit only after type and range checks. For `grow: Vec<(i64, String)>`,
require two children per tuple and take the decoded second value from
text. Borrow those bytes only while the caller keeps the buffer pinned.
For `rename` and `alias`, compare decoded names and reject two matches
to one field. Implement `default` on absence. For `deny_unknown_fields`
walk every direct child and reject unrecognized keys at word 2. Report
type mismatches at word 5. Reserve consumer storage before publication.
A consumer needing Rust's sorted map iteration must sort by decoded key.

## Reproduction and limits

From a sourced lane, run `./check.sh` and `./check.sh bench`. The runner
uses LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE (defaulting to the lane's Rust copy). Scratch is beside the
Cargo target. On an offline audit machine provide an already populated
Cargo registry with both lockfiles, including toml-test-data 2.14.1.
The lane used one Cargo fetch for the missing test corpus. No Rust source
is needed for building the four K files.

The [evidence](evidence.json) distinguishes document counts from batched
test functions. The oracle enumerates every valid and invalid fixture,
uses the pinned crate's actual result even on version-specific fixtures,
and obtains ranges separately from DeTable. The generated binary vectors
and name index stay in scratch. The large native fuzz run checks values
and error starts. The three-arm and Wasm replays also check the event
ranges and packed calendar fields. These are finite comparisons.

The integration overlay copies the published src tree and the entire
Exact3 piece-table crate to scratch. It redirects DeTable::parse and
translate_position. The production K reader never calls that overlay.
The adapter reboxes events into owned Rust types and converts numeric
bits to the textual representation required by DeValue. Rust still
owns serde visitors, typed schema decisions, map operations, diagnostic
rendering and writing. No claim covers generic borrowed deserialization,
the separate standalone Value parser, or upstream tests omitted from
the published package. Table is the string-keyed map::Map alias.

Scaffolding line counts exclude manifests, lockfiles and generated data.

| Role | Lines |
|---|---:|
| Rust fixture, vector and comparison harness | 448 |
| Rust timing and allocator probe | 95 |
| Rust adapter | 107 |
| Python overlay builder | 56 |
| Python runner and mutation driver | 168 |
| K replay, import and contract tests | 79 |
| Wasm driver and shell entry | 23 |
