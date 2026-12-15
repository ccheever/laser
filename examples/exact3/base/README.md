# Shared Exact3 foundations

Use [snapshot 006](snapshot/006/INDEX.md) for 17 executable base
modules, [scalar math](libm/README.md) and [TOML](snapshot/006/toml/reader.lsrk).
See [JSON.md](JSON.md) for the pull reader, writers and serde derives.
Start a refresh with the [five-minute guide](ADOPT.md#five-minute-refresh-to-006).
[DUPLICATES.md](DUPLICATES.md) ranks
local copies and [EXTERNAL.md](EXTERNAL.md) tracks external dependencies
at the earlier survey pin.

Snapshots [005](snapshot/005/INDEX.md), [004](snapshot/004/INDEX.md), [003](snapshot/003/INDEX.md), [002](snapshot/002/INDEX.md)
and [001](snapshot/001/INDEX.md) remain unchanged. Copy each needed file
and its dependencies from one snapshot to vendor/base/ and record the
number. Include fields.lsrk with number, vector, cursor or json. Pull
needs text and radix. Ignore and ascii need radix. JSON needs pull, text, radix,
number and fields. Imports resolve relative to the same directory.

For libm join all twelve files in lexical order and retain the license.
For TOML copy position and reader beside fields, number and text from
006. Reserve 13 words per 006 event. The current TOML lane uses
16 words per event. Never mix a reader and consumer across those layouts. Compile sizes separately with an explicit target. The other
base modules use sibling imports.

Experimental portable K. Import public functions from sibling files, e.g.
`from "text.lsrk" import base_compare`. The interface table omits
the `base_` prefix except for the separate `crypto_digest` dispatcher.
Lengths and indices are u32, byte totals u64. A call borrows
its inputs synchronously. Callers own, publish and release result storage.
Discard unfinished work on a trap. Rust under oracle/ supplies only tests
and measurements. There are no assigned Exact3 source files.

| File | Rust counterpart | K interface and owner | Evidence |
|---|---|---|---|
| text | slice cmp, windows, split, ASCII case, str::from_utf8, chars, Unicode 18 predicates, char and string case | alphabetic, numeric, alphanumeric, control, uppercase, lowercase, char_case, compare, find, split, ascii, validate, scalar, case, encode_scalar, whitespace. Caller owns offsets, buffers and cursor | 4,096 comparisons, 4,096 byte traces, one million generated strings, 131,328 UTF-8 combinations, 170 additional edges, every scalar |
| number | u64/i64/f32/f64 FromStr, Display | integer, digits, float, display. K owns scratch, caller keeps bits | one million generated decimals and integers per mode, 24,000 traces, oracle/number.rs |
| order | sort_by_key, partition_point | sort32, sort64, sort_signed, lower32, lower64, lower_signed. K writes stable permutation, keys stay put | 3,000 sorts and 9,000 searches |
| merge | slice::sort_by and binary_search_by | merge, binary_search. Caller supplies keys, direction, permutation and scratch | 4,016 permutations, 20,080 searches |
| ascii | percent-encoding 2.3.2, u8 case, eq_ignore_ascii_case | percent, percent_custom, percent_decode, ascii_byte, ascii_eq. Caller owns buffers and any custom mask | 13 sets, 65,536 pairs, 26,624 encodings |
| narrow | TryFrom, checked_mul and checked_add | to_u8, to_u16, to_u32, signed_u32, to_i32, extent. No storage | 100,000 trials |
| sizes | usize and u32::try_from | usize_u32, fits_usize. No storage | 10 native edges plus both target widths |
| [libm](libm/README.md) | libm 0.2.16 and Rust methods | 76 raw-word entries, no allocation | [36,784 vectors](snapshot/006/libm/evidence.json) |
| [TOML](snapshot/006/toml/reader.lsrk) | toml 1.2.3 | toml, toml_sorted, toml_get, toml_position. Caller owns text and event words | [1,356 documents and generated comparisons](snapshot/006/toml/evidence.json) |
| table | HashMap get, insert, remove | map64, map_bytes, bit. K owns probing and mutation in zeroed caller slots, byte keys reference an immutable blob | 20,000 commands and 16,384 bit operations, oracle/table.rs |
| vector | Vec push, extend, pop, truncate | bytes, records. K owns Arena growth and drop during a command batch, caller keeps snapshot | 64,000 native operations, 7 four-build tests including [stock Wasm](CHECKS.md#vector-replay-on-wasm) |
| codec | LowerHex, from_str_radix, base64 STANDARD | hex, unhex, encode64, decode64. K checks capacity and syntax | one million generated decodes per codec and all hex pairs |
| pull | serde_json slice deserializer | pull, read_number. Caller owns immutable input and state | 1,015,754 documents, 1,000,038 numeric inputs and bulk replay |
| ignore | serde::de::IgnoredAny | ignore, skip_field. Caller lends one byte per skipped nesting level | 1,015,754 documents |
| json | serde_json Value, to_vec, to_vec_pretty | accept, json, json_pretty, quote, unquote. K owns ordering, validation and serialization | 1,015,754 compact and pretty pairs, 44,806 earlier inputs, one million quoted tokens and one million edits |
| digest | sha2 Digest | sha256, sha384, sha512, crypto_digest. K owns padding, compression and state | 3,072 digests, 3,072 dispatches, 3,072 short buffers and six full long messages |
| radix | digit conversion and integer formatting | nibble, hex_digit, hex4, hex4_strict, padded. Caller keeps destination | 1,500,625 fields and 65,536 quads, 4,096 writes, oracle/radix.rs |
| cursor | slice ranges and LE words | reserve, read_le, write_le, append. Caller keeps position, error and buffer | one million generated reads and 49,152 commands, oracle/cursor.rs |
| checksum | fnv, crc32fast, crc32c | fnv64, crc32. Caller keeps prior hash | 4,096 split streams per algorithm, oracle/checksum.rs |

The [evidence](evidence.json) gives counts, hashes and commands per module.
The table lists the additional optimized native differentials. The
[sample on all four builds](AUDIT-RESPONSE.md) covers rounding ties,
typed nesting, surrogate endpoints and SHA length words. NaN results
compare by class. All other numeric results compare bit for bit,
including signed zero. With no assigned
Rust crate there are zero source and test rows in coverage.csv. Module
rung 2 covers three-arm replay, mutation testing and Lean. There is no
crate API or Rust test suite for an integration adapter or rung 3.
See [research](research.md) for timing and verification scope. No adoption decision.

### Reproduction

Run `./check.sh` here with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and
CARGO_TARGET_DIR supplied by the environment. Put LLVM 22 tools,
wasm-ld, rustc, Cargo, Python 3 and Node on PATH. No Exact3 Rust source
is read. Set RUSTUP_TOOLCHAIN=1.100.1. Cargo runs offline and locked.
Set K_PIN or LASER_PIN to the compiler commit. The runner records
the executable SHA-256 and rustc version. The current run uses 91ed8193.
See [the audit response](AUDIT-RESPONSE.md) for the earlier 2f0700f0 run.

The full command regenerates evidence.json. The Rust vector producer
reads the tests from the installed serde_json 1.0.157 source found by
cargo metadata. It supplies answers to the three K arms and Wasm.
The larger native oracle checks exact bytes, refusals and state using
generated bindings. The consumer imports all 72 sibling functions.
The two standalone usize functions have explicit-target tests.
A single module, e.g. `./check.sh pull`, or `./check.sh bulk` writes
`$CARGO_TARGET_DIR/base-check/partial.json`. Each run gets a fresh
directory under base-check. `./check.sh allchars` runs only the full
scalar sweep. Use `./check.sh bench` for compare256 and
`./check.sh bench-merge` for the stable permutation benchmark.
Use `./check.sh bench-json` for the wide-object comparison.
Run `./check.sh session-numbers` separately to compare direct number
conversion with one and two default serde_json Value reads on 006.
See [supplementary checks](CHECKS.md) for the libm, TOML, Unicode
database and kmutate reruns.

The full check attempts five upstream serde_json suites offline.
If a dev dependency is missing from the default Cargo home, it prints
the package and records a skip. Set SERDE_TEST_CARGO_HOME to require
the suites using a populated cache. An explicit `./check.sh upstream`
also requires them. A missing normal dependency always fails the stage.

| Scaffolding excluding manifests and generated data | Lines |
| --- | ---: |
| Rust oracle, generators and measurement tools | 3,556 |
| Three-arm K regression cases | 469 |
| Bulk, Unicode, typed JSON and fault helpers, TOML and session cases | 196 |
| Import consumer | 104 |
| Python runners and audits, Node tests, shell entry | 1,038 + 55 + 6 |
| Wasm test heap, vendor refresh helper | 32 + 68 |
| Rust integration adapter | 0 |

## Text

compare returns -1, 0 or 1. find returns the byte offset from the start
of the slice or -1. split writes exclusive ends including empty fields.
ascii edits bytes in place. case converts UTF-8 with contextual final
sigma and expansions. true selects uppercase. Writers return length or
-1 for short storage, case returns -2 for invalid UTF-8. Publish the
prefix only on success. validate returns the valid byte count in the low
word and error length (zero for truncation) above. scalar returns a code
point and next index, or low word 0xffffffff and error length above.
At EOF, scalar reports the same sentinel as a truncated scalar. Check
the byte position first when iterating. All four tables come from
oracle/unicode.rs on rustc 1.100.1. The seven character predicates
return false outside the Unicode scalar range. uppercase and lowercase
test case. char_case writes up to three u32 scalar values in Rust order
and returns the count, -1 for insufficient space or -2 for invalid
input. On refusal it leaves the destination untouched. Character
mapping has no context. For a string use case for final sigma.

## ASCII and percent escapes

Use text.ascii for in-place conversion, ascii_byte for one byte and
ascii_eq for case-insensitive equality. High bytes compare unchanged.
percent writes upper-case hex escapes. percent_custom takes an exact
16-byte ASCII mask with byte index c >> 3 and bit c & 7. Every high
byte is always escaped. Decode with percent_decode. It accepts arbitrary
bytes, leaves plus unchanged and keeps malformed escapes literal.
All three byte writers return the length or -1 for a short destination.
A bad set number or mask length returns -2. Publish only on success.

| Set | Encoded ASCII |
| --- | --- |
| 0 | Empty |
| 1 | CONTROLS |
| 2 | NON_ALPHANUMERIC |
| 3 | Everything outside letters, digits and `-._~` |
| 4 | Fragment |
| 5, 6 | Query, special query |
| 7, 8 | Path, user info |
| 9, 10 | Path segment, special path segment |
| 11, 12 | Component, form percent-encode set |

The [Rust definitions](oracle/ascii_sets.rs) use percent-encoding
2.3.2. Sets 4–10 follow the pinned url 2.5.9 definitions. Form encoding
also requires a separate space-to-plus rule.

## Checked sizes

to_u8, to_u16 and to_u32 take a u64. signed_u32 and to_i32 take
an i64. All return i64, with -1 for a refused unsigned destination
or -2147483649 for a refused i32. extent takes a u64 count and u32
stride and prefix. Both the count and prefix + count × stride must
fit u32. sizes.lsrk provides usize_u32 and fits_usize in standalone
K with --target=native64 or --target=wasm32. fits_usize takes u64.
Always check the original length before casting or constructing a slice.

## Number

integer and digits use is_signed=true for i64 and false for u64.
float and display use single=true for f32 and false for f64.
Pass raw bits (low word for f32). Parsers store in dst[0] only on success.
Status 0 succeeds, 1 empty, 2 invalid, 3 positive overflow, 4 negative
overflow and 5 missing output. Writers return length or -1 without writes.
display with json=false uses Rust Display. json=true is for finite
binary64 serde_json output. The parser builds on ../../decimal/decimal.lsrk.

## Order

sort writes stable original indices into p, returning false without
writes on insufficient length. lower returns the first sorted position
with key >= the query, or keys.len. Supply the matching permutation.
A short or encountered invalid index returns -1. The signed variants
take u64 storage holding i64 bits and compare as i64 with an i64 query.
These signatures predate direct signed slice support.

merge accepts a u64 key per item, an order tag and disjoint u32 arrays
p and work of at least keys.len elements each. Tags 0 and 1 select
ascending and descending unsigned order. Tags 2 and 3 interpret the
same bits as signed and select ascending and descending. Invalid tags
or short arrays return false before writes. On success read p in order
for stable original positions. Work is scratch. Complexity is O(n log n)
in the worst case and O(n) for an already ordered sequence.

binary_search consumes that permutation with the same tag. It returns
the last equal position on this Rust pin or -1 minus the insertion
point. The refusal -4294967297 covers bad tags, short permutations
and invalid indices on the search path. It trusts order and uniqueness.

## Table

Supply two zeroed u64 words per slot. Keep each map's slots private,
and keep the same immutable data blob for all calls on a byte map.
Keys may share content at different offsets. Op 0 queries, 1 upserts
a u32 value, 2 removes. High result word 0 means absent, 1 found
(low word holds previous value), 2 inserted, 3 full, 4 bad arguments.
A refusal changes nothing. Reuse deleted slots or release the whole
allocation. Hashing is deterministic and intended for trusted workloads.

## Vector

bytes and records replay commands on a new Arena and copy the final
value to dst. A record is two consecutive u64 words. Each command packs
the source start in the low word and extension length in the high word.
Length 1 pushes, 0 truncates to start, 0xffffffff pops. The logical
limit is dst capacity in elements. Trace words carry the resulting
length below status 0 success, 1 empty pop, 2 invalid source, 3 full or
4 allocation failure. An extension rolls back before the next command.
Return final count or -1 before mutation for missing trace space.
Stock Wasm on 91ed8193 supports Arena growth. After calling an
export that can grow memory, recreate any JavaScript views over
the Wasm buffer before reading the results.

## Codec

hex emits lowercase. unhex accepts either case and decodes each
two-byte chunk like u8::from_str_radix(pair, 16), including +f.
Use a digit guard first when a protocol disallows plus. encode64 and decode64
use the standard padded alphabet and reject nonzero discarded bits.
All return a byte length, -1 for short output or -2 for invalid input.
Publish only on success. Decoding can leave scratch bytes on error.

## JSON

accept validates a complete byte slice. json reads the same grammar
and writes compact JSON in serde_json::Value order. json_pretty applies
the default pretty formatter. Provide one u32
of scratch tape per input byte. Duplicate decoded object keys keep
the last value. Key ordering takes O(n log n) comparisons in the worst case and O(n) on ascending input. quote writes a JSON string from unquoted UTF-8.
Writers return byte length, -1 for short storage, -2 for malformed
input. Discard scratch and unpublished output on failure. json imports
pull, text, radix, number and fields. The default serde_json feature set
and recursion limit apply. accept returns a boolean. For the exact error
kind and byte cursor, use [pull](JSON.md#errors).

## Digest

sha256, sha384 and sha512 accept a byte slice and a disjoint editable byte
destination. Success writes exactly 32, 48 or 64 bytes and returns that
length. Short storage returns zero and leaves the destination intact.

## Snapshot 003 interfaces

Each new operation borrows caller storage. The oracle compares the whole
buffer on refusal where specified. The following interfaces extend 002.

| Module | Counterpart | Caller contract |
| --- | --- | --- |
| radix | char::to_digit, from_digit, from_str_radix and integer formatting | nibble returns 16 for invalid input, hex_digit returns 0 for invalid value. hex4 reads a four-byte field with u32::from_str_radix(field, 16) or returns 65536. hex4_strict requires four hex digits. padded writes a u64 in decimal or hex with minimum width and returns the new end or -1 without writing. |
| text | char::from_u32, encode_utf8 and is_whitespace | encode_scalar returns the new end, -2 for invalid scalar or -1 for capacity without writing. whitespace tests one code point. |
| json | serde_json string stream | unquote decodes one quoted token into dst and publishes the next byte in next[0] on success. |
| cursor | slice ranges, u64::from_le_bytes and to_le_bytes | reserve, read_le, write_le and append use [position, sticky error]. Widths 1 through 8. |
| checksum | fnv, crc32fast and crc32c | fnv64 and crc32 take the previous result and a byte slice. |

The cursor state must have at least two u32 words. Initialize both to zero
for a new stream. Reserve returns the prior position or -1. Invalid widths
set error 2, failed bounds set 1. Writes return false and reads return zero
on refusal. Always inspect the error. The first failure sticks and leaves
the position unchanged. The two CRC variants begin at zero. FNV-1a begins
at 0xcbf29ce484222325. For bit, op 0 tests, 1 sets and 2 clears. Return
the previous bit or 2 on invalid input. The JSON token reader starts at
the opening quote, returns byte count or a negative error and can leave
scratch bytes on failure. Use separate storage for the source and result.
