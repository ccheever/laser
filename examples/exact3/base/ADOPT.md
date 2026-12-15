# Moving a lane to base 004

Use the [snapshot index](snapshot/004/INDEX.md) for import names and
SHA-256. Copy needed files with their dependencies unchanged into
vendor/base/ and record 004. All 44 earlier public function signatures
remain. Include fields.lsrk with number, vector, cursor or json.
The [tested consumer](oracle/imports.lsrk) calls all 51 exports.

## JSON changes

See [JSON.md](JSON.md) for numeric tags, byte offsets, refusal kinds and
derive dispatch. In particular, preserve source order and duplicates
until typed decoding finishes. Copy pull, text and radix for iteration.
Add ignore for serde unknown fields. For json also copy fields and
number. Start a new reader with 135 zeroed u32 words.

```text
base_pull(s: s, edit state: state)
base_read_number(s: s, start: at, edit state: number_words)
base_skip_field(s: s, edit state: state, edit stack: scratch)
base_ignore(s: s, start: at, edit stack: scratch)
base_json_pretty(s: s, edit tape: tape, edit dst: dst)
```

The directory lists are candidates. Follow each heading to the exact local functions and lines. Match the contract before deleting a copy. Keep the surrounding grammar, failure codes, storage and ordering rules. Run the lane’s vectors and mutations after substitution. No performance approval is implied.

Calls below use borrowed slices. `s`, `a`, `b`, `needle`, `data` and `dst` are byte slices unless stated. Use `.as_slice()` or `.as_mut_slice()` on fixed arrays. `at` is a checked u32 byte offset. Outputs and mutable scratch are disjoint from inputs. Project packed or arena data to a byte slice only if this preserves ownership and cost. Keep a specialized operation where a new copy or different refusal would change the contract.

## [Hex digits, escapes and byte strings](DUPLICATES.md#family-1)

`canvas`, `color`, `contract/certify-validator`, `contract/syntax`, `data/crypto`, `delivery`, `diag`, `engine/core-eval`, `engine/style/api`, `filesystem`, `game/data`, `grants`, `js/admit`, `js/value`, `kernel/schema`, `location`, `markdown`, `model`, `piece-table`, `route`, `scene`, `session/verify/api`, `store/operation`, `store/reader`, `svg-parse`, `text/tables`, `toolchain/api`, `trust`

```text
base_nibble(as_u32(c))
base_hex_digit(n: digit, upper: false)
base_hex4(s: s, at: at)
base_hex(s: s, edit dst: dst)
base_unhex(s: s, edit dst: dst)
base_padded(x: x, hex: true, upper: false, width: 16, at: at, edit dst: dst)
```

radix and codec. Translate invalid 16 or 65536 to the local sentinel. hex4 reads a code unit, so keep surrogate pairing. For gd_hex16 and sv_hex64 the last call returns the new end. For rtDigit use upper true. Preserve exact 32/64 lengths and validate or stage before publishing op_from_hex. Keep UUID separators, CSS shorthand, case restrictions and delivery’s 128-bit accumulation.

## [Byte order and substring search](DUPLICATES.md#family-2)

`contract/certify-validator`, `delivery`, `diag`, `engine/core-eval`, `filesystem`, `game/data`, `game/durable`, `game/input`, `game/math`, `gpu/manifest`, `grants`, `js/admit`, `js/value`, `layout/unit`, `location`, `markdown`, `piece-table`, `route`, `session/verify/api`, `store/api`, `store/collection-api`, `store/faults`, `store/reader`, `svg-parse`, `text/tables`, `toolchain/api`, `trust`

```text
base_compare(a: a, b: b)
base_find(s: s, needle: needle, start: at)
base_split(s: s, sep: sep, edit ends: ends)
```

text. Comparison gives -1, 0 or 1. Find gives an absolute byte offset or -1. A prefix matches at zero. For a one-byte delimiter, pass a one-byte needle or use split for all exclusive ends in u32 storage. Preserve Unicode or folded comparisons and character-index conversion. The long shared prefix is a measured slow path.

## [UTF-8 validation and scalar decoding](DUPLICATES.md#family-3)

`contract/certify-validator`, `diag`, `engine/core-eval`, `engine/wire`, `filesystem`, `game/data`, `gpu/device`, `gpu/manifest`, `grants`, `js/admit`, `js/value`, `layout/unit`, `location`, `markdown`, `model`, `num`, `piece-table`, `plan`, `route`, `session/verify/api`, `store/api`, `store/collection-api`, `store/files`, `store/operation`, `text/tables`, `toolchain/api`

```text
base_validate(s)==as_u64(s.len)
base_scalar(s: s, at: at)
```

text. For a subrange use s.tail(lo).take(hi-lo) after checking endpoints. Decode returns next offset above the scalar. A low word of 0xffffffff signals failure, with invalid length above it or zero on truncation. Validation returns valid prefix below the same length. Keep replacement-character policy, line counts and packed route storage local.

## [Decimal integer output](DUPLICATES.md#family-4)

`canvas`, `contract/certify-validator`, `delivery`, `diag`, `engine/core-eval`, `filesystem`, `game/data`, `game/durable`, `gpu/device`, `gpu/manifest`, `grants`, `js/value`, `layout/unit`, `location`, `markdown`, `model`, `num`, `piece-table`, `route`, `session/verify/api`, `store/api`, `store/operation`, `text/typeset`, `toolchain/api`, `trust`

```text
base_digits(bits: x, is_signed: false, edit dst: dst)
base_digits(bits: x, is_signed: true, edit dst: dst)
base_padded(x: x, hex: false, upper: false, width: 0, at: at, edit dst: dst)
```

number takes u64 bits and returns a byte count. radix returns an absolute end. Pass the minimum width for zero padding. Keep the high-word long division in dg_number and pt_number for values above u64, and keep diagnostic sizing and signs owned by the caller.

## [Byte or integer key indexes](DUPLICATES.md#family-5)

`contract/certify-validator`, `diag`, `game/data`, `game/durable`, `game/input`, `game/spatial`, `gpu/device`, `js/value`, `kernel/schema`, `layout/unit`, `location`, `markdown`, `model`, `piece-table`, `route`, `scene`, `sdui/wire`, `session/verify/api`, `store/api`, `store/collection-api`, `store/faults`, `store/memory`, `store/reader`, `toolchain/api`

```text
base_map64(edit slots: slots, key: key, op: 0, value: 0)
base_map64(edit slots: slots, key: key, op: 1, value: index)
base_map_bytes(edit slots: slots, data: data, at: at, n: n, op: 0, value: 0)
base_map_bytes(edit slots: slots, data: data, at: at, n: n, op: 1, value: index)
```

table. Two initially zero u64s per slot. Use op 2 to delete. High result word 0 absent, 1 existing, 2 inserted, 3 full, 4 invalid. Low word carries the previous u32 value. Keep the byte pool immutable. A scene visit can map to an index. Keep ordinals, ordered traversal, AVL or leaf balancing, compound equality and object publication local. Map lookup alone cannot replace those structures.

## [Whitespace scanning](DUPLICATES.md#family-6)

`contract/syntax`, `diag`, `engine/core-eval`, `engine/stdlib`, `game/input`, `game/math`, `grants`, `js/value`, `kernel/schema`, `layout/unit`, `location`, `markdown`, `model`, `piece-table`, `route`, `scene`, `store/operation`, `svg-parse`, `text/tables`

```text
base_whitespace(as_u32(code))
```

text implements Rust char::is_whitespace for a decoded scalar. Use base_scalar for the width. Keep JSON’s four bytes, ASCII-only predicates, comment handling and JavaScript BOM and NEL rules in their grammar.

## [Other byte cursors and integer codecs](DUPLICATES.md#family-7)

`canvas`, `contract/certify-validator`, `game/data`, `game/durable`, `game/host`, `gpu/device`, `gpu/manifest`, `js/value`, `location`, `num`, `plan`, `scene`, `session/verify/api`, `store/api`, `store/faults`, `store/operation`, `store/reader`, `toolchain/api`

```text
base_reserve(edit state: state, limit: s.len, n: n)
base_read_le(s: s, edit state: state, n: n)
base_write_le(edit dst: dst, edit state: state, x: x, n: n)
base_append(s: s, edit dst: dst, edit state: state)
```

cursor. For random access initialize u32 state to [at, 0] for each operation. Read and write the low n bytes of a u64, 1 through 8. A reserve returns the old position or -1. Keep the local size-only writers, backpatches, growth and multi-field rollback. Do not reserve twice for the same bytes.

## [Decimal integer input](DUPLICATES.md#family-8)

`contract/certify-validator`, `diag`, `engine/core-eval`, `filesystem`, `game/input`, `grants`, `js/value`, `kernel/schema`, `layout/unit`, `location`, `model`, `piece-table`, `route`, `session/verify/api`, `store/operation`, `toolchain/api`, `trust`

```text
base_integer(s: s, is_signed: false, edit dst: bits)
base_integer(s: s, is_signed: true, edit dst: bits)
```

number. Pass the complete digit token and a one-element u64 output. Zero status publishes bits[0]. Keep prefix recognition, leading-zero rules, field limits and narrower overflow checks. Reject signs before the call where the grammar requires digits only.

## [JSON tokens and readers](DUPLICATES.md#family-9)

`canvas`, `contract/certify-validator`, `engine/core-eval`, `engine/style/api`, `filesystem`, `grants`, `js/value`, `kernel/schema`, `markdown`, `model`, `route`, `scene`, `session/verify/api`, `store/operation`, `svg-parse`, `toolchain/api`

```text
base_unquote(s: s, start: at, edit next: next, edit dst: dst)
base_accept(s)
base_json(s: s, edit tape: tape, edit dst: dst)
```

json. Start on the opening quote. On success the return is decoded length and next[0] is the byte after the closing quote. Supply one u32 for next and discard dst on failure. A complete document needs one u32 of tape per input byte for reserialization. Preserve original spans, typed schemas, source order, custom number spelling and duplicate-key rejection where needed. The Value writer keeps the last duplicate.

## [UTF-8 scalar emission](DUPLICATES.md#family-10)

`contract/certify-validator`, `diag`, `engine/core-eval`, `filesystem`, `grants`, `js/admit`, `js/value`, `kernel/schema`, `markdown`, `num`, `piece-table`, `route`, `scene`, `session/verify/api`, `toolchain/api`

```text
base_encode_scalar(x: code, at: at, edit dst: dst)
```

text. Returns the new end or -2 for invalid Unicode and -1 for short space. No partial scalar. Retain the field writer’s own sticky state. Use unquote when the entire operation consumes a JSON string.

## [ASCII classification and case](DUPLICATES.md#family-11)

`cli/governs`, `color`, `contract/syntax`, `delivery`, `game/input`, `game/math`, `grants`, `js/value`, `kernel/schema`, `layout/unit`, `location`, `markdown`, `toolchain/api`, `trust`

```text
base_nibble(as_u32(c))<10
base_ascii(edit s: dst, upper: false)
```

radix recognizes a decimal digit with the first expression. text folds an editable byte range. For immutable comparisons keep the existing single-byte fold unless a caller-owned scratch slice is already available.

## [JSON quotes and writers](DUPLICATES.md#family-12)

`contract/certify-validator`, `diag`, `engine/core-eval`, `filesystem`, `gpu/device`, `js/value`, `markdown`, `model`, `route`, `sdui/wire`, `session/verify/api`, `toolchain/api`

```text
base_quote(s: s, edit dst: dst)
base_json(s: s, edit tape: tape, edit dst: dst)
```

json. quote includes both delimiters. Both calls return a length or a negative refusal. Keep punctuation, explicit escape choices, key ordering and required-size counting in the outer emitter. Rust Debug, TOML and JS escaping differ.

## [Binary search and ordered insertion](DUPLICATES.md#family-13)

`game/input`, `gpu/manifest`, `js/admit`, `layout/unit`, `markdown`, `route`, `store/collection-api`, `store/faults`, `store/reader`, `text/typeset`, `toolchain/api`

```text
base_lower32(keys: keys, p: p, key: key)
base_lower64(keys: keys, p: p, key: key)
base_lower_signed(keys: keys, p: p, key: signed_key)
```

order. First sorted position whose key is at least the query. Check for -1 and the length before reading p. Supply identity indices for pre-sorted columns. Keep interval endpoints, byte ordering and upper-bound tie policy local.

## [Sorting](DUPLICATES.md#family-14)

`engine/core-eval`, `filesystem`, `game/data`, `game/host`, `grants`, `js/value`, `layout/shapes`, `layout/unit`, `route`, `scene`, `text/typeset`

```text
base_sort32(keys: keys, edit p: p)
base_sort64(keys: keys, edit p: p)
base_sort_signed(keys: keys, edit p: p)
```

order. Stable permutation of original u32 indices. Use u64 bit storage for signed i64 keys. Apply the permutation to associated records only on true. Keep custom comparators and byte-string sorts unless an equivalent integer ranking already exists.

## [Sticky readers and writers](DUPLICATES.md#family-15)

`diag`, `engine/core-eval`, `filesystem`, `gpu/manifest`, `piece-table`, `plan`, `sdui/wire`, `store/collection-api`, `vector`

```text
base_reserve(edit state: state, limit: s.len, n: n)
base_read_le(s: s, edit state: state, n: n)
base_write_le(edit dst: dst, edit state: state, x: x, n: n)
base_append(s: s, edit dst: dst, edit state: state)
```

cursor. Keep state as two u32 words [position, error] across calls. Require both words. A read returns zero on failure, so inspect state[1] even for zero data. Error 1 is capacity and 2 is invalid word width. Writes and append return bool. The first error sticks until reset. Each call commits all bytes or none. Preserve lane-specific codes and partial-write contracts, including sw_put. Use a field mark for multi-call rollback.

## [SHA-256](DUPLICATES.md#family-16)

`diag`, `filesystem`, `gpu/manifest`, `grants`, `kernel/schema`, `store/collection-api`, `store/operation`

```text
base_sha256(s: s, edit dst: digest)
base_hex(s: digest.take(32), edit dst: dst)
```

digest and codec. Require return 32 before encoding the lowercase digest. For sc_sha retain the little-endian first-eight-byte projection. Preserve domain prefixes and incremental compression when input is segmented.

## [FNV-1a and word variants](DUPLICATES.md#family-17)

`game/data`, `gpu/device`, `js/value`, `model`, `sdui/wire`, `store/collection-api`

```text
base_fnv64(prior: 0xcbf29ce484222325, s: s)
base_fnv64(prior: hash, s: s)
```

checksum. Feed exact byte serialization in order. jv_hash_word and ca_mix require low bytes first. Keep whole-word xor for non-byte model or collection payloads. Do not substitute for SipHash, FxHash or the markdown label hash.

## [Float input and decimal conversion](DUPLICATES.md#family-18)

`engine/core-eval`, `engine/stdlib`, `js/value`, `num`, `store/collection-api`

```text
base_float(s: s, single: false, edit dst: bits)
base_float(s: s, single: true, edit dst: bits)
```

number. Parse binary64 or directly rounded binary32 into one u64 on zero status. Check application grammar and non-finite policy separately. serde_json’s default decimal conversion belongs to json.

## [Bit sets](DUPLICATES.md#family-19)

`gpu/device`, `gpu/manifest`, `kernel/schema`, `scene`

```text
base_bit(edit words: words, id: id, op: 0)
base_bit(edit words: words, id: id, op: 1)
base_bit(edit words: words, id: id, op: 2)
```

table. Test, insert and clear return previous membership or 2 out of range. One u64 per 64 bits. Preserve sc_set’s exact four-word requirement and scene’s reserved bit 63. Keep read-only tests where an edit borrow is unavailable and preserve GPU slot diagnostics.

## [Float output](DUPLICATES.md#family-20)

`engine/core-eval`, `js/value`, `num`, `sdui/wire`

```text
base_display(bits: x, single: false, json: false, edit dst: dst)
base_display(bits: x, single: true, json: false, edit dst: dst)
base_display(bits: x, single: false, json: true, edit dst: dst)
```

number. Rust Display for binary64 or binary32 and serde_json spelling for finite binary64. Keep JS, CSS and custom exponent thresholds and negative-zero handling where different.

## [Base64](DUPLICATES.md#family-22)

`canvas`, `filesystem`

```text
base_encode64(s: s, edit dst: dst)
base_decode64(s: s, edit dst: dst)
```

codec. Standard alphabet and canonical padding. Replace the standard filesystem paths. Keep canvas’s liberal padding and final one-digit acceptance unless the input contract is already strict.

## [CRC-32 variants](DUPLICATES.md#family-23)

`store/reader`, `store/web`

```text
base_crc32(prior: prior, s: s, castagnoli: false)
base_crc32(prior: prior, s: s, castagnoli: true)
```

checksum. IEEE and CRC-32C respectively. Begin at zero and pass the previous finalized value to continue. Keep other polynomial parameters local.

## [SHA-512](DUPLICATES.md#family-30)

`data/crypto`

```text
base_sha512(s: s, edit dst: digest)
```

digest. Require 64 on success. Keep partial-block and prefixed streaming APIs where callers rely on them.

## [Percent encoding and decoding](DUPLICATES.md#family-29)

`location`

```text
base_hex_digit(n: as_u32(c)>>4, upper: true)
base_hex_digit(n: as_u32(c)&15, upper: true)
base_nibble(as_u32(c))
```

Only the digit primitives are shared in 004. Keep location’s safe sets, percent marker, plus rules, malformed escape policy and fragment processing.

## Contracts retained by their owners

No equivalent 004 call for these specialized hashes. Leave the listed implementation in place. In particular, changing the algorithm can change persisted bytes or deterministic sequences.

| Family | Crate and retained function |
| --- | --- |
| [SplitMix](DUPLICATES.md#family-21) | `engine/api` `ea_generation`, `game/core` `gc_mix`, `store/conformance` `sc_pick` |
| [Folded visit hash](DUPLICATES.md#family-24) | `scene` `scene_position` |
| [FxHash](DUPLICATES.md#family-25) | `kernel/schema` `sc_hash_word`, `sc_hash_bytes` |
| [LZ hash](DUPLICATES.md#family-26) | `game/core` `gc_lz_hash` |
| [Modified MD5 for DXBC](DUPLICATES.md#family-27) | `gpu/manifest` `gm_checksum` |
| [Multiply then xor](DUPLICATES.md#family-28) | `markdown` `md_note` |
| [SipHash](DUPLICATES.md#family-31) | `game/data` `gd_keyed`, `gd_finish`, `gd_hash_bytes`, `gd_hash_str`, `gd_hash_raw`, `gd_sip_round`, `gd_digest` |
| [Spatial key hash](DUPLICATES.md#family-32) | `game/spatial` `game_space_home` |

## Snapshot 004 audit update

Use 004 codec.lsrk when combining codec and radix in one standalone
source. The private nibble helper in 002 and 003 codec collides with
003 radix’s public base_nibble. The 004 rename leaves all public calls
unchanged. At 4c2a6677 no other crate vendors both definitions. The
codec-only copies in auth/test-idp, data/seam, game/playtest, gpu/web/fixture,
kernel/style, modules/schema, scene and sdui/server should refresh before
adding radix. No eq_at fixes are required in 001 through 003.

## SHA-2 in 004

Use digest.lsrk alone. Supply separate output and check the returned
length before publishing. Failure returns zero without writing.

```text
base_sha256(s: data, edit dst: dst)
base_sha384(s: data, edit dst: dst)
base_sha512(s: data, edit dst: dst)
crypto_digest(sha: 384, data: data, edit dst: dst)
```

The first three return 32, 48 and 64 respectively. The dispatcher
accepts 256, 384 or 512. The following inventory is at 4c2a6677.

| Crates with local work | What to replace or retain |
| --- | --- |
| data/crypto | The SHA-384/512 body in sha512.lsrk and dispatcher in digest.lsrk are the originals. The snapshot includes both verbatim. Use a single copy per graph. |
| diag, filesystem, gpu/manifest, grants, kernel/schema, store/collection-api, store/operation | Local SHA-256. Use base_sha256 for a contiguous input. Keep domain prefixes, truncation, hex spelling and incremental state for segmented messages. See the [function list](DUPLICATES.md#family-16). |
| fs, modules/subtle-crypto | Local incremental SHA-384/512 framing over vendored crypto_compress. Use one-shot calls only for complete messages. Preserve the streaming and KDF paths. |
| trust | std SHA-256 and crypto SHA-512 callers. Keep public-key verification framing. Avoid joining a second sha256_digest definition. |
| delivery, js/ibex, session/host, session/host/engine | Vendored data/crypto or diag copies. Preserve prefixed and incremental interfaces. |
| auth/test-idp, contract/certify, data/seam, kernel/style, loader, modules/schema, plan, plan/observe, plan/schema, sdui/server, store/collection | Already carry base digest. Refresh for SHA-384. Check private compressor and initialization calls in joined sources, especially modules/schema. |

The data/crypto source uses two-space indentation. Import digest as a
sibling. If manually concatenating code, use one indentation convention
throughout the assembled unit. Do not also append std/sha256.lsr.
