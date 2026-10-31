# Independent strict LZ4 block specification — Draft

[observed] Author and implementer: Codex, lane sc-lz4spec; date: 2026-10-31.

[inferred] The normative definition is
[`Lz4Spec.decode : ByteArray → Nat → Option ByteArray`](Lz4Spec/Spec.lean),
with arguments compressed bytes and output capacity. It specifies independent
blocks without a dictionary, with exactly the strict profile in
[`showcase/decomp/CONTRACT.md`](../showcase/decomp/CONTRACT.md#entry-and-exact-refusal-rules).
Success returns every decoded byte; refusal returns `none` without a partial
output or error position. The core is **92 lines**, including comments and
structures. This package contains no implementation refinement or word proof.

[observed] Review follow-up: Codex, lane sc-lz4spec2, 2026-10-31.
The M1/L1/L2 changes add regression evidence and clarify the sources;
`Spec.lean`, including `decode` and every core definition, is unchanged.

[observed] Orientation read the root LLP, empty foundation overlay, current
overlay, [LLP 0002.003 §3](../llp/0002.003-validated-native-backend.rfc.md#3-the-showcase-design),
its shared-boundary and measurement provisions (§3.3/§3.6), and
[JSON decision J4](../llp/0002.003.002-json-showcase-record.research.md#3-decisions).
The package follows the layout and executable comparison precedent in
[`validator-json/SPEC.md`](../validator-json/SPEC.md). No LLP, rule, tracker,
implementation decoder, or assembly image was changed. The only harness
changes are an untimed case/result export mode and differential regression cases.

## Rule correspondence

[observed] The format source is the supplied, local LZ4 **1.10.0** archive's
[`doc/lz4_Block_format.md`](../showcase/decomp/bench/raw/supplied/lz4-1.10.0/doc/lz4_Block_format.md),
last revised 2022-07-31. Its SHA-256 and the contract's SHA-256 are recorded in
[`agreement.json`](agreement.json). No network source was consulted.

[observed] The cited end-of-block conditions, offset-zero paragraphs and
overlap paragraph are quoted verbatim below from that supplied document.
These excerpts keep the clauses reviewable without tracking the whole document.

```text
1. The last sequence contains only literals.
   The block ends right after the literals (no `offset` field).
2. The last 5 bytes of input are always literals.
   Therefore, the last sequence contains at least 5 bytes.
   - Special : if input is smaller than 5 bytes,
     there is only one sequence, it contains the whole input as literals.
     Even empty input can be represented, using a zero byte,
     interpreted as a final token without literal and without a match.
3. The last match must start at least 12 bytes before the end of block.
   The last match is part of the _penultimate_ sequence.
   It is followed by the last sequence, which contains _only_ literals.
   - Note that, as a consequence,
     blocks < 12 bytes cannot be compressed.
     And as an extension, _independent_ blocks < 13 bytes cannot be compressed,
     because they must start by at least one literal,
     that the match can then copy afterwards.

When a block does not respect these end conditions,
a conformant decoder is allowed to reject the block as incorrect.
```

```text
The `offset` represents the position of the match to be copied from the past.
For example, 1 means "current position - 1 byte".
The maximum `offset` value is 65535. 65536 and beyond cannot be coded.
Note that 0 is an invalid `offset` value.
The presence of a 0 `offset` value denotes an invalid (corrupted) block.

Pay some attention to offset 0 scenario, which is invalid,
and therefore must not be blindly decoded:
a naive implementation could preserve destination buffer content,
which could then result in information disclosure
if such buffer was uninitialized and still containing private data.
For reference, in such a scenario, the reference LZ4 decoder
clears the match segment with `0` bytes,
though other solutions are certainly possible.
```

```text
Finally, pay attention to the "overlap match" scenario,
when `matchlength` is larger than `offset`.
In which case, since `match_pos + matchlength > current_pos`,
some of the later bytes to copy do not exist yet,
and will be generated during the early stage of match copy operation.
Such scenario must be handled with special care.
A common case is an offset of 1,
meaning the last byte is repeated `matchlength` times.
```

[inferred] The table maps each normative rule to a format clause and the
contract's numbered parser rules. “Format” means that supplied document.

| Rule | Definition | Source |
|---|---|---|
| An independent block starts with a token and a sequence of literals plus an optional match | `Sequence`, `sequence`, `sequences` | Format, “Compressed block format,” opening paragraphs; contract rules 1, 3–5 |
| Literal count is the high nibble; match count is the low nibble plus four | `sequence`, `readLength` | Format, token/literal and `matchlength` paragraphs; contract rules 1, 4 |
| Nibble 15 requires extension bytes; each 255 continues; a byte below 255 terminates, including zero | `readLength`, `extension` | Format, literal Example 3 and match-length extension paragraphs; contract rules 1, 4 |
| Missing tokens/terminators, short literal runs and incomplete offsets refuse | `extension`, `sequence` | Format, length/offset productions and “Safe decoding”; contract rules 1, 2, 5 |
| Offsets are two-byte little endian, in the representable range 0–65535 | `sequence` | Format, `offset` paragraphs; contract rule 4 |
| Offset zero refuses, as does an offset larger than decoded history | `sequences` | Format, invalid-offset paragraph and “Safe decoding”; contract rule 4 |
| Every match has length at least four | `readLength` with base 4 | Format, `minmatch` paragraph; contract rule 4 |
| New match bytes can themselves supply later match bytes | `matchBytes` | Format, “Safe decoding,” overlap-match paragraph; contract rule 5 |
| Final sequence consists only of literals and consumes all compressed bytes | final branch of `sequence` and `sequences` | Format, “End of block conditions” 1; contract rules 3, 5 |
| After any match, final literals number at least five | `ending` | Format, “End of block conditions” 2; contract rule 3 |
| The last match's first decoded byte is at least twelve bytes before the actual decoded end | `ending`, stored decoded match-start position | Format, “End of block conditions” 3; contract rule 3 |
| All-literal blocks may decode to fewer than five bytes, including zero | `ending none` | Format, “End of block conditions” 2, special case; contract rule 3 |
| Empty compressed input refuses; at zero capacity only the one-byte `00` block succeeds | `decode` | Contract rules 1, 3; format represents an empty payload using a token |
| Final token's low nibble is ignored except for the canonical-zero-capacity rule | final branch of `sequence`, `decode` | Contract rule 3; final sequence has no match production |
| Input length and capacity are each at most 2^30, inclusively; output length is at most capacity | `maxBytes`, `decode`, prefix checks in `sequences` | Contract, “Entry and exact refusal rules,” entry paragraph and rules 1–4 |
| Lengths cannot wrap; runs exceeding source or output bounds refuse | exact `Nat` lengths, `readLength`, `sequence`, `sequences`, final capacity filter | Format, “Large lengths” / “Safe decoding”; contract rule 2 |
| Only logical source bytes and returned output bytes are observable | pure `ByteArray` interface | Contract, success/refusal observations and “Padding, slack and wild copies” |

## Functional grammar and independence

[inferred] The functional form alone is the specification. A second relation
would duplicate the grammar without supplying a different source of truth;
none is introduced. Future implementation proofs must establish equality to
this `decode`, including refusals and output bytes. `deterministic` proves
uniqueness of a successful result of this function; it is not presented as
an adequacy theorem for an independently defined relation.

[observed] `sequence` reads one format production into a `Sequence` record.
`sequences` composes these productions with a decoded history and the last
match's decoded start position. `extension` and `sequences` use well-founded
recursion on `input.size - pos`; the kernel checks the decreases. There is no
fuel parameter. `sequence_progress` proves that every successfully read
sequence has `pos < next ≤ input.size`, so the explicit recursion guard adds
no extra refusal. `extension_bounds` and `readLength_bounds` prove monotonic
cursor/length bounds. Extension lengths are bounded before generating data.

[inferred] `Nat` makes lengths exact mathematical integers. The profile's
2^30 bounds and capacity checks replace machine-word overflow behavior: no
wrapped length can succeed. Prefix capacity checks avoid generating an
oversized result; the final filter states the returned-length condition
explicitly. This choice does not model partial writes or the order in which
an implementation reports multiple simultaneous faults.

[observed] Match content is defined by one uniform periodic formula. For a
history of length `o`, valid offset `d`, and match index `j`, it selects
`history[o - d + j % d]`. There are no copy loops, special offset cases,
wild copies, shortcut paths, fragment IR, or reference-decoder calls in the
specification. Only the block-format grammar and the supplied contract
supply decisions. Implementation code is used by the executable comparison.

[observed] [`match_recurrence`](Lz4Spec/Properties.lean) proves, for every
`0 < d ≤ history.size` and `j < length`, with
`out = history ++ matchBytes history d length`, that
`out[history.size + j] = out[history.size + j - d]`.
Its first case reads old history; its second reads a previous match byte.
Thus the periodic formula has precisely the increasing-byte semantics,
including offset one and offset smaller than match length.

## Choices flagged for profile review

[inferred] These choices state the interpretation explicitly. Most are
already resolved by the numbered contract, but the format prose alone is
less precise.

1. **Decoded distances.** The format calls the last five bytes “input” and
   refers to the “end of block.” Here the five bytes are literal payload
   bytes in the final sequence, and twelve is measured in decoded positions,
   from the first byte produced by the last match to the actual decoded end.
   The contract explicitly selects actual decoded end rather than capacity.
   `lastMatchDistanceEleven` and `fourFinalLiteralsCapacity100` use spare
   capacity to distinguish those readings.
   The format's consequence that independent blocks below thirteen bytes
   cannot contain a match concerns decoded size; a valid thirteen-byte output
   can have a ten-byte compressed representation.
2. **Strict ending checks are mandatory.** The format says a decoder is
   allowed to reject violations of its ending conditions. This profile
   requires refusal, as the contract specifies. Raw-reference acceptance
   does not weaken it.
3. **All-literal exception.** Five final literals and the last-match distance
   apply only when a match occurred. All-literal blocks of every permitted
   length are accepted. Empty payload has a token; zero compressed bytes
   are not its representation.
4. **Zero capacity is a special canonical case.** At positive capacity,
   tokens `00` through `0f` can represent the empty payload because the low
   nibble of a final token is ignored. At capacity zero, only `00` succeeds.
   The contract explicitly imposes this reference-compatible special case.
   [observed] A later capacity-monotonicity lemma preserving a result when
   reducing capacity to a still-fitting bound must carry the zero exception:
   `decode [0x0f] 1 = some empty`, but `decode [0x0f] 0 = none`, even though
   the empty output fits both capacities (`finalLowNibbleIgnored` and
   `noncanonicalZeroCapacity`). Thus `decode` is not capacity-invariant at zero.
5. **Inclusive resource bounds.** “At most 2^30” means equality is permitted
   for both compressed length and capacity. No extra sequence-count, output,
   extension-count, or dictionary allowance is inferred.
6. **No machine or frame state.** The byte function assumes no dictionary,
   preceding call, frame header, checksum, padding, alignment, initialized
   destination, or slack. Descriptor validity, disjoint physical regions,
   preserved memory and the ABI belong to a later implementation theorem.

## Kernel proofs

[observed] [`Lz4Spec/Sanity.lean`](Lz4Spec/Sanity.lean) proves concrete
acceptance and refusal equalities. Acceptance statements give the complete
output bytes, rather than just existence or length.

| Boundary or behavior | Kernel-checked theorem(s) |
|---|---|
| Zero offset; history one byte too short; exact history allowed | `offsetZero`, `offsetPastHistory`, `offsetAtHistory`, `offsetOneBlock` |
| Offset 1, length 8; overlapping period 3 | `offsetOneLengthEight`, `offsetOneBlock`, `offsetThreeOverlap` |
| Four final literals refuse independently of the twelve-byte rule, at exact and spare capacities; the five-literal twin succeeds with its exact output | `fourFinalLiterals`, `fiveFinalLiterals`, `fourFinalLiteralsCapacity24`, `fourFinalLiteralsCapacity25`, `fourFinalLiteralsCapacity100`, `fiveFinalLiteralsCapacity25`, `fiveFinalLiteralsCapacity100` |
| Last-match distance 11 refuses even with spare capacity; 12 succeeds | `lastMatchDistanceEleven`, `lastMatchDistanceTwelve` |
| Minimum match length 4 succeeds | `minimumMatchLength` |
| Nibble 14 needs no extension; nibble 15 requires a terminator, including zero | `literalNibbleFourteen`, `literalExtensionZero`, `literalMissingExtensionZero`, `matchNibbleFourteen`, `matchExtensionZero`, `matchMissingExtensionZero` |
| 255 continuation; truncated literal/match extensions | `literalContinuation`, `truncatedLiteralExtension`, `unterminatedContinuation`, `truncatedMatchExtension` |
| Ending in a match, short offset/literal data, trailing input refuse | `endingInMatch`, `incompleteOffset`, `literalPastInput`, `trailingInput` |
| Exact capacity succeeds; one less refuses; in the match-containing example the final literal run overflows after a match that fits | `exactCapacity`, `capacityOneShort`, `offsetOneBlock`, `matchCapacityOneShort` |
| Empty source refuses; `00` and zero capacity; noncanonical empty tokens | `emptyCompressed`, `emptyCompressedZeroCap`, `canonicalEmpty`, `zeroCapacity`, `nonemptyZeroCapacity`, `finalLowNibbleIgnored`, `noncanonicalZeroCapacity` |
| All-literal exception below five bytes | `shortAllLiteral`, `fourAllLiteral` |
| Capacity 2^30−1 and 2^30 succeed; 2^30+1 refuses | `capacityJustInsideLimit`, `capacityAtLimit`, `capacityAboveLimit`, general `capAboveLimit` |
| Compressed length 2^30−1 and 2^30 succeed; 2^30+1 refuses | `inputJustInsideLimit`, `inputAtLimit`, `inputJustOutsideLimit`, general `inputAboveLimit` |
| Decoded length exactly 2^30 succeeds at equal capacity; at one less the match fits but the final five literals exceed capacity | `decodedAtLimit`, `decodedLimitCapacityOneShort` |
| Original zero-offset and last-match-distance raw-reference witnesses refuse | `rawReferenceZeroWitness`, `rawReferenceEndWitness` |
| Little-endian offset high byte affects refusal | `offsetHighByteMatters` |
| Match-capacity check cannot decide refusal alone: an oversized match also fails its recursive continuation | `sequences_overCapacity`, `matchCapacityCheck_redundant` |
| Unique result and all resource bounds on success | `deterministic`, `capacityBound`, `successfulInputBound`, `successfulCapBound` |

[observed] `matchCapacityOneShort` fits its nine-byte history-plus-match in
capacity 13, then refuses when five final literals would reach 14. Likewise,
`decodedLimitCapacityOneShort` fits its `2^30−5` history-plus-match in capacity
`2^30−1`, then refuses on the final five literals. Neither exercises an
independently decisive match-capacity guard. In
[`Properties.lean`](Lz4Spec/Properties.lean), `sequences_overCapacity` proves
that any already-oversized history refuses, by failed parsing or the next
literal-capacity check (even with zero literals); `matchCapacityCheck_redundant`
applies it to the hypothetical continuation after an overflowing match.
The early match guard avoids constructing that oversized output.

[observed] [`Lz4Spec/Boundaries.lean`](Lz4Spec/Boundaries.lean) proves actual
accepted blocks at the compressed-size endpoints without materializing large
arrays. `literalBlock k r` encodes `15 + 255*k + r` literals using `k`
continuation bytes and one terminator. `literalBlock_decode` proves its full
output for every `r < 255` within the profile. At `k = 4,194,303`, terminators
238, 239 and 240 yield compressed sizes `2^30−1`, `2^30` and `2^30+1`.
The accepted exact-limit output is 1,069,547,519 copies of byte 120.
This is success at the limit, not merely a proof that an entry guard permits it.

[observed] [`Lz4Spec/MaxOutput.lean`](Lz4Spec/MaxOutput.lean) also proves
an accepted block with **exactly 2^30 decoded bytes** at capacity 2^30, and
refusal of that same block at capacity 2^30−1. Its compressed size is only
4,210,763 bytes: one literal, an offset-one match of length 1,073,741,818,
then five final literals. The output is specified by `longMatchOutput` and
stays symbolic during kernel checking. This checks the decoded-capacity
endpoint with a full-size output as well as the separate entry-cap examples.

[observed] [`Lz4Spec/Axioms.lean`](Lz4Spec/Axioms.lean) prints the axioms of
all 102 explicitly declared definitions and theorems. The only axioms reported are
`propext`, `Quot.sound`, and `Classical.choice`. There are no admitted proofs,
custom axioms, `native_decide`, or `bv_decide`. Concrete examples use
`decide +kernel`; symbolic endpoint proofs use induction and arithmetic.
Lean is pinned to **leanprover/lean4:v4.34.1**, with no package dependencies.

## Executable comparison

[observed] [`Main.lean`](Main.lean) compiles the exact `decode` using
`lean_exe`. [`differential.py`](differential.py) invokes the harness's new
`--spec-dump LIST DIRECTORY`, then the Lean executable under the required
guard. The dump shares the existing differential generator, including its
case order. It writes each logical input/capacity pair once and invokes
`a-rust`, `d-words`, and the optional diagnostic `b-safe` independently.
No arm's answer supplies the specification's answer.

[inferred] Transport is deliberately simple: a little-endian u64 case count,
then per case u64 capacity, u64 compressed length and those exact bytes.
Each result stream contains an acceptance byte, a little-endian u64 decoded
length and the complete decoded bytes; refusal has length zero. Labels are
in a parallel text file. The comparator checks record counts, EOF, capacities,
acceptance, every decoded byte, and generated-corpus coverage/order. For every
original generated block it also compares Lean output directly with the
corresponding original corpus span. SHA-256 pins are provenance; equality
uses the bytes themselves.

[observed] [`agreement.json`](agreement.json) records **1,037,477 cases** and
**2,074,954 comparisons** with the two required strict arms. All three accept
696,740 cases and refuse 340,737, producing 921,174,654 decoded bytes per arm
across accepted cases. There are **zero strict disagreements**. All **6,502**
blocks from the **48** packs in `generated/all.txt` are covered, with
**847,754,320** original decoded bytes checked directly.

| Logical case category | Count |
|---|---:|
| [observed] Generated valid blocks | 6,502 |
| [observed] Every generated block at capacity one short | 6,502 |
| [observed] Repeated boundary-block capacity checks / corpus truncations | 72 / 360 |
| [observed] Small seeds, exact and 64-byte-extra capacities | 98 / 98 |
| [observed] Every small-seed truncation | 1,965 |
| [observed] Every alternative byte at each small-seed position, exact / 64-byte-extra capacity | 501,075 / 501,075 |
| [observed] Four/five final literals, each at capacities 24, 25, 26 and 100 | 4 / 4 |
| [observed] Oversized literal/match length streams, including encoded lengths above 2^32 | 5 / 5 |
| [observed] All offset 1–64 / match length 4–80 pairs, at four capacities | 19,712 |

[observed] Raw `b-safe` accepts **70,414** additional logical cases: **21,184**
with a zero offset and **49,230** with invalid ending conditions. Every one is
recorded, with zero-based case index, capacity, source bytes, class and raw
output, in [`agreement-raw-disagreements.jsonl`](agreement-raw-disagreements.jsonl).
Of the ending gaps, 49,227 have last-match distance < 12; the other three
are the four-final-literal witness at capacities 25, 26 and 100.
This is the complete discrepancy inventory for these generated test cases,
not an exhaustive classification of all possible inputs.
There are no cases where a strict success differs from raw output or where
raw refuses a strict success.

[observed] The raw-reference exception includes ending conditions masked by spare
capacity (last-match distance < 12, or fewer than 5 final literals).
The directed four-literal witness is `1f 78 01 00 00 40 61 62 63 64`:
raw safe returns −6 at capacity 24 and 24 at capacities 25, 26 and 100,
while the strict arms refuse at all four capacities. Its five-literal twin
`1f 78 01 00 00 50 61 62 63 64 65` returns −6 at capacity 24 and
25 at capacities 25, 26 and 100 in raw safe and the strict arms; success is
exactly twenty bytes `78` followed by `61 62 63 64 65`. The harness pins
these return codes and full bytes independently of its ordinary strict oracle.

[inferred] Resolution follows the sources: offset zero is explicitly invalid
in the format's offset paragraph and contract rule 4; strict ending checks
are required by contract rule 3 and correspond to the format's ending
conditions. Every recorded discrepancy is a raw API permissiveness gap;
the specification and both strict implementations refuse. No answer was
changed to follow a majority. The classifier in Python only labels already
observed raw gaps; it does not supply acceptance or output decisions.

[observed] The required raw witnesses are also kernel-checked independently:
`14 00 00 00 50 61 62 63 64 65`, capacity 14, refuses for zero offset;
`10 00 01 00 50 61 62 63 64 65`, capacity 74, refuses because its last match
starts only nine decoded bytes before the end. Raw acceptance of either
does not satisfy this profile.

[observed] The full harness regression also passes with the review regressions:
**1,037,477 cases, 99,597,792 bounded arm calls and 238,680 guard-page calls**, with zero unexpected disagreements. Its exact result is retained in
[`harness-agreement.json`](harness-agreement.json). It includes all six bounded
arms, all sixteen padding/output patterns and rotating alignment. Raw-reference
gaps are 338,944 offset-zero calls and 787,680 ending-condition calls.
These are bounded pattern-expanded calls; the logical-case counts are above.

[inferred] Logical specification comparison does not test padding/alignment
or machine memory safety. The full harness differential separately
checks its 16 pattern combinations and guard-page calls. The new exporter
skips repeated physical-layout calls while retaining every logical case.
No general implementation correctness follows from any finite differential.

## Reproduction and validation

[observed] The review follow-up ran these exact commands from the repository
root, except for the build and Python comparison explicitly run inside
`validator-lz4/`. All use the supplied local source and cached toolchains;
no network, remote commands, clones, agents, stash or commits were used.

[observed] In `validator-lz4/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/sc-lz4spec2-build-final.log lake build
python3 differential.py
```

[observed] The guarded build passes (1.9 s, peak 0.69 GB for the final
incremental build). The comparison's Lean executable also runs inside
`validator-lz4/`, under the same guard with `LAKE_JOBS=1 LEAN_NUM_THREADS=1`;
its run passes (28.1 s, peak 0.22 GB). The initial build checking all new
proofs passed in 10.3 s, peak 4.07 GB. The axiom inventory reports only
`propext`, `Quot.sound` and `Classical.choice`.

[observed] From the repository root:

```sh
RUSTFLAGS='-C target-cpu=native' CARGO_NET_OFFLINE=true cargo test --manifest-path showcase/decomp/harness/Cargo.toml --release --offline
RUSTFLAGS='-C target-cpu=native' CARGO_NET_OFFLINE=true cargo build --manifest-path showcase/decomp/harness/Cargo.toml --release --offline
showcase/decomp/harness/target/release/decomp-harness --differential showcase/decomp/bench/raw/generated/all.txt > validator-lz4/harness-agreement.json
cargo fmt --manifest-path showcase/decomp/harness/Cargo.toml --check
git diff --check
npm run check
```

[observed] All eight harness tests and the release build pass. The complete
Lean comparison passes with 2,074,954 strict comparisons and zero unexpected
disagreements. The full harness result is recorded above and in
[`harness-agreement.json`](harness-agreement.json). Formatting and whitespace
checks pass. Plain `npm run check` passes budgets, 22/22 caps tests, issue
formatting, and LLP reference/metadata validation with zero errors or unchecked
references. All edited files were already tracked; no temporary index is needed.

[observed] A supplementary run used an empty corpus list to reach the entire
small-case generator immediately, including every new regression case:

```sh
python3 - <<'PY'
from pathlib import Path
Path('validator-lz4/raw/sc-lz4spec2-small-only.txt').write_text('')
PY
showcase/decomp/harness/target/release/decomp-harness --differential validator-lz4/raw/sc-lz4spec2-small-only.txt > validator-lz4/raw/sc-lz4spec2-small-only.json
```

[observed] This passes 1,024,041 cases, 98,307,936 bounded calls and 237,816
guard-page calls with zero unexpected disagreements. It supplements the full
generated-corpus run; it does not replace it.

[observed] Raw inputs, result streams and guard logs stay ignored in `raw/`;
tracked results include source/executable/input hashes and the complete raw
discrepancy inventory for the generated test cases. The quoted format passages
were checked byte-for-byte against the supplied file. `Spec.lean` is byte-for-byte
identical to `HEAD` (SHA-256
`66ac6f8c29515203944995554307a4f4c1f0ee993454c111d938a032368683e6`).
The core has 92 lines; every source file is below 1,500 lines.

[inferred] Any implementation refinement and word proof remain future work.
