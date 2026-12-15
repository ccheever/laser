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
| Table and map::Map keys, values, iter, into_iter, len, is_empty | Walk base_toml_sorted links in Rust key order. Caller counts entries and projects references |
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

Pass distinct buffers. `text` needs s.len bytes. Each event uses 16 u32
words. A conservative reservation is 16 × (s.len + 2) words, subject
to the u32 slice limit. Use checked u64 sizing in the caller or start
smaller and retry on capacity refusal. No zeroing is needed.
Both `base_toml` and `base_toml_sorted` return an i64.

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
| 8, 9 | Low and high words of numeric bits, Boolean 0 or 1, or time fields. For containers word 8 is the child count and word 9 is the table index root |
| 10, 11, 12 | First child, next sibling, last child. Zero ends a chain |
| 13, 14, 15 | AVL left child, right child and height in the parent table |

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

## Order and cost

Use [ADOPT.md](ADOPT.md) to choose the entry point. `base_toml`
links table children in creation order. `base_toml_sorted` relinks
them by decoded UTF-8 key to match Rust's default BTreeMap. Neither
changes the order of array elements. In both modes, conversion failures
are deferred until syntax, decoding and redefinitions have been checked.
K then walks the sorted tree depth first, using parent links to ascend.
For `b=0x` followed by a newline and `a=0x`, the result is −8 (byte 7).

The v2 event stride is 16 words. Rebuild consumers with the matching
reader and update hardcoded row sizes. A table of k distinct keys takes
O(k log k) key comparisons to build. Lookup takes O(log k) comparisons,
each bounded by the common prefix plus one byte. An in-order walk makes
sorted links in linear time. No heap is used. A 48-entry path covers
the maximum AVL height for a u32 slice of 16-word records.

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
Use `base_toml_sorted` when map iteration affects projection.

## Reproduction and limits

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, RUSTUP_TOOLCHAIN and K_PIN (or LASER_PIN)
in the environment. EXACT3_PIN identifies the reference checkout when
set. [Evidence](evidence.json) records the pins, compiler digest,
Rust version and Rust lockfile digest from the run. The check prints
the path of its fresh evidence under a temporary directory beside the
Cargo target. It leaves the checkout unchanged. `./check.sh bench`
prints the allocator probe and paired timing samples.

Cargo uses both checked-in lockfiles offline. The reference crate,
its dependencies and the adapter dependencies need a populated registry.
[fixtures.tsv](oracle/fixtures.tsv) contains the exact 783 inputs of
toml-test-data 2.14.1 from assets/toml-test/tests, sorted by relative path
as returned by valid() and invalid() together. The second field is hex
to preserve invalid UTF-8, CRLF and missing final newlines. A dash means
empty input. See [the upstream MIT license](oracle/fixtures.LICENSE).
The fixture crate is no longer a dependency.

The runner regenerates [vectors.lsrk](oracle/vectors.lsrk) from the
pinned crate and requires byte equality. It retains a binary copy and
a name index in scratch. Neither the reader nor the committed K replay
requires a Rust tree. Run `python3 -B oracle/recheck.py` for the replay
alone. The main runner limits each command to 300 seconds and each
seeded mutation to 120 seconds. The standalone replay allows 90 seconds.

| Execution | Documents | Coverage |
|---|---:|---|
| K replay on native O3, native ASan/UBSan, Pilot and Wasm32 | 1,356 | 783 fixtures, 189 boundaries, 256 template mutations and 128 fixture edits |
| Optimized native differential only | 1,500,972 | Same fixtures and boundaries, plus 1,000,000 template mutations and 500,000 fixture edits |
| Optimized native on the pinned Rust tree | 1,260 | Every regular .toml outside target and .git |

These sets overlap. The 213 replay tests comprise 192 document batches,
20 position checks and one storage and ordering contract. The native
import test runs separately. Both differentials compare error starts,
decoded keys and strings, array order, sorted traversal, key and value
ranges and packed calendar fields. NaNs compare by class. All other
floats compare bit for bit, including signed zero. The native differential
runs both entry points for every input. The replay checks successful
trees in both modes and includes a separate sorted failure check.

The integration overlay copies the published src tree and the entire
Exact3 piece-table crate to scratch. It redirects DeTable::parse and
translate_position. The adapter uses the sorted reader and reports
`invalid TOML` with an empty range at the K error start when available.
The production K reader never calls that overlay.
The adapter reboxes events into owned Rust types and converts numeric
bits to the textual representation required by DeValue. Rust still
owns serde visitors, typed schema decisions, map operations, diagnostic
rendering and writing. No claim covers generic borrowed deserialization,
the separate standalone Value parser, or upstream tests omitted from
the published package. Table is the string-keyed map::Map alias.

Scaffolding line counts exclude manifests, lockfiles and generated data.

| Role | Lines |
|---|---:|
| Rust fixture, vector and comparison harness | 629 |
| Rust timing and allocator probe | 95 |
| Rust adapter | 124 |
| Python overlay builder | 56 |
| Python runner and mutation driver | 241 |
| K replay, import and contract tests | 93 |
| Wasm driver and shell entry | 22 |
