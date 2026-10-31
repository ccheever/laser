# JSON S0 boundary (Draft, 2026-10-30)

[inferred] The recommended showcase is tier (iii), **JSON parsing to an ordered
tape, with a named numeric-value conversion outside the proposed theorem**.
A boolean cannot support the full parsing headline; stage 1 alone leaves the
serial parser unclaimed. This recommendation and the proposed bar are not a
proof or a registered change to the RFC. Governing boundary:
[LLP 0002.003 §3.3](../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).

| Tier | Result and checks | Candidate proof boundary | Timed incumbent |
|---|---|---|---|
| [inferred] (i) validation | Boolean for a complete RFC 8259 text under the limits below; UTF-8, escapes, surrogate pairing, grammar, depth and numeric refusals checked | Complete accept/reject predicate, no value conversion required | Eager simdjson DOM parse, discard tape; allocation reused |
| [inferred] (ii) structural indexing | Ordered byte positions of operators and scalar starts; UTF-8, balanced unescaped quotes, and no raw control byte in strings; nonempty index | Lexical indexing predicate and exact positions | `internal::dom_parser_implementation::stage1(..., stage1_mode::regular)` |
| [inferred] (iii) full tape | Grammar and all refusals of (i); ordered container events, unescaped UTF-8 strings including keys, numeric spans, booleans and null | Tape projection with numeric source spans and numeric refusals | DOM `parse`, which runs stage 1 and stage 2 and also converts numbers |

[observed] simdjson 5.0.4's stage 1 is reachable through its exposed **internal**
implementation API, not a stable public validation API. Its source explicitly
describes scalar starts and the unclosed-string/control/UTF-8 checks
(`src/generic/stage1/json_scanner.h`, `json_structural_indexer.h` in the
hash-verified supplied archive). Stage 1 accepts inputs such as `[1,]`, `tru`,
`"\q"`, and nesting beyond the full parser's limit. Consequently tier (ii)
is **not RFC 8259 validation**. Equality is tested within each tier, not by
equating stage-1 success with a complete parse. Escape spelling and surrogate
pairing belong to the serial stage. No grammar or depth claim is made for (ii).

[inferred] More precisely, a quote is escaped when immediately preceded by
an odd run of backslashes, even outside strings on malformed input. Unescaped
quotes toggle string state. Discard string interiors and closing quotes from
the index. Outside them, emit each operator in `[]{}:,`, and each non-whitespace
byte whose predecessor is whitespace, an operator or an unescaped quote;
the start of input also provides that predecessor boundary. This includes
scalar starts and opening quotes at such boundaries. No end sentinel belongs
to the projected result. This definition matches the pinned stage-1 scanner,
including on inputs which are not complete JSON.

[inferred] Pure unbounded RFC grammar validation is a defensible version of
tier (i), but it is not the measured numeric profile: RFC 8259 permits range,
precision and depth limits. This S0 names the same limits for validation and
tape parsing, so a finite-number refusal cannot silently leave the claim.
Unpaired `\uD800`–`\uDFFF` escapes are refused; this is the Unicode scalar
string profile, rather than accepting every sequence admitted by the RFC's
ABNF. Duplicate object keys are accepted and retained in input order. A BOM,
comments, trailing commas, multiple documents and non-JSON whitespace are
refused. Top-level scalars are accepted. JSONL/NDJSON files are tested as one
document and may therefore be refused.

[inferred] The shared call boundary is immutable `src[0..n]` plus **64
readable bytes** (`SIMDJSON_PADDING` in the pinned version). Padding bytes
are arbitrary, excluded from input length and result, and may not be written.
All arms accept unaligned input. The input size limit is **64 MiB**; this is
an S0 resource limit, within simdjson's 32-bit indexing and Laser's `size`
range. The maximum number of simultaneously open arrays/objects is **1024**.
The caller allocates `n+3` index slots, `n+2` 24-byte event slots and `n+64`
string bytes and `n+64` numeric conversion scratch bytes before timing. These
deliberately loose bounds require at most one event per input byte plus the
two spare slots. No parse call allocates.
Only initialized prefixes are observed. Recursion uses the host stack in S0;
there is no explicit proved stack or memory bound theorem.

[inferred] Number syntax is `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`.
With no dot/exponent, the accepted range is `[-2^63, 2^64-1]`, with signed
storage through `2^63-1` and unsigned storage thereafter. With a dot/exponent,
the exact absolute decimal value must be **less than `2^1024 - 2^970`**,
the binary64 round-to-nearest-even overflow midpoint. Underflow is accepted;
negative zero is preserved for floating syntax. Refusals use decimal digit
comparison, with exponent saturation at 1,000,000,000 (larger than the maximum
mantissa length allowed by the input cap). This saturation preserves the
exact finite/overflow decision for this length bound.

[inferred] **`convert_numbers_outside_claim`** is the named host conversion
for Rust and both Laser builds. It changes accepted numeric spans to signed
64-bit, unsigned 64-bit or binary64 values. It runs **inside the tape timing**,
but outside any proposed theorem. simdjson performs the corresponding work
inside its stage 2; no extra conversion is charged to it. All arms' tape
timings include numeric conversion. Tier (i)'s scalar arms check numeric
refusals without converting; simdjson's eager route necessarily does more.
The timed and proved boundaries are therefore explicitly different here.

[observed] The named host conversion normalizes long-exponent literals to
scientific notation in preallocated scratch. A directed case, `0.` followed
by 999,999 zeroes and `1e1000000`, is exactly 1; direct Rust `f64` parsing
returns zero while simdjson returns 1. Normalization preserves the contract's
decimal value and fixes this disagreement without moving refusal outside
the parser. Source: `harness/src/parser.rs`, regression
`cancelling_long_exponent_conversion`.

[observed] The round-2 stage-2 prototype defaults to the named host pass
`json_simd_convert_tape`: after Laser returns, it walks the returned spans,
converts integers, and calls simdjson 5.0.4's
`simdjson::internal::from_chars(first,end)` for floating syntax. This is the
bounded fast_float converter in the already linked, hash-checked archive.
The whole pass is outside the claim and inside tape/serial timing. The
`original` and streamlined `rust` converter options remain diagnostic
controls; the S0 arms use the conversion described above. The range refusal
and canonical projection are unchanged. Round-2 measurements and bitwise
correctness evidence are in [STAGE2.md](proto/STAGE2.md#round-2).

[inferred] The end-to-end **canonical projection** is a byte stream: array
open/close tags `1/2`; object open/close `3/4`; string tag `5`, unsigned
64-bit little-endian byte length and exact unescaped UTF-8 bytes; signed
integer tag `7` and its 64-bit two's-complement bits; unsigned tag `8` and
64-bit bits; binary64 tag `9` and IEEE bits; true/false/null tags `10/11/12`.
Every multibyte payload is little-endian. Keys use the same string event as
values. Ordering and duplicates are preserved. Offsets into string arenas,
container links, allocation addresses and padding are not projected. The
proposed proved projection replaces numeric-value events by tag `6` and
two unsigned 64-bit little-endian source start/end byte offsets (end exclusive,
excluding following whitespace); the end-to-end differential separately
checks numeric values. For tier (ii), equality is the complete ordered list
of 32-bit positions, excluding simdjson's sentinel slots. Rejection has no
partial result contract or required error code/offset.

[inferred] This is an ordered event-tape contract. It does not require
random-access DOM navigation or matching-container jump links. simdjson
still builds its native DOM links/metadata inside its timed stage 2; the
projection hides those representation details after timing. A client that
needs a particular DOM API may need additional adaptation, whose cost is
not part of this S0 claim.

[inferred] Timings enclose calibrated batches of whole calls. Parser buffers,
input I/O, runtime dispatch, warmup, calibration, canonical projection, and
sorting/reporting are outside. Each sample is divided by its batch size;
calibration doubles the batch to at least 200 µs or 2^20 calls. Every call's
input and boolean result are black-boxed; tape writes remain observable to
the caller. Invalid timings have `bytes_consumed: null`: no throughput or
valid-input geometric mean is derived from early refusal. Successful full
parses consume `n`; indexing success reports nominal `n` lexical bytes.

[inferred] The profile separately times stage 1 and serial stage 2 on an
already indexed valid document, resets stage-2 cursors, and reports both
their additive share and their sum relative to a whole parse. Rust's ordinary
scalar pipeline intentionally has an independent first pass followed by a
straightforward recursive byte parser; its serial pass repeats scalar
classification. Its measured indexing share is not a claim that all of that
parser's classification work has been isolated. The noise and this limitation
must accompany the profile headline.
