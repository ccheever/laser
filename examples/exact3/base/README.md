# Shared Exact3 foundations

Use [snapshot 003](snapshot/003/INDEX.md) for eleven modules and
[ADOPT.md](ADOPT.md) for exact calls and compatibility limits.
[DUPLICATES.md](DUPLICATES.md) ranks local copies and
[EXTERNAL.md](EXTERNAL.md) tracks external dependencies.
[002](snapshot/002/INDEX.md) and [001](snapshot/001/INDEX.md) remain
unchanged. Copy all required files from one snapshot unchanged into
vendor/base/ and record its number. Include fields.lsrk with number,
vector, cursor or json. The json module also imports text, radix and
number. Each import is relative to the same directory.

Experimental portable K. Import public functions from sibling files, e.g.
`from "text.lsrk" import base_compare`. All names below have the
`base_` prefix. Lengths and indices are u32, byte totals u64. A call borrows
its inputs synchronously. Callers own, publish and release result storage.
Discard unfinished work on a trap. Rust under oracle/ supplies only tests
and measurements. There are no assigned Exact3 source files.

| File | Rust counterpart | K interface and owner | Evidence |
|---|---|---|---|
| text | slice cmp, windows, split, ASCII case, str::from_utf8, chars, Unicode case | compare, find, split, ascii, validate, scalar, case, encode_scalar, whitespace. Caller owns offsets, buffers and cursor | 4,096 comparisons, 4,096 byte traces, all Unicode scalars |
| number | u64/i64/f32/f64 FromStr, Display | integer, digits, float, display. K owns scratch, caller keeps bits | 24,000 traces, oracle/number.rs |
| order | sort_by_key, partition_point | sort32, sort64, sort_signed, lower32, lower64, lower_signed. K writes stable permutation, keys stay put | 3,000 sorts and 9,000 searches |
| table | HashMap get, insert, remove | map64, map_bytes, bit. K owns probing and mutation in zeroed caller slots, byte keys reference an immutable blob | 20,000 commands and 16,384 bit operations, oracle/table.rs |
| vector | Vec push, extend, pop, truncate | bytes, records. K owns Arena growth and drop during a command batch, caller keeps snapshot | 64,000 operations, native only |
| codec | LowerHex, from_str_radix, base64 STANDARD | hex, unhex, encode64, decode64. K checks capacity and syntax | 4,096 traces and all hex pairs |
| json | serde_json::from_slice and to_vec | accept, json, quote, unquote. K owns nesting, validation, string decoding and serialization | 44,806 inputs and 8,192 string trials, oracle/json.rs |
| digest | sha2 Digest | sha256, sha512. K owns padding, compression and state | 2,048 digests, oracle/digest.rs |
| radix | digit conversion and integer formatting | nibble, hex_digit, hex4, padded. Caller keeps destination | all 65,536 quads, 4,096 writes, oracle/radix.rs |
| cursor | slice ranges and LE words | reserve, read_le, write_le, append. Caller keeps position, error and buffer | 49,152 commands, oracle/cursor.rs |
| checksum | fnv, crc32fast, crc32c | fnv64, crc32. Caller keeps prior hash | 4,096 split streams per algorithm, oracle/checksum.rs |

The [evidence](evidence.json) gives counts, hashes and commands per module.
The table lists the additional native differentials. With no assigned
Rust crate there are zero source and test rows in coverage.csv. Module
rung 2 covers three-arm replay, mutation testing and Lean. There is no
crate API or Rust test suite for an integration adapter or rung 3.
See [research](research.md) for timing and verification scope. No adoption decision.

Source the lane environment and run from this directory.

```bash
source /Users/ccheever/k-port/lanes/base/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/base"
./check.sh
```

The full command regenerates evidence.json and checks the embedded case
tables with rustc 1.97. Use `./check.sh json` for a partial replay written
to scratch/partial.json. Use `./check.sh bench` for the single compare256
workload. The lane supplies Laser, Lean, LLVM 22, Node and Cargo's offline
registry. The runner uses cargo --offline --locked --release and creates
a new scratch directory ($WORK in the evidence) for the K builds.

oracle/vectors.rs emits K test functions with Rust answers for boundary
and seeded inputs. The runner joins each library, existing regression tests
and those vectors, then checks a temporary mutant for each line of
oracle/mutations.tsv. The larger Rust harness calls the generated native
bindings. The K consumer imports all 44 public functions together.

Scaffolding counts exclude manifests, data and generated output.

| Role | Lines |
|---|---:|
| Rust oracle including vector and Unicode data generation | 1,694 |
| Three-arm K regression cases | 134 |
| Import consumer | 71 |
| Python runner, Node Wasm runner, shell entry | 195 + 11 + 6 |
| Rust adapter | 0 |

## Text

compare returns -1, 0 or 1. find returns the byte offset from the start
of the slice or -1. split writes exclusive ends including empty fields.
ascii edits bytes in place. case converts UTF-8 with contextual final
sigma and expansions. true selects uppercase. Writers return length or
-1 for short storage, case returns -2 for invalid UTF-8. Publish the
prefix only on success. validate returns the valid byte count in the low
word and error length (zero for truncation) above. scalar returns a code
point and next index, or low word 0xffffffff and error length above.
The two embedded case tables come from oracle/unicode.rs on rustc 1.97.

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
See the signed slice reproducer in the lane BLOCKERS.md.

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
Native only. The runner records the known Wasm compiler failure.

## Codec

hex emits lowercase, unhex accepts either case. encode64 and decode64
use the standard padded alphabet and reject nonzero discarded bits.
All return a byte length, -1 for short output or -2 for invalid input.
Publish only on success. Decoding can leave scratch bytes on error.

## JSON

accept validates a complete byte slice. json reads the same grammar
and writes compact JSON in serde_json::Value order. Provide one u32
of scratch tape per input byte. Duplicate decoded object keys keep
the last value. quote writes a JSON string from unquoted UTF-8.
Writers return byte length, -1 for short storage, -2 for malformed
input. Discard scratch and unpublished output on failure. json imports
text, radix, number and fields. The default serde_json feature set and recursion
limit apply. Error classification is acceptance or rejection only.

## Digest

sha256 and sha512 accept a byte slice and a disjoint editable byte
destination. Success writes exactly 32 or 64 bytes and returns that
length. Short storage returns zero and leaves the destination intact.

## Snapshot 003 interfaces

Each new operation borrows caller storage. The oracle compares the whole
buffer on refusal where specified. The following interfaces extend 002.

| Module | Counterpart | Caller contract |
| --- | --- | --- |
| radix | char::to_digit, from_digit, from_str_radix and integer formatting | nibble returns 16 for invalid input, hex_digit returns 0 for invalid value. hex4 reads four digits at an offset or returns 65536. padded writes a u64 in decimal or hex with minimum width and returns the new end or -1 without writing. |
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

## Snapshot 004 interface plan

| File | Rust reference | K operation and storage |
| --- | --- | --- |
| pull.lsrk | serde_json::from_slice of Value on the default feature set | base_pull advances one event. The caller keeps the immutable byte slice and 135 zeroed u32 words for progress, event range, number bits, error and bounded stack. base_read_number scans one number at an offset using the same state layout. |
| json.lsrk | serde_json::to_vec and to_vec_pretty of Value | base_json and base_json_pretty accept source JSON. The caller supplies one u32 tape slot per source byte and disjoint output. base_unquote decodes a token. |
| digest.lsrk | sha2::Digest | base_sha256, base_sha384 and base_sha512 publish raw bytes to caller storage. crypto_digest also accepts the bit width. |
