# Proposed sync-flush message proof boundary — Draft, 2026-11-10 UTC

[inferred] Proposal for a later prototype and proof, not a decoder, theorem
or ratified product API. Context: [LLP 0010 §12](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#12-direction-panel--2026-11-09),
[original tiers](CONTRACT.md), and [the pinned gateway](BOUNDARY-GATEWAY.md).
No instruction-model extension or product change is assigned here.

## What one message means

[observed] The product encoder fixture (`fixture/server.ts:35–61`) and tests
(`discord/gateway.test.ts:53–81`) use one `createDeflate()` per connection,
writing each JSON document and calling `Z_SYNC_FLUSH`, never finishing the
stream between messages. The client always calls `Unzlib.push(..., false)`
(`gateway.ts:170`). All six frozen connections begin with `78 9c`; every
one of the 102 packets leaves system zlib at `data_type=128`: an ended
nonfinal block, zero unused bits (`gateway-bench/stream_state.py`,
[stream-state receipts](gateway-bench/recorded/stream-state.jsonl)).

[inferred] In RFC 1950/1951 terms, the connection has **one** zlib CMF/FLG
header, then a continuing DEFLATE stream. With no preset dictionary the
header is two bytes; FDICT would add a four-byte DICTID and is outside this
profile. A gateway message is a run of complete **nonfinal** DEFLATE blocks
followed by the empty stored block emitted by sync flush. The stored block
aligns to the next byte before its LEN=0/NLEN=65535 fields. The final four
bytes are `00 00 ff ff`; the preceding bits contain its BFINAL=0/BTYPE=00
header and discarded alignment bits. The suffix alone does not prove that
the preceding bitstream parsed or even reached a valid block boundary.
The next packet starts at a fresh block header on a byte boundary.

[inferred] `Z_SYNC_FLUSH` does **not** reset the LZ77 history. Up to 32 KiB
of earlier output crosses messages. Huffman tables are block-local, so no
table, bit reservoir, partial code or pending match must survive a successful
whole-message call at this boundary. This is simpler than resumability at
arbitrary byte/output boundaries. Z_FULL_FLUSH and per-message zlib streams
would be different contracts and would remove the dependency being measured.

[observed] RFC-shaped source behavior is visible in pinned zlib-ng 2.2.5
`deflate.c`'s sync/full-flush handling and `inflate.c:488–552,1113–1189`'s
header, checksum and boundary state machine. Pinned fflate `src/index.ts:1238–1242,2145–2168`
validates its initial zlib header and delegates to `Inflate`; with `final=false`
it neither removes a trailer nor computes/checks Adler-32. Even `final=true`
only removes four bytes here; this Unzlib implementation has no Adler comparison.

[inferred] RFC 1950's Adler-32 belongs to the **end of the complete zlib
stream**, after a BFINAL=1 DEFLATE block, not to a sync-flush message.
Normal gateway disconnect abandons this open stream. No Adler-32 is ever
checked by the observed client path, including at disconnect. This proposed
message API omits Adler entirely and refuses BFINAL=1; finalizing a complete
RFC 1950 stream would require a separate contract. TLS authentication is
outside this theorem and does not make an absent format checksum present.

## Proposed call, state and limits

```c
int64_t laser_gateway_message(GatewayState *state,
    const uint8_t *src, size_t n, uint8_t *dst, size_t cap,
    void *tables, size_t table_bytes);
```

[inferred] `state` begins reset, with an empty history and `header_seen=false`.
On the first call `src` includes CMF/FLG; later calls have no wrapper header.
Persistent state is the last `min(window_limit,total_output)` bytes in logical
order (possibly a ring), their count/index, the advertised window limit,
header-seen and poisoned flags. Do not require an unbounded total-output
counter. Tables/work buffers are caller-owned and unobserved between calls.
Reserve **32 KiB history plus at most 32 KiB tables/control scratch** as a
prototype budget; this is proposed, not a measured implementation requirement.

[inferred] Return `0..cap` output bytes on success; negative means refusal.
Source is read-only; source, destination, state and table storage are disjoint
and remain live for the call. No readable source padding or writable output
slack is granted; arbitrary source/destination alignment is valid. All loads
from output must be from initialized data. A match's overlapping bytes obey
the increasing-byte LZ77 recurrence, not a snapshot copy. Preserve the C ABI.
On success append exactly the returned bytes to logical history and keep its
last window-limit bytes. The result and state are independent of unused
scratch, output suffix, backing alignment and unrelated prior connections.

[inferred] Prototype resource limits: **n <= 16 MiB, cap <= 16 MiB**;
admission must check these before dereference/allocation, and an output longer
than cap must be refused without an out-of-bounds write. These are proposed
kernel limits, **not existing gathered/inflated packet limits in the app**.
They cover the measured 3 MiB READY and the source's 16 MB heap incident,
but product acceptance of larger packets remains an integration decision.
Bound work on malformed input by input/output caps, bounded alphabets and
progress in parsing/copying; a finite step bound must be part of the proof.

[inferred] On refusal, source and memory outside the declared writable regions
remain unchanged; output prefix and history may be clobbered, and state becomes
poisoned. Refuse every further call until reset. The host must close/reconnect,
as its existing invalid-payload route already does. This avoids promising
transactional rollback of an in-place history that the implementation has not
built. Reset clears history availability and framing without inspecting old
bytes. Socket lifetime, queue order and ensuring one owner per state remain
host obligations.

## Parsing and strictness profile to register

1. [inferred] Header once: CM=8, CINFO<=7, FCHECK modulus 31, FDICT=0;
   ignore FLEVEL. Enforce distances <= `2^(CINFO+8)` and <= available history
   plus this call's produced prefix, with absolute maximum 32,768.
2. [inferred] Support stored/fixed/dynamic RFC 1951 blocks and empty output.
   Refuse BTYPE=3, any BFINAL=1 in this open-stream profile, truncation,
   LEN/NLEN mismatch, bad/repeated headers, arithmetic overflow and capacity
   exhaustion. A header-like byte pair in later DEFLATE data is ordinary data;
   do not scan for/reject it by byte value.
3. [inferred] Refuse oversubscribed Huffman sets, invalid code lengths/precode,
   HLIT above 286, missing EOB, repeat 16 without a previous length, or repeat
   overflow past the combined literal/distance lengths. Allow repeats across
   that alphabet boundary. Use the zlib-compatible completeness profile:
   complete precode; literal/distance one-symbol one-bit exception; empty
   distance alphabet allowed only while no match selects it. Reject actual
   use of literal/length 286–287 or distance 30–31 and invalid table slots.
4. [inferred] For compatibility accept length 284 plus extra value 31 as 258,
   as the original S0's stock decoders do. This explicitly differs from
   CONTRACT.md's proposed stricter rejection; it must be named in the eventual
   declarative specification rather than inherited accidentally from a speed oracle.
5. [inferred] Require exact source consumption ending **after** an empty
   nonfinal stored block at a byte boundary. Refuse missing sync flush,
   bytes after the declared boundary, or a packet ending in a partial block.
   Ignore stored-block alignment bits; do not demand zero padding. Do not
   confuse the four-byte suffix with a sufficient grammar check. Multiple
   complete flushes cannot reveal JSON-message boundaries from DEFLATE alone:
   the host supplies exactly one packet extent; JSON validity is outside.

[inferred] A second independent bit/block oracle and malformed-input corpus
are required before proof. Current arms agree on the valid frozen bytes;
that does not establish identical malformed refusal behavior, the proposed
window/extent policy or a theorem. All new bounds and strictness work must
be inside prototype timing; do not borrow an unchecked C parser/copy helper.

## Relation to the original tiers

| [inferred] Tier | Relation |
|---|---|
| (i) raw one-shot | Reuses its block grammar and LZ77 semantics, but drops its BFINAL completion rule and adds an incoming/outgoing window. A packet is not an independently final raw stream. |
| (ii) zlib one-shot | Reuses header checks once per connection. It does not claim complete RFC 1950 decoding or trailer validation. No checksum may be silently removed from a tier-(ii) claim. |
| (iii) resumable stream | This is a **restricted message-boundary slice**: persistent history, complete blocks, byte-aligned entry/exit. Arbitrary in-message suspension still needs a reservoir, partial table/match/parser state and a larger theorem. |

[inferred] A sufficiently fast bounded native whole-message call could replace
the current in-message scheduling for the measured sizes; that is not proven
by a kernel benchmark. If phone turn budgets or larger documents still require
mid-message yields, the product adapter needs tier (iii)'s richer resumability.
