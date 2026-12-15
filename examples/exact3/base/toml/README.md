# TOML 1.1 in Laser K

This port targets the default features of toml 1.2.3+spec-1.1.0,
toml_parser 1.1.7 and toml_datetime 1.1.3 at the Exact3 lock.
Search the Rust tree with `rg 'toml::|use toml' -g '*.rs'` and follow
inferred methods on Table and Value. [Coverage](coverage.csv) tracks
each API separately. [ADOPT.md](ADOPT.md) lists the schema numbers
and the rules for mutable and borrowed values.

| Rust item used by Exact3 | K counterpart and state owner |
|---|---|
| toml::from_str, Table::from_str | base_toml or base_toml_sorted validates bytes and populates caller storage |
| de::Error::span, Display, translate_position | base_toml_diagnostic formats syntax and conversion failures. base_toml_position packs zero-based line above column. base_toml_project renders supported type errors |
| Spanned::span, get_ref | base_toml_view copies byte ranges and typed payload. Root span is 0..0 in the view |
| Value::as_table, as_table_mut, is_table, as_array, as_array_mut, is_array, as_str, as_bool, as_integer | base_toml_view checks kind and supplies links, string windows or bits |
| Value and Table get, get_mut, Index, IndexMut, contains_key | base_toml_get looks up a key. base_toml_at adds array indexing and Rust indexing failure messages |
| Table and map::Map keys, values, iter, iter_mut, into_iter, len, is_empty | base_toml_sorted and base_toml_view supply decoded names, value handles, ordered links and counts |
| Table::new, from_iter, insert, remove, retain | base_toml_new, base_toml_extend, base_toml_insert, base_toml_remove, base_toml_retain maintain the ordered list and search tree |
| Value::from, try_from | base_toml_new builds typed values, validates path bytes and reports invalid UTF-8. base_toml_extend constructs arrays |
| Value::try_into, serde Deserialize | base_toml_project interprets thirteen schema descriptors, including the two Value conversions. Rust owns additional target types |
| toml::to_string and Value::fmt | base_toml_render emits documents and inline values. base_toml_records handles ordered struct arrays |
| toml! | base_toml_expand quotes a supplied string expression before reading the Apple manifest. Rust evaluates the expression |

K owns the traversal, typing, storage layout and refusal decisions for
these shapes. Callers supply disjoint buffers and retain their loans.
K uses no heap, persistent cursor or host callback. Offsets and lengths
are u32. Use only complete, uncorrupted tapes. A failed parse publishes
diagnostic words only. A trap invalidates all writes.

## Using the reader

Stage reader, position, diagnostic, projection, render, map and encode beside
the vendored fields, text and number modules from [snapshot 007](../snapshot/007/INDEX.md).
That snapshot includes the reader and position files. The other modules
are in this directory. When migrating from 006, update the event
stride and buffer sizing together from 13 to 16 words.
Use [the import test](oracle/imports.lsrk) as a working example.
Explicit targets concatenate these sources once in scratch, dropping
the import lines. The reader alone needs fields, text and number. The map module calls
base_toml_balance on an internal index node during deletion. Callers
should use the public insert and remove operations to preserve tree links.

Pass distinct buffers. `text` needs s.len bytes. Each event uses 16 u32
words. A conservative reservation is 16 × (s.len + 2) words, subject
to the u32 slice limit. Use checked u64 sizing in the caller or start
smaller and retry on capacity refusal. No zeroing is needed.
Both `base_toml` and `base_toml_sorted` return an i64.

* Positive results give the number of **words** to publish, including
  the root at offset zero. Publish only the text windows referenced by
  events. Other bytes can contain old data or temporary digits.
* −1 through −4294967296 mean failure at byte `-1 - result`. This may
  equal s.len. Invalid UTF-8 reports valid_up_to. For TOML errors,
  words 0, 1 and 2 contain diagnostic code, start and highlight length.
  Call `base_toml_diagnostic(s, events, full, edit dst)` with the original
  source. False returns just the message. True renders the Rust display
  including the source excerpt and final newline. Retry if the returned
  byte count exceeds dst.len.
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

For existing modules, contract and loop types use the numbered
descriptors in [ADOPT.md](ADOPT.md). For a new `Vec<Piece>` field,
look up `piece` under root,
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
alone. The main build and comparison commands allow 600 seconds each.
A named mutation must produce a failed runtime test within 480 seconds.
Compilation failure, a timeout or an unexpected result stops the check.
A standalone replay allows 480 seconds per command. Inside kmutate,
only the outer runner sets the deadline so that its TSV can distinguish
timeouts. Add `--wasm` to replay a group using the Wasm build and Node.

| Execution | Inputs | Comparison |
|---|---:|---|
| K document replay | 1,385 | 783 fixtures, 218 boundaries, 256 template mutations, 128 fixture edits |
| Native reader differential per mode | 2,501,001 | Fixtures and boundaries, one million generated inputs, one million numeric extension cases and 500,000 fixture edits |
| Native on the pinned tree | 1,260 | All regular .toml files outside target and .git |
| Typed native | 13,000,000 generated and 794 real | Field selection, values, defaults, rejection spans and text |
| Formatting native | 1,000,000 generated plus valid corpus files | Inline, document and child output, including failure text |
| Declared records and expressions | 1,000,000 generated pairs | SDK ledger field order and safely quoted Apple package names |
| Mutable views native | 1,000,000 sequences and corresponding manifests | Ordering, indexing, mutation, conversion, refusal and resulting bytes |

The input sets overlap. Both readers compare error messages and display,
decoded keys and strings, array order, spans and packed calendar fields.
NaNs compare by class. Other floats compare bit for bit, including signed
zero. The native, sanitizer, Pilot and Wasm replays include 198 document
batches, 20 positions, a storage and ordering contract and additional typed, formatting
and map tests. Pass project, render, map or encode to `python3 -B oracle/recheck.py` for
individual groups. The primary check regenerates the schema and Unicode
tables in scratch and verifies them against the K literals. K builds
independently from the committed literals.

The scratch overlay redirects DeTable::parse and translate_position.
It passes K's integer and float bits through private fields added to the
scratch DeInteger and DeFloat types. The numeric accessors use those bits
directly. K separately renders their text. An adapter test clears that
text and repeats both conversions. Standalone Rust literal parsing is
outside this document reader and keeps its original conversions.

Rust serde visitors still construct owned BTreeMap and Vec values. K
renders the diagnostic source line, gutter and caret. Rust combines that
context with the message and any key path. Five adapter tests supplement
the packaged tests. They include both Table and Value reads of all 957
UTF-8 error vectors against spans, messages and display text collected
from the unmodified crate. The registry archive omits upstream tests
outside src. The harness includes the packaged tests and Exact3 piece-table.

The native comparison resolves every key of the 255-, 256- and 300-key
documents in each reader mode, including values, spans and ordered links.
The K replay uses the same documents with Rust answers. Seventeen native
entry skips must cause a runtime failure. The overlay repeats the full
two-package suite with each of two adapter hooks and five K entries
disabled individually. These include numeric rendering and diagnostic
context as well as the sorted parser, message and position calls.

Coverage is bounded by the stated shapes and generator distributions.
The port does not implement arbitrary serde traits, borrowed Rust visitor
lifetimes, a separate parser for bare Value expressions or a Rust macro
expander. See [research.md](research.md) for remaining limits.

Scaffolding line counts exclude manifests, lockfiles and generated data.

| Role | Lines |
|---|---:|
| Rust fixture, generator and comparison harness | 1,603 |
| Rust timing and allocator probes | 136 |
| Rust adapter | 223 |
| Python overlay builder | 94 |
| Python runner, descriptor generation and mutations | 658 |
| K replay, import and contract helpers | 449 |
| K consumer regression probe | 8 |
| Wasm driver and shell entry | 22 |
