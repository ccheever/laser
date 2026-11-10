# Gateway fragment-shaped C — Draft

[observed] This is the C ceiling experiment authorized by the lane brief;
[LLP 0006.043.000 §4](../../../llp/0006.043.000-derivation-program.plan.md#4-record)
registers the gate, and §6 places proof/word work after it. Orientation read
LLP 0000, the empty foundation, current links, the gateway report/contract/ISA,
LLP 0002.003.003 §2 and the LZ4 prototype method. No model, product, compiler,
LLP status or scope fence changes. Only this directory and the native harness arm
are changed. Hand-off: the orchestrator; a C pass would still require words.

## Boundary and persistent state

[observed] `inflate_msg.h` exposes the exact proposed message signature and reset.
The [gateway contract](../CONTRACT-GATEWAY.md) governs acceptance. `GatewayState`
has a 32,768-byte ring and five 32-bit fields: available byte count, next ring
index, advertised power-of-two window, header-seen, poisoned. It occupies 32,788
bytes including the ring. No unbounded output counter, Huffman table, bit state
or pending match crosses successful calls. Reset changes only the five fields;
unavailable history bytes are never consulted. Zero output returns without
output-pointer arithmetic or a history copy. All negative returns poison the
state. Subsequent calls refuse until reset, including calls with empty buffers.

[observed] State, exact input and output extents and scratch must be disjoint and
live; pointers plus extents must be representable. Input/output alignment is
arbitrary. Scratch requires uint32_t alignment and at least 7,504 bytes; the
public budget is 8,192 bytes, well below 32 KiB. There is no allocation, recursion,
libc copy, intrinsic or indirect call in the decode path. All algorithm loops are
structured. Immutable fixed tables belong to the image, not persistent state.

[observed] A packed, aliasable struct with one uint64_t field expresses an
unaligned scalar load/store on this little-endian target. These layout/alias
attributes introduce no operation or intrinsic. The build uses `-fno-builtin`
and `-fno-stack-protector`; the decoder object has no undefined external symbols
(`recorded/no-external-symbols.json`). Clang's default stack-guard version and
earlier pilots were superseded before the final sessions and retained privately.

[observed] A ring avoids copying 32 KiB *into* a destination prefix on every tiny
message and keeps the exact proposed ABI. If distance exceeds the current output
count, validate it against available history and split its initial history portion
at most once at the ring end. Copy those one/two contiguous spans; then continue
in the current output. Matches wholly in output pay no ring-wrap test. On success
append min(output length, window limit) bytes using at most two contiguous copies.
When output exceeds the window, skip its earlier prefix. Logical history export
is a diagnostic outside timing; the actual history update is inside timing.

## Reader and tables

[observed] The reader is a uint64_t low-bit reservoir plus uint32_t input cursor,
bit count and refusal flag. When more bits are needed, an eight-byte load is
allowed only with eight bytes remaining. Shift/OR that load into the reservoir,
advance by floor((63-bits)/8), and credit only those whole bytes (56–63 bits after
refill). A few high lookahead bits overlap the next refill and are never credited
prematurely. The exact tail loads individual bytes. Stored blocks discard only
alignment bits, validate LEN/NLEN, return prefetched whole bytes to the input
cursor, then copy their declared length. Input padding is never required.

[observed] Each 32-bit Huffman entry packs `value:16 | op:8 | consumed_bits:8`.
Operations are literal/precode (0), length/distance base plus extra-bit count
(16..29), EOB (32), invalid (64), or a second-level table width (1..15). Dynamic
literal/length roots request nine bits, distances six; actual roots clamp to the
minimum/maximum lengths. Fixed roots are nine/five and generated once as constants
by `generate_fixed.py`. Precodes request seven bits. There are 852 literal,
592 distance and 128 precode slots, 320 length shorts and 288 sorting shorts.

[observed] The builder adapts Mark Adler's bounded canonical table algorithm;
its attribution and original license are retained. Count nonzero lengths, check
the Kraft sum for oversubscription/completeness, sort symbols by length then
number, enumerate reversed codes and replicate short entries. Allocate a
secondary table using the remaining length counts, with explicit slot bounds.
Only internally established lengths 0..15 reach it. A dynamic block costs at most
three bounded builds plus 318 combined lengths; no scratch-wide clearing occurs.
No cache/reuse heuristic depends on a message/file. Small fixed blocks build
nothing. Small dynamic blocks necessarily pay the same strict build cost.

## Fast loop and initialized output

[observed] Fast entry requires eight input bytes and 272 remaining output bytes.
Refill when fewer than 48 bits remain; a complete length/distance token consumes
at most 15+5+15+13=48. Resolve at most two lookups per alphabet, extract extras,
and check distance against both advertised window and available history+output.
A token emits at most 258 bytes, so the slack check subsumes its capacity check.
Literal output is one byte. Reserved symbols and invalid slots still refuse.

[observed] Output-local matches use sequential 16-byte transfers at distances
at least 16, eight-byte transfers at distances 8–15. The last transfer can extend
at most 15 bytes beyond a logical match, always within cap. For distances 1–7,
seed eight bytes by the increasing-byte recurrence, then use an equivalent
distance that is a multiple of the true distance and at least eight. Continue
with eight-byte transfers. Extra bytes are unobserved; subsequent match loads
can select only bytes before their own decoded cursor. Every load is from prior
initialized history or an earlier transfer, including the small-distance seed.

[observed] Near either extent, the generic decoder uses exact capacity checks
and exact copies: 16/8 bytes only when both match length and distance admit them,
then byte tails. A history match copies only its logical extent. No unused input,
output suffix or scratch byte can affect acceptance or returned bytes. Proof would
need reservoir credit, initialized-prefix/periodicity and ring-order invariants.

## Checks and cost

| [observed] Check | Placement and work |
|---|---|
| n/cap <= 16 MiB, scratch extent, poisoned state | Entry, before input/output/scratch access |
| CM=8, CINFO<=7, FCHECK, FDICT=0 | First call only; window limit stored |
| BFINAL=0, BTYPE != 3 | Each block header |
| Stored LEN/NLEN and source/cap extents | Each stored block, before copy |
| HLIT<=286, complete precode, repeat source/count, EOB present | Dynamic header/build only |
| Oversubscribed/incomplete trees | Every build; one-symbol one-bit exception only for literal/distance |
| Empty distance alphabet | Invalid slots; allowed until selected by a match |
| Reserved 286–287 / 30–31 and invalid slots | Entry op test before any corresponding output/history read |
| Distance <= window and available prefix | Every match, before any history/output load |
| Output capacity | Generic token; fast-loop 272-byte guard admits worst token |
| Truncation | Each exact refill or fast refill guard |
| Exact extent after empty nonfinal stored block | Block boundary; suffix alone is insufficient |
| Poison on refusal | Public wrapper, every refusal path |

[observed] Length 284 with extra value 31 is accepted as 258, stored padding is
ignored, repeats may cross alphabets, and multiple complete flushes within the
host extent are allowed. JSON, checksums and incomplete-call resumability are
outside this boundary. A later wrapper-looking byte pair is parsed as DEFLATE,
with no byte-value scan for a repeated header.

## Instruction forms for a near-identity word version

[observed] The following forms exist in the unchanged pinned model, evidenced by
[the accepted actual-word inventory](../gateway-bench/recorded/isa-forms.md)
and `validator/Validator/Arm64/Decode.lean`. This maps operations to available
forms; it does not claim clang's complete output is a model-certified image.

| Hot operation | Available forms |
|---|---|
| Remaining-extent and slack guards | `sub.w32.shift`, `subs.w32.imm/shift`, `b.cond`, `cbz/cbnz.w32` |
| Byte/eight-byte input loads | `ldr.b/x.unsigned`, `.register`, `.post` after guarded address calculation |
| Refill cursor/bit arithmetic | `add/sub.w32`, `ubfm.w32` (LSR/LSL aliases), `and.w32.imm` |
| Reservoir shift/OR | `lslv/lsrv.x64`, `orr.x64.shift`, `ubfm.x64` |
| Root and subtable masks | `and.w32.imm/shift`, `lslv.w32`, `sub.w32.imm` |
| Table index/address and load | `add.x64.shift/extend`, `ldr.w.unsigned` with precomputed address |
| Entry fields/extras | `ubfm.w32`, `and.w32.imm/shift`, `lsrv.x64`, `add.w32.shift` |
| Op/reserved/EOB branch | `tbz/tbnz`, `cbz/cbnz.w32`, `b.cond` |
| Literal store | `str.b.register/.unsigned/.post` |
| Distance/available history checks | `add/sub.w32`, `subs.w32.shift`, `b.cond` |
| Ring start/split | `add/sub/and.w32`, `subs.w32`, `csel.w32` |
| Exact byte recurrence/short-distance seed | `ldr.b`, `str.b`, `add/sub.w32/x64`, `b.cond` |
| Eight-byte match transfer | `ldr.x`, `str.x`; each load precedes its store |
| Sixteen-byte match transfer | two scalar X transfers or one `ldr.q` + `str.q`; dist>=16 |
| Copy cursor and loop | `add.w32.imm`, `subs.w32.shift`, `b.cond` |
| Direct helpers/return | `bl`, `ret`; ABI save/restore via GP pairs or single loads/stores |

[inferred] No semantic operation needs Q pairs, wider LD1R/DUP broadcasts,
unscaled Q/H loads, division or BLR. Adjusted addresses replace signed halfword
loads; scalar shifts/OR/stores replace table broadcasts. Literal tables are
PC-relative image data (`adrp`/`add` are modeled). Compiler vectorization can
choose unavailable forms anyway, which is why both normal and vectorization-off
builds are reported. An eventual word image still needs an every-word audit,
ABI/memory/termination proof and a fresh speed gate.

[observed] `audit.py` passes every disassembled compiler word to the pinned Lean
decoder. The normal C library has 99 unsupported static sites in 2,925 words;
the vectorization-off library has 13 in 2,150 words. The latter are eight signed
halfword loads (use adjusted bases), two Q-pair zero stores (use single Q stores),
two MOVI.2D zero forms (use MOVI.16B), and EON (use EOR then MVN/ORN). The normal
compiler also chooses Q pairs, wider broadcasts, bitfield insertion and some
addressing variants. These are compiler choices, not a claim of audited words.
The complete unsupported words/forms and unchanged model hashes are retained in
`recorded/compiler-isa.json`. In particular, disabling vectorization alone does
not make an image model-restricted.
