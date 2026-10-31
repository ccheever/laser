# LZ4 S0 boundary — Draft, 2026-10-31

[inferred] Recommend **independent LZ4 blocks with strict format checks**, without
a dictionary or entropy stage. This is a proposed boundary, not a proof or an
accepted RFC amendment. Governing context is [LLP 0002.003 §3.3–§3.6](../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).

## Candidates

| Candidate | Work inside the proposed claim | Additional work / comparator |
|---|---|---|
| [inferred] (i) Independent LZ4 block, recommended | Token/length parsing, literals, overlap-aware matches, all bounds and strict refusals, exact decoded bytes | `LZ4_decompress_safe` 1.10.0 on valid blocks; the strict facade below on arbitrary bytes |
| [inferred] (ii) LZ4 frame | Magic `0x184d2204`, FLG version/reserved bits, BD/reserved bits, optional content size and dictionary ID, block headers, compressed or raw blocks, end mark, size accounting | Block maxima 64 KiB / 256 KiB / 1 MiB / 4 MiB; dependency/dictionary policy; header checksum and optional block/content xxHash32 checksums |
| [inferred] (iii) zlib-wrapped DEFLATE | Bitstream, stored/fixed/dynamic blocks, canonical Huffman table construction and validation, length/distance decoding, window and stream state | zlib header, Adler-32, preset dictionary policy, resumable sync-flush stream; reference zlib or libdeflate for independent buffers, zlib for streaming |

[observed] The supplied `doc/lz4_Frame_format.md` defines the frame header
checksum as bits 8–15 of xxHash32 of the descriptor, seed zero. Optional block
checksums hash the stored block; the optional content checksum hashes decoded
content. A frame implementation must also distinguish uncompressed blocks by
the high bit of the block-size word and handle unsupported dictionaries explicitly.

[inferred] No frame parser or checksum is implemented here. If a later frame
shell keeps checksums outside the word theorem, name the external functions
`LZ4F_getFrameInfo` / `LZ4F_decompress` and `XXH32`, and time their work. Such an
artifact may claim block decoding only, not verified frame decoding or verified
corruption detection. Prefer bringing all checksums inside any eventual frame
headline rather than calling an unchecked shell a proved decompressor.

## A real incompatibility in the requested boundary

[observed] The hash-verified 1.10.0 `lib/lz4.h:193–208` promises bounded source
reads and destination writes on malicious data and negative return on detected
malformation. **It does not promise to detect every violation of the block
specification.** Its block-format document explicitly calls offset zero invalid,
then describes the reference decoder clearing that match rather than necessarily
refusing it. The implementation contains zero-initialization for this case.

[observed] Consequently the simultaneous requirements “refuse every malformed
block” and “agree with raw `LZ4_decompress_safe` acceptance” cannot both hold.
The raw-reference exceptions include offset zero and ending conditions masked
by spare capacity (last-match distance < 12, or fewer than 5 final literals).
Exact counterexamples and counts for the generated test cases are retained in
`bench/recorded/differential.json` and
[`validator-lz4/agreement.json`](../../validator-lz4/agreement.json).
The four-final-literal witness `1f 78 01 00 00 40 61 62 63 64` returns
−6 in raw safe at capacity 24, and 24 at capacities 25 and 100; the strict
profile refuses at every capacity.
These are API behavior differences, not undefined behavior at a valid safe API
call. Partial destination contents after failure are unspecified and unobserved.

[inferred] Resolve by the strict format contract, never by majority. Arm (a)
and both (c) builds refuse these blocks. `b-safe` remains the **unmodified raw
reference**, used as the speed denominator. `b-strict` is a named, timed facade:
run the strict structure-only parser, then `LZ4_decompress_safe`. It supplies the
same acceptance and output contract as (a)/(c). Differential testing checks all
five entries and separately records every raw-reference disagreement. Nothing
here claims raw-reference acceptance equivalence; the orchestrator must retain
this exception or choose the API-compatible, less strict claim before proof.

## Entry and exact refusal rules

[inferred] S0 calls have disjoint immutable `src[0,n)` and writable `dst[0,cap)`,
arbitrary byte alignment, `0 <= n, cap <= 2^30`. Metadata supplies exact
compressed length and a decoded-size upper bound; it is not embedded in a
block. Return a decoded count `0..cap`, or a refusal. Numeric negative error
positions from the reference are projected to a boolean refusal. Buffers are
allocated before timing. There is no allocation, recursion, retained state or
external dictionary in a call. The C ABI is `(src_ptr, n, dst_ptr, cap) -> i32`;
the source uses `[]u8` plus a borrowed `List<u8>`, a flat scalar result and
bounded `while` loops. Only the native adapter's descriptor construction is
outside the source body.

[inferred] Refuse precisely when the following parser cannot finish:

1. Reject zero compressed bytes or resource-limit/descriptor violations. Read
   one token. Its high nibble starts the literal count. If it is 15, require
   extension bytes, adding each byte until one is less than 255. A terminating
   zero is required even when the nibble already names the exact length.
2. Reject a missing extension terminator, any arithmetic overflow, a length
   exceeding remaining source bytes, or a length exceeding remaining output
   capacity. Implement additions by comparison against remaining capacity,
   before addition. Copy exactly that literal run.
3. If the run ends exactly at input end, this is the final sequence. It has no
   offset. After any match, require at least five final literals and the last
   match start at least twelve bytes before the **actual decoded end**. An
   all-literal block may be shorter than five bytes. The final low nibble is
   ignored; for `cap=0`, accept only the canonical one-byte `00` block, matching
   the reference's special case. Return the actual decoded count.
4. Otherwise require two offset bytes, little endian; reject zero or an offset
   greater than the number of bytes already decoded. The low nibble plus four
   starts the match count. If the nibble is 15, consume its mandatory extension
   sequence as above, starting at 19. Reject overflow or insufficient capacity.
5. Copy the match from earlier output in increasing byte order. For each `j`,
   `dst[o+j] = dst[o+j-offset]`; newly generated bytes are visible to later
   iterations. Continue at a new token. A block ending with a match, an
   incomplete offset, or trailing bytes that cannot be parsed is refused.

[inferred] On success every arm must return the same count and identical bytes
in `dst[0,count)`. On refusal only the refusal is observable: an arm may have
written a different partial prefix, but may not touch bytes outside capacity.
On success bytes between the decoded end and capacity are unspecified. Output
initialization, physical padding, alignment and previous calls cannot change
acceptance or the decoded prefix. Fast reference decoding is an exception: it
is tested only on already validated immutable generated inputs, with exact
decoded sizes; it has no malformed-input or memory-safety claim.

## Padding, slack and wild copies

[inferred] The primary contract grants **zero readable input padding and zero
writable slack beyond `cap`**. All arms receive the same exact compressed length
and capacity. Primary corpus timings use `cap = known decoded size`. A future
proved decoder may use wide loads/stores only after proving that the entire
access lies in the advertised source or output buffer. The source scalar loops
write only the decoded prefix; the reference may overwrite future output bytes
inside capacity, including after a refusal. Those bytes are unobserved.

[observed] The reference's 8/16/32-byte wild copies run beyond a **copy's logical
end**, with guards keeping them within the overall source/destination buffers.
Its safe API does not require caller padding or permit writes past capacity.
Thus extra external slack is not the source of its usual speed. Small offsets
use sequential 8-byte copies and repeated patterns for offsets 1/2/4; a single
snapshot of an overlapping source range does not implement the byte recurrence.

[inferred] Differential tests place four arbitrary input-padding patterns and
four destination initialization/slack patterns around the *unchanged* logical
length/capacity and rotate starts through 32 alignments. Sentinel checks reject
any write past capacity; separate guard-page calls put the exact source and
destination ends against inaccessible pages. Physically present test padding
is not permission to access it. A diagnostic timing gives **64 extra bytes of
advertised capacity**, on valid inputs only, and reports that effect separately.
It changes the API capacity, so it is not an acceptance comparison on malformed
inputs and does not silently alter the primary boundary.

[inferred] A future slack-enabled contract would have to distinguish logical
capacity from physical writable extent, specify initialization/readability of
any output bytes read speculatively, and prove padding independence. S0 grants
no such access. The shared entry/region/export work remains necessary: the S3
entry ABI described in [JSON's Floor](../json/proto/STAGE2.md) is lexer-specific.
